//! The app's own formats (0.20.4's `PlantsData`, handover §9.4 and §6.4):
//!
//! - **Everything as a .zip**: `plenty-plants-YYYY-MM-DD-HHmm.zip` holding `plants.json` (`{"app":"plenty-plants",
//!   "version":1,"homes","plants","supplies"}`, now with `progress` on plants, which 0.20.4 reads past) and
//!   `photos/<name>`. Importing adds what isn't here and never writes over a plant you have; a `plants.json` over
//!   50 MB or a photo over 30 MB is refused. Backups hold the same zip (inside Plenty Core's locked backup file).
//! - **Send once** to a phone nearby: `PLENTYPLANTS1:` and the zip in base64, photos up to 30 MB in all, read both
//!   ways with 0.20.4.
//! - **CSV** (new, export only): plants, and the care journal, with a readable date and an ISO date.

use std::io::{Read, Seek, Write};

use base64::Engine;
use jiff::tz::TimeZone;
use jiff::Timestamp;
use plenty_backup::csv;
use serde_json::{json, Value};

use crate::json::{self, Obj};
use crate::model::{Health, Home, Plant, Supply, Task};
use crate::progress::{journal, JournalItem};
use crate::{model, progress, sync};

/// The app's name in its own files.
pub const APP: &str = "plenty-plants";
/// The most `plants.json` may be.
pub const MAX_JSON: u64 = 50 * 1024 * 1024;
/// The most one photo may be.
pub const MAX_PHOTO: u64 = 30 * 1024 * 1024;
/// The most a file brought in may be (Plenty Core's limit, 0.20.4's `PlentyFiles.MAX_BYTES`).
pub const MAX_FILE: u64 = 200 * 1024 * 1024;
/// What Send once starts with.
pub const SEND_PREFIX: &str = "PLENTYPLANTS1:";
/// The most photo bytes sent with Send once.
pub const SEND_PHOTOS_MAX: u64 = 30 * 1024 * 1024;

/// Why a file couldn't be brought in, in plain words.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Problem {
    /// Not one of ours.
    NotOurs,
    /// Too big.
    TooBig,
    /// Damaged.
    Damaged,
}

impl Problem {
    /// What to tell the person.
    pub fn words(self) -> &'static str {
        match self {
            Problem::NotOurs => "That isn't a Plenty Plants file",
            Problem::TooBig => "That file is too big to bring in",
            Problem::Damaged => "That file is damaged, so it couldn't be brought in",
        }
    }
}

/// The export's file name for a time (local): `plenty-plants-2026-12-15-1430.zip`.
pub fn file_name(now: i64, tz: &TimeZone) -> String {
    match Timestamp::from_millisecond(now) {
        Ok(t) => format!(
            "plenty-plants-{}.zip",
            t.to_zoned(tz.clone()).strftime("%Y-%m-%d-%H%M")
        ),
        Err(_) => "plenty-plants.zip".into(),
    }
}

/// `plants.json` for an export: your own homes and plants, and the supplies.
pub fn plants_json(homes: &[Home], plants: &[Plant], supplies: &[Supply]) -> Obj {
    let mut o = Obj::new();
    o.insert("app".into(), json!(APP));
    o.insert("version".into(), json!(1));
    o.insert(
        "homes".into(),
        Value::Array(
            homes
                .iter()
                .filter(|h| h.remote.is_mine())
                .map(|h| Value::Object(h.to_json()))
                .collect(),
        ),
    );
    o.insert(
        "plants".into(),
        Value::Array(
            plants
                .iter()
                .filter(|p| p.remote.is_mine())
                .map(|p| Value::Object(p.to_json()))
                .collect(),
        ),
    );
    o.insert(
        "supplies".into(),
        Value::Array(
            supplies
                .iter()
                .map(|s| Value::Object(s.to_json()))
                .collect(),
        ),
    );
    o
}

/// The photos an export holds (every photo its plants name, once each).
pub fn photos_of(plants: &[Plant]) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for p in plants.iter().filter(|p| p.remote.is_mine()) {
        for n in p.all_photos() {
            if !out.contains(&n) {
                out.push(n);
            }
        }
    }
    out
}

/// Writes the zip: `plants.json` (`pretty` as 0.20.4's export, compact as its Send once) and each photo
/// (`photo` gives a photo's bytes, None when it isn't here).
pub fn write_zip<W: Write + Seek>(
    out: W,
    plants_json: &Obj,
    pretty: bool,
    photos: &[String],
    photo: &mut dyn FnMut(&str) -> Option<Vec<u8>>,
) -> Result<W, Problem> {
    let mut zip = zip::ZipWriter::new(out);
    let opts = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated);
    let text = if pretty {
        serde_json::to_string_pretty(&Value::Object(plants_json.clone()))
    } else {
        serde_json::to_string(&Value::Object(plants_json.clone()))
    }
    .map_err(|_| Problem::Damaged)?;
    zip.start_file("plants.json", opts)
        .map_err(|_| Problem::Damaged)?;
    zip.write_all(text.as_bytes())
        .map_err(|_| Problem::Damaged)?;
    for n in photos.iter().filter(|n| sync::safe_photo_name(n)) {
        if let Some(bytes) = photo(n) {
            zip.start_file(format!("photos/{n}"), opts)
                .map_err(|_| Problem::Damaged)?;
            zip.write_all(&bytes).map_err(|_| Problem::Damaged)?;
        }
    }
    zip.finish().map_err(|_| Problem::Damaged)
}

/// A zip brought in: its `plants.json` and its photos by their old names.
#[derive(Debug, Clone, Default)]
pub struct Opened {
    /// `plants.json`.
    pub json: Obj,
    /// Each photo, by the name it had.
    pub photos: Vec<(String, Vec<u8>)>,
}

fn read_limited(r: &mut impl Read, max: u64) -> Result<Vec<u8>, Problem> {
    let mut buf = Vec::new();
    r.take(max + 1)
        .read_to_end(&mut buf)
        .map_err(|_| Problem::Damaged)?;
    if buf.len() as u64 > max {
        return Err(Problem::TooBig);
    }
    Ok(buf)
}

/// Opens one of our zips (0.20.4's or the rewrite's).
pub fn open_zip<R: Read + Seek>(r: R) -> Result<Opened, Problem> {
    let mut zip = zip::ZipArchive::new(r).map_err(|_| Problem::NotOurs)?;
    let mut json_obj = None;
    let mut photos = Vec::new();
    for i in 0..zip.len() {
        let mut f = zip.by_index(i).map_err(|_| Problem::Damaged)?;
        if f.is_dir() {
            continue;
        }
        let name = f.name().map_err(|_| Problem::Damaged)?.to_string();
        if name == "plants.json" {
            let bytes = read_limited(&mut f, MAX_JSON)?;
            json_obj =
                Some(json::object(&String::from_utf8_lossy(&bytes)).ok_or(Problem::NotOurs)?);
        } else if let Some(rest) = name.strip_prefix("photos/") {
            let old = rest.rsplit('/').next().unwrap_or("").to_string();
            if !old.is_empty() && !old.contains("..") {
                let bytes = read_limited(&mut f, MAX_PHOTO)?;
                photos.push((old, bytes));
            }
        }
    }
    let json_obj = json_obj.ok_or(Problem::NotOurs)?;
    if json::text(&json_obj, "app") != APP {
        return Err(Problem::NotOurs);
    }
    Ok(Opened {
        json: json_obj,
        photos,
    })
}

/// What an import adds.
#[derive(Debug, Clone, Default)]
pub struct Added {
    /// Homes not here before.
    pub homes: Vec<Home>,
    /// Plants not here before.
    pub plants: Vec<Plant>,
    /// Supplies not here before.
    pub supplies: Vec<Supply>,
}

impl Added {
    /// "Added 3 plants and 1 home".
    pub fn words(&self) -> String {
        let n =
            |c: usize, one: &str, many: &str| format!("{c} {}", if c == 1 { one } else { many });
        format!(
            "Added {} and {}",
            n(self.plants.len(), "plant", "plants"),
            n(self.homes.len(), "home", "homes")
        )
    }
}

/// Which of `o`'s homes, plants and supplies to add: anything whose id isn't here yet, as this phone's own
/// (nothing of its server copy), photos renamed by `renamed` (old name → the name kept here; a photo that didn't come
/// is left out, a journal photo emptied).
pub fn import(
    o: &Obj,
    have_home: &dyn Fn(&str) -> bool,
    have_plant: &dyn Fn(&str) -> bool,
    have_supply: &dyn Fn(&str) -> bool,
    renamed: &dyn Fn(&str) -> Option<String>,
    now: i64,
    new_id: &mut dyn FnMut() -> String,
) -> Added {
    let mut out = Added::default();
    for h in json::objects(o, "homes") {
        let mut h = Home::from_json(h, now, new_id);
        if have_home(&h.id) || out.homes.iter().any(|x| x.id == h.id) {
            continue;
        }
        h.remote = model::Remote::default();
        out.homes.push(h);
    }
    for p in json::objects(o, "plants") {
        let mut p = Plant::from_json(p, now, new_id);
        if have_plant(&p.id) || out.plants.iter().any(|x| x.id == p.id) {
            continue;
        }
        p.photos = p.photos.iter().filter_map(|n| renamed(n)).collect();
        for e in p.log.iter_mut().filter(|e| !e.photo.is_empty()) {
            e.photo = renamed(&e.photo).unwrap_or_default();
        }
        for u in &mut p.progress {
            u.photos = u.photos.iter().filter_map(|n| renamed(n)).collect();
        }
        p.remote = model::Remote::default();
        p.view_only = false;
        out.plants.push(p);
    }
    for s in json::objects(o, "supplies") {
        let s = Supply::from_json(s, new_id);
        if !have_supply(&s.id) && !out.supplies.iter().any(|x| x.id == s.id) {
            out.supplies.push(s);
        }
    }
    out
}

/// What Send once sends for some plants (and their home, when a whole home is sent): clean copies (no server copy,
/// no sharing, no sensor; a home and spot only with the home; a parent only when it goes too) and which photos fit
/// in [`SEND_PHOTOS_MAX`], newest first (`size` gives a photo's size, None when it isn't here). Returns the JSON,
/// the photos, and whether every photo fits.
pub fn send_once(
    plants: &[Plant],
    home: Option<&Home>,
    size: &dyn Fn(&str) -> Option<u64>,
) -> (Obj, Vec<String>, bool) {
    let ids: Vec<&str> = plants.iter().map(|p| p.id.as_str()).collect();
    let clean: Vec<Plant> = plants
        .iter()
        .map(|p| {
            let mut c = p.clone();
            c.home_id = home.map(|h| h.id.clone()).unwrap_or_default();
            if home.is_none() {
                c.spot_id.clear();
            }
            if !ids.contains(&c.parent_id.as_str()) {
                c.parent_id.clear();
            }
            c.remote = model::Remote::default();
            c.view_only = false;
            c.sensor.clear();
            c
        })
        .collect();
    let mut room = SEND_PHOTOS_MAX;
    let mut all = true;
    let mut photos: Vec<String> = Vec::new();
    let names = clean.iter().flat_map(|p| {
        p.photos
            .iter()
            .rev()
            .chain(p.log.iter().map(|e| &e.photo))
            .chain(p.progress.iter().flat_map(|u| u.photos.iter()))
            .cloned()
            .collect::<Vec<_>>()
    });
    for n in names {
        if n.is_empty() || photos.contains(&n) {
            continue;
        }
        let Some(len) = size(&n) else { continue };
        if len > room {
            all = false;
            continue;
        }
        room -= len;
        photos.push(n);
    }
    let mut o = Obj::new();
    o.insert("app".into(), json!(APP));
    o.insert("version".into(), json!(1));
    let homes: Vec<Value> = home
        .map(|h| {
            let mut c = h.clone();
            c.remote = model::Remote::default();
            vec![Value::Object(c.to_json())]
        })
        .unwrap_or_default();
    o.insert("homes".into(), Value::Array(homes));
    o.insert(
        "plants".into(),
        Value::Array(clean.iter().map(|p| Value::Object(p.to_json())).collect()),
    );
    (o, photos, all)
}

/// Send once's text for a zip.
pub fn send_text(zip: &[u8]) -> String {
    format!(
        "{SEND_PREFIX}{}",
        base64::engine::general_purpose::STANDARD.encode(zip)
    )
}

/// The zip in Send once's text, or None when it isn't ours (or is too big).
pub fn read_send(text: &str) -> Option<Vec<u8>> {
    let b64 = text.trim().strip_prefix(SEND_PREFIX)?;
    let bytes = base64::engine::general_purpose::STANDARD
        .decode(b64.trim())
        .ok()?;
    (bytes.len() as u64 <= MAX_FILE).then_some(bytes)
}

fn iso(at: i64, tz: &TimeZone) -> String {
    Timestamp::from_millisecond(at)
        .map(|t| {
            t.to_zoned(tz.clone())
                .strftime("%Y-%m-%dT%H:%M:%S%:z")
                .to_string()
        })
        .unwrap_or_default()
}

/// Plants as CSV: one row each (UTF-8, a header row, cells guarded against formulas). Measurements and pots in cm,
/// as Plants keeps them; `date` writes a date the region's way.
pub fn plants_csv(
    plants: &[Plant],
    homes: &[Home],
    date: &dyn Fn(i64) -> String,
    tz: &TimeZone,
) -> String {
    let mut out = csv::line(
        &[
            "Name",
            "Scientific name",
            "Home",
            "Spot",
            "Status",
            "Pet safety",
            "Light it needs",
            "Pot size (cm)",
            "Water every (days)",
            "Last watered",
            "Last watered (ISO)",
            "Feed every (days)",
            "Last fed",
            "Last fed (ISO)",
            "Latest height (cm)",
            "Latest spread (cm)",
            "Latest leaves",
        ],
        csv::Quote::WhenNeeded,
    );
    let num = |v: Option<f64>| v.map(crate::units::one_decimal).unwrap_or_default();
    for p in plants {
        let home = homes.iter().find(|h| h.id == p.home_id);
        let spot = home.and_then(|h| h.spot(&p.spot_id));
        let when = |t: Task| {
            let at = p.last(t);
            if at > 0 {
                (date(at), iso(at, tz))
            } else {
                (String::new(), String::new())
            }
        };
        let latest = |m: progress::Measure| p.progress.iter().rev().find_map(|u| m.of(u));
        let (w, wi) = when(Task::Water);
        let (f, fi) = when(Task::Fertilise);
        let every = |t: Task| match p.every(t) {
            0 => String::new(),
            n => n.to_string(),
        };
        let cells = [
            p.name.clone(),
            p.scientific.clone(),
            home.map(|h| h.name.clone()).unwrap_or_default(),
            spot.map(|s| s.name.clone()).unwrap_or_default(),
            status_word(&p.status).into(),
            match p.toxicity.as_str() {
                "toxic" => "Toxic",
                "safe" => "Safe",
                _ => "Not known",
            }
            .into(),
            p.light_need.clone(),
            if p.pot_cm > 0 {
                p.pot_cm.to_string()
            } else {
                String::new()
            },
            every(Task::Water),
            w,
            wi,
            every(Task::Fertilise),
            f,
            fi,
            num(latest(progress::Measure::Height)),
            num(latest(progress::Measure::Spread)),
            num(latest(progress::Measure::Leaves)),
        ];
        out.push_str(&csv::line(&cells, csv::Quote::WhenNeeded));
    }
    out
}

/// A status in words.
pub fn status_word(s: &str) -> &'static str {
    match s {
        model::status::WISHLIST => "Wishlist",
        model::status::PROPAGATING => "Propagating",
        model::status::GONE => "Gone",
        _ => "Growing",
    }
}

/// The care journal as CSV: one row per entry and progress update, newest first (date, ISO date, plant, what, by,
/// note, measurements). `me` is the name for entries you made ("" leaves it empty).
pub fn journal_csv(
    plants: &[Plant],
    date: &dyn Fn(i64) -> String,
    tz: &TimeZone,
    me: &str,
) -> String {
    let mut out = csv::line(
        &[
            "Date",
            "Date (ISO)",
            "Plant",
            "What",
            "By",
            "Note",
            "Measurements",
        ],
        csv::Quote::WhenNeeded,
    );
    let mut rows: Vec<(i64, [String; 7])> = Vec::new();
    for p in plants {
        for item in journal(p) {
            let (at, what, by, note, measures) = match item {
                JournalItem::Entry(e) => (
                    e.at,
                    model::kind::done_name(&e.kind).to_string(),
                    e.by.clone(),
                    e.text.clone(),
                    String::new(),
                ),
                JournalItem::Update(u) => {
                    let mut m = Vec::new();
                    for ms in progress::Measure::ALL {
                        if let Some(v) = ms.of(u) {
                            m.push(format!("{} {}", ms.name(), ms.shown(v, true)));
                        }
                    }
                    if let Some(h) = Health::of(&u.health) {
                        m.push(h.word().into());
                    }
                    (
                        u.at,
                        "Progress update".to_string(),
                        u.by.clone(),
                        u.note.clone(),
                        m.join("; "),
                    )
                }
            };
            let by = if by.is_empty() { me.to_string() } else { by };
            rows.push((
                at,
                [
                    date(at),
                    iso(at, tz),
                    p.name.clone(),
                    what,
                    by,
                    note,
                    measures,
                ],
            ));
        }
    }
    rows.sort_by_key(|(at, _)| std::cmp::Reverse(*at));
    for (_, cells) in rows {
        out.push_str(&csv::line(&cells, csv::Quote::WhenNeeded));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{kind, LogEntry, Progress};
    use std::io::Cursor;

    fn ids() -> impl FnMut() -> String {
        let mut n = 0;
        move || {
            n += 1;
            format!("id{n}")
        }
    }

    fn sample() -> (Vec<Home>, Vec<Plant>, Vec<Supply>) {
        let h = Home::new("h1", "Home", 1);
        let mut theirs = Home::new("h2", "Mum's", 1);
        theirs.remote.owner = "Mum".into();
        let mut p = Plant::new("p1", "Monstera", 1);
        p.home_id = "h1".into();
        p.photos = vec!["a.jpg".into()];
        let mut e = LogEntry::new("l1", kind::PHOTO, 2, "", "");
        e.photo = "b.jpg".into();
        p.log.push(e);
        p.progress.push(Progress::from_json(
            &json::object(r#"{"id":"u","at":3,"photos":["c.jpg"],"height":82}"#).unwrap(),
            &mut ids(),
        ));
        p.remote = model::Remote {
            remote: "x.p1".into(),
            rev: 2,
            dirty: false,
            owner: String::new(),
            share: "household".into(),
        };
        let s = Supply::from_json(
            &json::object(r#"{"id":"s1","name":"Neem oil","low":true}"#).unwrap(),
            &mut ids(),
        );
        (vec![h, theirs], vec![p], vec![s])
    }

    #[test]
    fn the_zip_both_ways() {
        let (homes, plants, supplies) = sample();
        let j = plants_json(&homes, &plants, &supplies);
        assert_eq!(json::list(&j, "homes").len(), 1); // only your own
        let photos = photos_of(&plants);
        assert_eq!(photos, vec!["a.jpg", "b.jpg", "c.jpg"]);
        let zip = write_zip(Cursor::new(Vec::new()), &j, true, &photos, &mut |n| {
            (n != "c.jpg").then(|| n.as_bytes().to_vec())
        })
        .unwrap()
        .into_inner();
        let opened = open_zip(Cursor::new(zip)).unwrap();
        assert_eq!(opened.photos.len(), 2);
        let added = import(
            &opened.json,
            &|_| false,
            &|_| false,
            &|_| false,
            &|n| (n != "c.jpg").then(|| format!("new-{n}")),
            0,
            &mut ids(),
        );
        assert_eq!(added.words(), "Added 1 plant and 1 home");
        let p = &added.plants[0];
        assert_eq!(p.photos, vec!["new-a.jpg"]);
        assert_eq!(p.log[0].photo, "new-b.jpg");
        assert!(p.progress[0].photos.is_empty());
        assert_eq!(p.progress[0].height, Some(82.0));
        assert_eq!(p.remote, model::Remote::default());
        assert_eq!(added.supplies.len(), 1);
        // again: nothing new
        let again = import(
            &opened.json,
            &|_| true,
            &|_| true,
            &|_| true,
            &|_| None,
            0,
            &mut ids(),
        );
        assert_eq!(again.words(), "Added 0 plants and 0 homes");
    }

    #[test]
    fn a_0204_export_imports() {
        // shaped as 0.20.4's PlantsData writes it (toString(1)), with no progress
        let text = "{\n \"app\": \"plenty-plants\",\n \"version\": 1,\n \"homes\": [{\"id\": \"h\", \"name\": \"Home\", \"lat\": -35.3, \"lon\": 149.1, \"climate\": \"tropical\", \"spots\": [{\"id\": \"s\", \"name\": \"Lounge\", \"light\": \"bright\", \"outdoors\": false, \"lux\": 0, \"luxAt\": 0}], \"created\": 1, \"changed\": 1, \"remote\": \"\", \"rev\": 0, \"dirty\": false, \"owner\": \"\", \"share\": \"\"}],\n \"plants\": [{\"id\": \"p\", \"name\": \"Fern\", \"every\": {\"water\": 4}, \"last\": {}, \"snoozed\": {}, \"photos\": [\"f.jpg\"], \"log\": [], \"homeId\": \"h\", \"spotId\": \"s\"}],\n \"supplies\": []\n}";
        let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
        zip.start_file("plants.json", zip::write::SimpleFileOptions::default())
            .unwrap();
        zip.write_all(text.as_bytes()).unwrap();
        zip.start_file("photos/f.jpg", zip::write::SimpleFileOptions::default())
            .unwrap();
        zip.write_all(b"jpeg").unwrap();
        let bytes = zip.finish().unwrap().into_inner();
        let o = open_zip(Cursor::new(bytes)).unwrap();
        let added = import(
            &o.json,
            &|_| false,
            &|_| false,
            &|_| false,
            &|n| Some(n.to_string()),
            0,
            &mut ids(),
        );
        assert_eq!(added.plants[0].every(Task::Water), 4);
        assert_eq!(added.homes[0].spots[0].light, "bright");
        assert!(added.plants[0].progress.is_empty());
    }

    #[test]
    fn not_ours_is_refused() {
        let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
        zip.start_file("plants.json", zip::write::SimpleFileOptions::default())
            .unwrap();
        zip.write_all(br#"{"app":"Plenty Recipes"}"#).unwrap();
        let bytes = zip.finish().unwrap().into_inner();
        assert_eq!(open_zip(Cursor::new(bytes)).err(), Some(Problem::NotOurs));
        assert_eq!(
            open_zip(Cursor::new(b"not a zip".to_vec())).err(),
            Some(Problem::NotOurs)
        );
        assert_eq!(Problem::NotOurs.words(), "That isn't a Plenty Plants file");
    }

    #[test]
    fn send_once_both_ways() {
        let (homes, mut plants, _) = sample();
        plants[0].parent_id = "not-sent".into();
        plants[0].sensor = "sensor.x".into();
        let (o, photos, all) = send_once(&plants, None, &|n| {
            Some(if n == "b.jpg" { SEND_PHOTOS_MAX } else { 10 })
        });
        assert!(!all);
        assert_eq!(photos, vec!["a.jpg", "c.jpg"]);
        let p = &json::objects(&o, "plants").next().cloned().unwrap();
        assert_eq!(json::text(p, "homeId"), "");
        assert_eq!(json::text(p, "parentId"), "");
        assert_eq!(json::text(p, "sensor"), "");
        assert_eq!(json::text(p, "remote"), "");
        assert_eq!(json::text(p, "share"), "");
        let (with_home, _, _) = send_once(&plants, homes.first(), &|_| Some(1));
        assert_eq!(json::list(&with_home, "homes").len(), 1);
        let zip = write_zip(Cursor::new(Vec::new()), &o, false, &photos, &mut |n| {
            Some(n.as_bytes().to_vec())
        })
        .unwrap()
        .into_inner();
        let text = send_text(&zip);
        assert!(text.starts_with("PLENTYPLANTS1:"));
        assert_eq!(read_send(&format!("  {text}\n")).unwrap(), zip);
        assert!(read_send("PLENTYRECIPES1:AAAA").is_none());
    }

    #[test]
    fn csv_files() {
        let tz = TimeZone::get("Australia/Brisbane").unwrap();
        let (homes, mut plants, _) = sample();
        plants[0].set_every(Task::Water, 7);
        plants[0].set_last(Task::Water, 1_765_800_000_000);
        plants[0].name = "=cmd".into();
        let c = plants_csv(&plants, &homes, &|_| "15/12/2025".into(), &tz);
        let lines: Vec<&str> = c.lines().collect();
        assert_eq!(lines.len(), 2);
        assert!(lines[0].starts_with("Name,Scientific name,Home"));
        assert!(lines[1].starts_with(
            "'=cmd,,Home,,Growing,Not known,,,7,15/12/2025,2025-12-15T22:00:00+10:00,"
        ));
        assert!(lines[1].ends_with(",82,,"));
        let j = journal_csv(&plants, &|at| format!("d{at}"), &tz, "Declan");
        let jl: Vec<&str> = j.lines().collect();
        assert_eq!(jl.len(), 3);
        assert!(jl[1].starts_with("d3,"));
        assert!(jl[1].contains("Progress update,Declan,,Height 82 cm"));
        assert!(jl[2].contains(",Photo,Declan,"));
    }

    #[test]
    fn export_names() {
        let tz = TimeZone::get("Australia/Brisbane").unwrap();
        assert_eq!(
            file_name(1_765_800_000_000, &tz),
            "plenty-plants-2025-12-15-2200.zip"
        );
    }
}
