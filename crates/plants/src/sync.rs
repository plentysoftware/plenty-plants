//! Plenty Connect's records (collections `planthomes` and `plants`, 0.20.4's `PlantsSync`) and other-device sync's
//! (0.20.4's `PlantsSyncData`), exactly as 0.20.4 shapes them, so a 0.20.4 phone and the rewrite share one household:
//!
//! - A record never holds what only one phone knows (its server copy, who it's shared with, view only), nor its own
//!   id (the record id is the id). Photos go as file hashes; a photo not on this phone is left out.
//! - On Plenty Connect a plant names its home and parent by record id (this phone's own as `<device prefix><id>`).
//!   Between your own devices they keep this phone's ids (the shared code renames them).
//! - Progress updates (new) ride in the plant's `progress` field, their photos as hashes too, and every progress
//!   photo is also on the plant's `photos` list so 0.20.4 phones fetch it. A record without `progress` (a 0.20.4
//!   phone wrote it) leaves this phone's progress alone (handover §9.3, Standard §19 rule 4).
//! - A record from the server for this phone is given a steady local id, `s` and 22 letters of its record id's
//!   SHA-256 (0.20.4's `localId`).

use base64::Engine;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};

use crate::json::{self, Obj};
use crate::model::{Home, Plant, Progress, Remote, LOCAL_FIELDS};

/// Plenty Connect's collection of homes.
pub const HOMES: &str = "planthomes";
/// Plenty Connect's collection of plants.
pub const PLANTS: &str = "plants";
/// The pull's bookmark name 0.20.4 kept (`plants-v1`).
pub const PULL: &str = "plants-v1";
/// 0.20.4's file of server deletes waiting (`files/plants_remote_deletes.txt`).
pub const DELETES_FILE: &str = "plants_remote_deletes.txt";
/// 0.20.4's photo hashes on the server (`files/plants_photo_hashes.json`, name → server hash).
pub const SERVER_HASHES_FILE: &str = "plants_photo_hashes.json";
/// 0.20.4's photo hashes for other devices (`files/plants_photo_sha.json`, name → SHA-256).
pub const DEVICE_HASHES_FILE: &str = "plants_photo_sha.json";
/// The most a photo from the server may be.
pub const MAX_PHOTO_BYTES: u64 = 30 * 1024 * 1024;

/// Whether `s` is a file hash as Plenty Connect names files (SHA-256, base64url without padding: 43 letters).
pub fn is_hash(s: &str) -> bool {
    s.len() == 43
        && s.bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}

/// A file's hash as Plenty Connect names it.
pub fn hash_of(bytes: &[u8]) -> String {
    base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(Sha256::digest(bytes))
}

/// The name of a photo that came from another device before its file did: `<hash>.jpg`.
pub fn waiting_name(hash: &str) -> String {
    format!("{hash}.jpg")
}

/// The hash in a waiting photo's name, or None for an ordinary (random) name.
pub fn hash_in(name: &str) -> Option<&str> {
    name.strip_suffix(".jpg").filter(|h| is_hash(h))
}

/// Whether a photo name is safe to use as a file name here (no folders, no `..`, not empty).
pub fn safe_photo_name(name: &str) -> bool {
    !name.is_empty() && !name.contains('/') && !name.contains('\\') && !name.contains("..")
}

/// This phone's steady id for a home or plant from the server.
pub fn local_id(server_id: &str) -> String {
    let h = base64::engine::general_purpose::URL_SAFE_NO_PAD
        .encode(Sha256::digest(server_id.as_bytes()));
    format!("s{}", h.get(..22).unwrap_or(&h))
}

/// A home or plant reference from the server as this phone's id: this phone's own (its prefix taken off), one
/// already here (`find`), or the steady id it will have.
pub fn local_ref(
    my_prefix: &str,
    reference: &str,
    find: impl Fn(&str) -> Option<String>,
) -> String {
    if reference.is_empty() {
        String::new()
    } else if let Some(own) = reference.strip_prefix(my_prefix) {
        own.to_string()
    } else {
        find(reference).unwrap_or_else(|| local_id(reference))
    }
}

/// Who a new home or plant is shared with when it first goes up: its own sharing, else its home's (for a plant),
/// else Who sees new plants (`household` or `private`).
pub fn share_for_new(own: &str, home: &str, who_sees: &str) -> String {
    for s in [own, home] {
        if !s.is_empty() {
            return s.to_string();
        }
    }
    if who_sees == "private" {
        "private".into()
    } else {
        "household".into()
    }
}

fn strip_local(mut o: Obj) -> Obj {
    for k in LOCAL_FIELDS {
        o.remove(*k);
    }
    o.remove("id");
    o
}

fn photos_to(o: &mut Obj, key: &str, to: &mut dyn FnMut(&str) -> Option<String>, keep_empty: bool) {
    if let Some(Value::Array(list)) = o.get_mut(key) {
        let mapped: Vec<Value> = list
            .iter()
            .filter_map(|v| v.as_str())
            .filter_map(|n| match to(n) {
                Some(h) => Some(json!(h)),
                None if keep_empty => Some(json!("")),
                None => None,
            })
            .collect();
        *list = mapped;
    }
}

fn entries_photo(o: &mut Obj, key: &str, field: &str, to: &mut dyn FnMut(&str) -> Option<String>) {
    if let Some(Value::Array(list)) = o.get_mut(key) {
        for e in list.iter_mut().filter_map(Value::as_object_mut) {
            let photo = e
                .get(field)
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_string();
            if !photo.is_empty() {
                e.insert(field.into(), json!(to(&photo).unwrap_or_default()));
            }
        }
    }
}

fn progress_photos(o: &mut Obj, to: &mut dyn FnMut(&str) -> Option<String>) {
    if let Some(Value::Array(list)) = o.get_mut("progress") {
        for u in list.iter_mut().filter_map(Value::as_object_mut) {
            photos_to(u, "photos", to, false);
        }
    }
}

/// What the server keeps of a home.
pub fn home_record(h: &Home) -> Obj {
    strip_local(h.to_json())
}

/// What the server keeps of a plant: photos as file hashes (`upload` gives each photo's hash once it's there, None
/// when it isn't, which leaves it out), its home and parent by record id (`home_ref`, `parent_ref`).
pub fn plant_record(
    p: &Plant,
    home_ref: &str,
    parent_ref: &str,
    upload: &mut dyn FnMut(&str) -> Option<String>,
) -> Obj {
    let mut o = strip_local(p.to_json());
    o.insert("homeId".into(), json!(home_ref));
    photos_to(&mut o, "photos", upload, false);
    entries_photo(&mut o, "log", "photo", upload);
    progress_photos(&mut o, upload);
    if !p.parent_id.is_empty() {
        o.insert("parentId".into(), json!(parent_ref));
    }
    o
}

/// The photo hashes a record names (its photos, its journal's and its progress updates'), real hashes only.
pub fn record_hashes(o: &Obj) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut add = |s: &str| {
        if is_hash(s) && !out.iter().any(|x| x == s) {
            out.push(s.to_string());
        }
    };
    for v in json::list(o, "photos") {
        add(v.as_str().unwrap_or(""));
    }
    for e in json::objects(o, "log") {
        add(&json::text(e, "photo"));
    }
    for u in json::objects(o, "progress") {
        for v in json::list(u, "photos") {
            add(v.as_str().unwrap_or(""));
        }
    }
    out
}

/// A record's photos turned into this phone's photo names (`name_of` gives a hash's local name; None leaves a
/// listed photo out and a journal photo empty). Anything that isn't a real hash is never used as a file name.
pub fn record_photos_here(o: &mut Obj, name_of: &mut dyn FnMut(&str) -> Option<String>) {
    let mut to = |h: &str| if is_hash(h) { name_of(h) } else { None };
    photos_to(o, "photos", &mut to, false);
    entries_photo(o, "log", "photo", &mut to);
    progress_photos(o, &mut to);
}

/// A plant that came from the server (or back from it), as this phone keeps it. `o` already has its photos named
/// here ([`record_photos_here`]). A record without `progress` keeps `old`'s progress (0.20.4 wrote it).
#[allow(clippy::too_many_arguments)]
pub fn plant_from_record(
    o: &Obj,
    id: &str,
    home_id: &str,
    parent_id: &str,
    remote: Remote,
    view_only: bool,
    old: Option<&Plant>,
    now: i64,
) -> Plant {
    let mut p = Plant::from_json(o, now, &mut || id.to_string());
    p.id = id.into();
    p.home_id = home_id.into();
    p.parent_id = parent_id.into();
    p.remote = remote;
    p.view_only = view_only;
    if let Some(old) = old {
        if !o.contains_key("progress") {
            p.progress = old.progress.clone();
        }
        p.created = old.created;
    }
    p
}

/// A home that came from the server, as this phone keeps it.
pub fn home_from_record(o: &Obj, id: &str, remote: Remote, old: Option<&Home>, now: i64) -> Home {
    let mut h = Home::from_json(o, now, &mut || format!("{id}-spot"));
    h.id = id.into();
    h.remote = remote;
    if let Some(old) = old {
        h.created = old.created;
    }
    h
}

/// A change to one of this phone's own that came back from elsewhere is taken only when it's newer.
pub fn newer(theirs_changed: i64, mine_changed: i64) -> bool {
    theirs_changed > mine_changed
}

/// One server delete waiting to go (`<collection> <record id>` a line in 0.20.4's file).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Delete {
    /// `planthomes` or `plants`.
    pub collection: String,
    /// The record id.
    pub id: String,
}

/// 0.20.4's deletes file read (blank lines and repeats left out).
pub fn read_deletes(text: &str) -> Vec<Delete> {
    let mut out: Vec<Delete> = Vec::new();
    for l in text.lines().map(str::trim).filter(|l| !l.is_empty()) {
        let (c, id) = l.split_once(' ').unwrap_or((l, ""));
        let d = Delete {
            collection: c.into(),
            id: id.trim().into(),
        };
        if !d.id.is_empty() && !out.contains(&d) {
            out.push(d);
        }
    }
    out
}

/// The deletes file as 0.20.4 writes it.
pub fn write_deletes(list: &[Delete]) -> String {
    list.iter()
        .map(|d| format!("{} {}\n", d.collection, d.id))
        .collect()
}

/// A home as it goes to your other device.
pub fn device_home(h: &Home) -> Obj {
    strip_local(h.to_json())
}

/// A plant as it goes to your other device: photos by hash (`hash_of` gives a photo's hash; None leaves it out).
pub fn device_plant(p: &Plant, hash_of: &mut dyn FnMut(&str) -> Option<String>) -> Obj {
    let mut o = strip_local(p.to_json());
    photos_to(&mut o, "photos", hash_of, false);
    entries_photo(&mut o, "log", "photo", hash_of);
    progress_photos(&mut o, hash_of);
    o
}

fn from_device_remote(old: Option<&Remote>) -> Remote {
    match old {
        Some(r) => Remote {
            remote: r.remote.clone(),
            rev: r.rev,
            // a change to one that's on Plenty Connect goes up too
            dirty: !r.remote.is_empty(),
            owner: r.owner.clone(),
            share: r.share.clone(),
        },
        None => Remote::default(),
    }
}

/// A home from your other device, as `id` here; what only this phone knows (its server copy) is kept.
pub fn home_from_device(o: &Obj, id: &str, old: Option<&Home>, now: i64) -> Home {
    let mut h = Home::from_json(o, now, &mut || format!("{id}-spot"));
    h.id = id.into();
    if let Some(old) = old {
        h.created = old.created;
    }
    h.remote = from_device_remote(old.map(|h| &h.remote));
    h
}

/// A plant from your other device; `name_of` gives this phone's photo name for a hash (or the name it will have).
pub fn plant_from_device(
    o: &Obj,
    id: &str,
    old: Option<&Plant>,
    name_of: &mut dyn FnMut(&str) -> String,
    now: i64,
) -> Plant {
    let mut here = o.clone();
    record_photos_here(&mut here, &mut |h| Some(name_of(h)));
    let mut p = Plant::from_json(&here, now, &mut || id.to_string());
    p.id = id.into();
    p.remote = from_device_remote(old.map(|p| &p.remote));
    p.view_only = false;
    if let Some(old) = old {
        if !o.contains_key("progress") {
            p.progress = old.progress.clone();
        }
    }
    p
}

/// Keeps a progress update's photos to the ones a plant really has (after a sync, a photo that never arrived).
pub fn tidy_progress(p: &mut Plant) {
    let have = p.photos.clone();
    for u in &mut p.progress {
        u.photos.retain(|ph| have.contains(ph));
    }
}

/// A progress update's record (for tests and the report).
pub fn progress_record(u: &Progress) -> Obj {
    u.to_json()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{kind, LogEntry, Spot};
    use std::collections::HashMap;

    fn hash_a() -> String {
        "A".repeat(43)
    }
    fn hash_b() -> String {
        format!("b_-{}", "x".repeat(40))
    }

    // 0.20.4's Plants020Test.plantRecordHasNoPhoneOnlyFields
    #[test]
    fn a_plant_record_has_no_phone_only_fields() {
        let mut p = Plant::new("local1", "Monstera", 0);
        p.home_id = "h1".into();
        p.spot_id = "s1".into();
        p.photos = vec!["one.jpg".into(), "two.jpg".into(), "gone.jpg".into()];
        let mut e = LogEntry::new("l1", kind::PHOTO, 1, "", "");
        e.photo = "two.jpg".into();
        p.log = vec![e, LogEntry::new("l2", kind::WATER, 2, "", "")];
        p.remote = Remote {
            remote: "abc.local1".into(),
            rev: 7,
            dirty: true,
            owner: String::new(),
            share: "household".into(),
        };
        p.changed = 123;
        let names = HashMap::from([("one.jpg", hash_a()), ("two.jpg", hash_b())]);
        let r = device_plant(&p, &mut |n| names.get(n).cloned());
        for k in ["id", "remote", "rev", "dirty", "owner", "share", "viewOnly"] {
            assert!(!r.contains_key(k), "{k}");
        }
        assert_eq!(r["homeId"], json!("h1"));
        assert_eq!(r["photos"], json!([hash_a(), hash_b()]));
        assert_eq!(r["log"][0]["photo"], json!(hash_b()));
        assert_eq!(record_hashes(&r), vec![hash_a(), hash_b()]);
        assert_eq!(r["changed"], json!(123));
    }

    // 0.20.4's Plants020Test.plantFromOtherPhoneKeepsWhatOnlyThisPhoneKnows
    #[test]
    fn a_plant_from_another_device_keeps_what_only_this_phone_knows() {
        let mut fern = Plant::new("x", "Fern", 0);
        fern.photos = vec!["x.jpg".into()];
        fern.changed = 55;
        let mut o = device_plant(&fern, &mut |_| Some(hash_a()));
        if let Some(Value::Array(a)) = o.get_mut("photos") {
            a.push(json!("../../evil"));
        }
        let mut old = Plant::new("here", "Old", 0);
        old.remote = Remote {
            remote: "dev.here".into(),
            rev: 3,
            dirty: false,
            owner: String::new(),
            share: "private".into(),
        };
        let p = plant_from_device(&o, "here", Some(&old), &mut |h| format!("local-{h}.jpg"), 0);
        assert_eq!(p.id, "here");
        assert_eq!(p.name, "Fern");
        assert_eq!(p.photos, vec![format!("local-{}.jpg", hash_a())]);
        assert_eq!(p.remote.remote, "dev.here");
        assert_eq!(p.remote.rev, 3);
        assert!(p.remote.dirty);
        assert_eq!(p.remote.share, "private");
        assert_eq!(p.changed, 55);
        let fresh = plant_from_device(&o, "new", None, &mut |h| h.to_string(), 0);
        assert_eq!(fresh.remote.remote, "");
        assert!(!fresh.remote.dirty);
    }

    // 0.20.4's Plants020Test.recordReadsBackTheSame
    #[test]
    fn a_record_reads_back_the_same() {
        let mut p = Plant::new("p", "Pothos", 0);
        p.photos = vec!["p.jpg".into()];
        p.home_id = "h".into();
        p.changed = 9;
        let first = device_plant(&p, &mut |_| Some(hash_a()));
        let written = plant_from_device(&first, "id2", None, &mut |h| waiting_name(h), 0);
        let again = device_plant(&written, &mut |n| hash_in(n).map(String::from));
        assert_eq!(first, again);
        let mut h = Home::new("h", "Home", 1);
        h.changed = 2;
        h.spots = vec![Spot::new("s", "Lounge")];
        let hr = device_home(&h);
        assert_eq!(hr, device_home(&home_from_device(&hr, "other", None, 0)));
    }

    // 0.20.4's Plants020Test.waitingPhotoNames
    #[test]
    fn waiting_photo_names() {
        assert_eq!(waiting_name(&hash_a()), format!("{}.jpg", hash_a()));
        assert_eq!(
            hash_in(&format!("{}.jpg", hash_a())),
            Some(hash_a().as_str())
        );
        assert_eq!(hash_in("3f2a9c1e-1111-2222-3333-444455556666.jpg"), None);
        assert_eq!(hash_in(&hash_a()), None);
        assert!(!safe_photo_name("../x.jpg") && safe_photo_name("a.jpg"));
    }

    #[test]
    fn server_records_name_homes_and_parents_by_record_id() {
        let mut p = Plant::new("cut", "Cutting", 0);
        p.parent_id = "mum".into();
        p.photos = vec!["a.jpg".into(), "nowhere.jpg".into()];
        let r = plant_record(&p, "dev123456789.h1", "dev123456789.mum", &mut |n| {
            (n == "a.jpg").then(hash_a)
        });
        assert_eq!(r["homeId"], json!("dev123456789.h1"));
        assert_eq!(r["parentId"], json!("dev123456789.mum"));
        assert_eq!(r["photos"], json!([hash_a()]));
        assert!(r.contains_key("progress"));
        let no_parent = plant_record(&Plant::new("x", "X", 0), "", "ignored", &mut |_| None);
        assert_eq!(no_parent["parentId"], json!(""));
    }

    #[test]
    fn local_ids_and_refs() {
        let id = local_id("abcdef123456.p1");
        assert_eq!(id.len(), 23);
        assert!(id.starts_with('s'));
        assert_eq!(id, local_id("abcdef123456.p1"));
        assert_eq!(local_ref("mine.", "mine.h1", |_| None), "h1");
        assert_eq!(local_ref("mine.", "", |_| None), "");
        assert_eq!(
            local_ref("mine.", "other.h1", |_| Some("known".into())),
            "known"
        );
        assert_eq!(
            local_ref("mine.", "other.h1", |_| None),
            local_id("other.h1")
        );
    }

    #[test]
    fn a_0204_record_leaves_progress_alone() {
        let mut mine = Plant::new("p", "Monstera", 5);
        let u = Progress::from_json(
            &json::object(r#"{"id":"u","at":1,"height":80}"#).unwrap(),
            &mut || "x".into(),
        );
        mine.progress = vec![u];
        // a 0.20.4 phone watered it: its record has no progress field
        let mut old_style = home_record(&Home::new("h", "H", 0));
        old_style.clear();
        old_style.insert("name".into(), json!("Monstera"));
        old_style.insert("changed".into(), json!(99));
        let back = plant_from_record(
            &old_style,
            "p",
            "",
            "",
            Remote::default(),
            false,
            Some(&mine),
            0,
        );
        assert_eq!(back.progress.len(), 1);
        assert_eq!(back.created, 5);
        // a record that has progress (even empty) is taken as it is
        old_style.insert("progress".into(), json!([]));
        assert!(plant_from_record(
            &old_style,
            "p",
            "",
            "",
            Remote::default(),
            false,
            Some(&mine),
            0
        )
        .progress
        .is_empty());
    }

    #[test]
    fn progress_photos_travel_as_hashes() {
        let mut p = Plant::new("p", "P", 0);
        p.photos = vec!["u.jpg".into()];
        p.progress = vec![Progress::from_json(
            &json::object(r#"{"id":"u","at":1,"photos":["u.jpg","lost.jpg"]}"#).unwrap(),
            &mut || "x".into(),
        )];
        let r = device_plant(&p, &mut |n| (n == "u.jpg").then(hash_a));
        assert_eq!(r["progress"][0]["photos"], json!([hash_a()]));
        let back = plant_from_device(&r, "p", None, &mut |h| waiting_name(h), 0);
        assert_eq!(back.progress[0].photos, vec![waiting_name(&hash_a())]);
        let mut t = p.clone();
        tidy_progress(&mut t);
        assert_eq!(t.progress[0].photos, vec!["u.jpg"]);
    }

    #[test]
    fn deletes_file_both_ways() {
        let d = read_deletes("plants abc.1\n\nplanthomes abc.2\nplants abc.1\nbroken\n");
        assert_eq!(d.len(), 2);
        assert_eq!(write_deletes(&d), "plants abc.1\nplanthomes abc.2\n");
        assert_eq!(share_for_new("", "", "private"), "private");
        assert_eq!(share_for_new("", "household", "private"), "household");
        assert_eq!(share_for_new("", "", "household"), "household");
        assert!(is_hash(&hash_of(b"x")));
    }
}
