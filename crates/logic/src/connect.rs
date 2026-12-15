//! One round with Plenty Connect (collections `planthomes` and `plants`, 0.20.4's `PlantsSync`, handover §7.4):
//! a server that doesn't keep plants yet is said once ("needs an update") and everything stays on the phone; homes
//! come down before plants, so a plant finds its home; this phone's own come back only when newer; changes to the
//! household's (or your other device's) go up with the last change winning; this phone's own new or changed homes and
//! plants go up as `<device prefix><id>`, shared as Who sees new plants says (or their home's sharing); photos go up
//! once each as files and come down checked against their hash; deletes go last. What the server turned down is
//! named ("Monstera wasn't kept: the server is full") and goes again next time. Records are the engine's (0.20.4's
//! exactly), so a 0.20.4 phone and this one share a household.

use std::collections::HashMap;

use plants::json::Obj;
use plants::model::{Home, Plant, Remote};
use plants::sync::{self as rules, HOMES, PLANTS};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};

use crate::keep::Kept;
use crate::phone::Phone;

/// The server, as a round needs it (plenty-sync's `Client` on the phone, a fake in tests).
pub trait Server {
    /// A signed call. An error's text starts with its code when the server gave one (`unknown-collection: …`).
    fn call(&self, method: &str, path: &str, body: Option<&Value>) -> Result<Value, String>;
    /// Sends a file (`/api/v1/files`): its hash as the server names it.
    fn upload(&self, bytes: &[u8], mime: &str) -> Result<String, String>;
    /// Fetches a file.
    fn download(&self, path: &str) -> Result<Vec<u8>, String>;
    /// Your person id.
    fn person(&self) -> Option<String>;
    /// What the server says about itself (`hello`).
    fn hello(&self) -> Option<Value> {
        None
    }
    /// This device's record prefix (`<12 letters of its id>.`).
    fn prefix(&self) -> Option<String> {
        None
    }
    /// The household's people: (id, name).
    fn people(&self) -> Vec<(String, String)> {
        Vec::new()
    }
    /// Your name on the server.
    fn person_name(&self) -> Option<String> {
        None
    }
}

/// The most pages one pull takes.
pub const MAX_PAGES: usize = 50;
/// The most photos fetched in a round.
pub const MAX_DOWNLOADS: usize = 60;

/// Plants' words for a refusal it knows.
pub fn refusal(code: &str) -> &'static str {
    match code {
        "full" => "the server is full",
        "too-big" => "it's too big for the server",
        "private-only" => "this server only keeps things private",
        _ => "the server turned it down",
    }
}

/// The server can't keep plants yet.
pub const SERVER_UPDATE: &str =
    "Your Plenty Connect server needs an update before it can keep plants.";

fn data_hash(o: &Obj) -> String {
    let h = Sha256::digest(Value::Object(o.clone()).to_string().as_bytes());
    h.iter().take(12).map(|b| format!("{b:02x}")).collect()
}

struct Round<'a> {
    k: &'a mut Kept,
    server: &'a dyn Server,
    me: String,
    prefix: String,
    names: HashMap<String, String>,
    downloads: usize,
    now: i64,
    refused: Vec<(String, String)>,
}

impl Round<'_> {
    fn upload(&mut self, name: &str) -> Option<String> {
        if name.is_empty() {
            return None;
        }
        if let Some(h) = self.k.state.server_hashes.get(name) {
            return Some(h.clone());
        }
        let bytes = self.k.photo_bytes(name)?;
        let h = self.server.upload(&bytes, "image/jpeg").ok()?;
        self.k.state.server_hashes.insert(name.into(), h.clone());
        Some(h)
    }

    fn download(&mut self, hash: &str) -> Option<String> {
        if !rules::is_hash(hash) {
            return None;
        }
        if let Some(n) = self.k.photo_named(hash) {
            self.k.state.server_hashes.insert(n.clone(), hash.into());
            return Some(n);
        }
        if self.downloads >= MAX_DOWNLOADS {
            return None;
        }
        self.downloads += 1;
        let bytes = self
            .server
            .download(&format!("/api/v1/files/{hash}"))
            .ok()?;
        let n = self.k.keep_photo(hash, &bytes)?;
        self.k.state.server_hashes.insert(n.clone(), hash.into());
        Some(n)
    }

    fn owner_name(&self, owner: &str) -> String {
        if owner == self.me || owner.is_empty() {
            String::new()
        } else if owner == "household" {
            "The household".into()
        } else {
            self.names
                .get(owner)
                .cloned()
                .unwrap_or_else(|| "Someone".into())
        }
    }

    fn home_ref(&self, id: &str) -> String {
        match self.k.home(id) {
            Some(h) if !h.remote.remote.is_empty() => h.remote.remote.clone(),
            Some(h) => format!("{}{}", self.prefix, h.id),
            None => String::new(),
        }
    }

    fn plant_ref(&self, id: &str) -> String {
        match self.k.plant(id) {
            Some(p) if !p.remote.remote.is_empty() => p.remote.remote.clone(),
            Some(p) => format!("{}{}", self.prefix, p.id),
            None => String::new(),
        }
    }

    fn plant_data(&mut self, p: &Plant) -> Obj {
        let home = self.home_ref(&p.home_id);
        let parent = self.plant_ref(&p.parent_id);
        let mut names: Vec<String> = p.all_photos();
        names.dedup();
        let mut hashes: HashMap<String, String> = HashMap::new();
        for n in names {
            if let Some(h) = self.upload(&n) {
                hashes.insert(n, h);
            }
        }
        rules::plant_record(p, &home, &parent, &mut |n| hashes.get(n).cloned())
    }

    fn local_home(&self, reference: &str) -> String {
        rules::local_ref(&self.prefix, reference, |r| {
            self.k
                .homes
                .iter()
                .find(|h| h.remote.remote == r)
                .map(|h| h.id.clone())
        })
    }

    fn local_plant(&self, reference: &str) -> String {
        rules::local_ref(&self.prefix, reference, |r| {
            self.k
                .plants
                .iter()
                .find(|p| p.remote.remote == r)
                .map(|p| p.id.clone())
        })
    }

    fn photos_here(&mut self, o: &mut Obj) {
        let hashes = rules::record_hashes(o);
        let mut named: HashMap<String, String> = HashMap::new();
        for h in hashes {
            if let Some(n) = self.download(&h) {
                named.insert(h, n);
            }
        }
        rules::record_photos_here(o, &mut |h| named.get(h).cloned());
    }

    fn pull(&mut self, collection: &str) -> Result<(), String> {
        for _ in 0..MAX_PAGES {
            let since = self.k.state.own.since.get(collection).copied().unwrap_or(0);
            let answer = self.server.call(
                "GET",
                &format!("/api/v1/sync?c={collection}&since={since}&limit=500"),
                None,
            )?;
            let changes = answer
                .get("changes")
                .and_then(Value::as_array)
                .cloned()
                .unwrap_or_default();
            for ch in changes {
                self.take(collection, &ch);
            }
            let until = answer.get("until").and_then(Value::as_i64).unwrap_or(since);
            self.k.state.own.since.insert(collection.into(), until);
            let more = answer.get("more").and_then(Value::as_bool) == Some(true) && until > since;
            if !more {
                break;
            }
        }
        Ok(())
    }

    fn take(&mut self, collection: &str, ch: &Value) {
        let Some(sid) = ch.get("id").and_then(Value::as_str) else {
            return;
        };
        let deleted = ch.get("deleted").and_then(Value::as_bool) == Some(true);
        let data = ch.get("data").and_then(Value::as_object).cloned();
        let rev = ch.get("rev").and_then(Value::as_i64).unwrap_or(0);
        let owner = ch
            .get("owner")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string();
        let share = ch
            .get("share")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string();
        let now = self.now;
        if let Some(own) = sid.strip_prefix(&self.prefix) {
            // one of this phone's own, changed elsewhere: taken when it's newer
            let Some(mut o) = data.filter(|_| !deleted) else {
                return;
            };
            let theirs = o.get("changed").and_then(Value::as_i64).unwrap_or(0);
            if collection == HOMES {
                let Some(mine) = self
                    .k
                    .home(own)
                    .filter(|h| h.remote.remote.is_empty())
                    .cloned()
                else {
                    return;
                };
                if !rules::newer(theirs, mine.changed) {
                    return;
                }
                let h = rules::home_from_record(&o, own, mine.remote.clone(), Some(&mine), now);
                let _ = self.k.save_home(h, now);
            } else {
                let Some(mine) = self
                    .k
                    .plant(own)
                    .filter(|p| p.remote.remote.is_empty())
                    .cloned()
                else {
                    return;
                };
                if !rules::newer(theirs, mine.changed) {
                    return;
                }
                self.photos_here(&mut o);
                let home = self.local_home(o.get("homeId").and_then(Value::as_str).unwrap_or(""));
                let parent =
                    self.local_plant(o.get("parentId").and_then(Value::as_str).unwrap_or(""));
                let p = rules::plant_from_record(
                    &o,
                    own,
                    &home,
                    &parent,
                    mine.remote.clone(),
                    false,
                    Some(&mine),
                    now,
                );
                let _ = self.k.save_plant(p, now);
            }
            return;
        }
        let local = rules::local_id(sid);
        if collection == HOMES {
            let known = self
                .k
                .homes
                .iter()
                .find(|h| h.remote.remote == sid)
                .cloned();
            let id = known.as_ref().map_or(local, |h| h.id.clone());
            let Some(o) = data.filter(|_| !deleted) else {
                if known.is_some() {
                    self.k.homes.retain(|h| h.id != id);
                    let _ = self.k.store.forget(crate::keep::coll::HOME, &id);
                }
                return;
            };
            if known.as_ref().is_some_and(|h| h.remote.dirty) {
                return;
            }
            let remote = Remote {
                remote: sid.into(),
                rev,
                dirty: false,
                owner: self.owner_name(&owner),
                share,
            };
            let h = rules::home_from_record(&o, &id, remote, known.as_ref(), now);
            let _ = self.k.save_home(h, now);
        } else {
            let known = self
                .k
                .plants
                .iter()
                .find(|p| p.remote.remote == sid)
                .cloned();
            let id = known.as_ref().map_or(local, |p| p.id.clone());
            let Some(mut o) = data.filter(|_| !deleted) else {
                if known.is_some() {
                    self.k.plants.retain(|p| p.id != id);
                    let _ = self.k.store.forget(crate::keep::coll::PLANT, &id);
                }
                return;
            };
            if known.as_ref().is_some_and(|p| p.remote.dirty) {
                return;
            }
            self.photos_here(&mut o);
            let home = self.local_home(o.get("homeId").and_then(Value::as_str).unwrap_or(""));
            let parent = self.local_plant(o.get("parentId").and_then(Value::as_str).unwrap_or(""));
            let view_only = owner != self.me
                && !plenty_ui::share::can_edit(Some(&share), Some(&owner), Some(&self.me));
            let remote = Remote {
                remote: sid.into(),
                rev,
                dirty: false,
                owner: self.owner_name(&owner),
                share,
            };
            let p = rules::plant_from_record(
                &o,
                &id,
                &home,
                &parent,
                remote,
                view_only,
                known.as_ref(),
                now,
            );
            let _ = self.k.save_plant(p, now);
        }
    }

    fn post(&mut self, change: Value) -> Result<Value, String> {
        let answer = self.server.call(
            "POST",
            "/api/v1/sync",
            Some(&json!({"lastWins": true, "changes": [change]})),
        )?;
        Ok(answer
            .get("results")
            .and_then(Value::as_array)
            .and_then(|a| a.first().cloned())
            .unwrap_or(Value::Null))
    }

    fn refused(&mut self, name: &str, r: &Value) {
        let code = r.get("error").and_then(Value::as_str).unwrap_or("");
        let words = r
            .get("message")
            .and_then(Value::as_str)
            .filter(|m| !m.trim().is_empty())
            .map(str::to_string)
            .unwrap_or_else(|| refusal(code).to_string());
        self.refused.push((name.to_string(), words));
    }

    fn push_edits(&mut self, collection: &str) -> Result<(), String> {
        if collection == HOMES {
            let dirty: Vec<Home> = self
                .k
                .homes
                .iter()
                .filter(|h| !h.remote.remote.is_empty() && h.remote.dirty)
                .cloned()
                .collect();
            for h in dirty {
                let mut c = json!({"c": HOMES, "id": h.remote.remote, "base": h.remote.rev, "deleted": false, "data": Value::Object(rules::home_record(&h))});
                if h.remote.owner.is_empty() && !h.remote.share.is_empty() {
                    if let Some(m) = c.as_object_mut() {
                        m.insert("share".into(), json!(h.remote.share));
                    }
                }
                let r = self.post(c)?;
                if r.get("ok").and_then(Value::as_bool) == Some(true) {
                    let mut h2 = h.clone();
                    h2.remote.rev = r.get("rev").and_then(Value::as_i64).unwrap_or(h.remote.rev);
                    h2.remote.dirty = false;
                    let _ = self.k.save_home(h2, self.now);
                } else {
                    self.refused(&h.name, &r);
                }
            }
        } else {
            let dirty: Vec<Plant> = self
                .k
                .plants
                .iter()
                .filter(|p| !p.remote.remote.is_empty() && p.remote.dirty && !p.view_only)
                .cloned()
                .collect();
            for p in dirty {
                let data = self.plant_data(&p);
                let mut c = json!({"c": PLANTS, "id": p.remote.remote, "base": p.remote.rev, "deleted": false, "data": Value::Object(data)});
                if p.remote.owner.is_empty() && !p.remote.share.is_empty() {
                    if let Some(m) = c.as_object_mut() {
                        m.insert("share".into(), json!(p.remote.share));
                    }
                }
                let r = self.post(c)?;
                if r.get("ok").and_then(Value::as_bool) == Some(true) {
                    let mut p2 = p.clone();
                    p2.remote.rev = r.get("rev").and_then(Value::as_i64).unwrap_or(p.remote.rev);
                    p2.remote.dirty = false;
                    let _ = self.k.save_plant(p2, self.now);
                } else {
                    self.refused(&p.name, &r);
                }
            }
        }
        Ok(())
    }

    fn push_own(&mut self, collection: &str) -> Result<(), String> {
        let who_sees = self.k.words("who_sees");
        let records: Vec<(String, String, Obj, String)> = if collection == HOMES {
            self.k
                .homes
                .iter()
                .filter(|h| h.remote.remote.is_empty())
                .map(|h| {
                    (
                        h.id.clone(),
                        h.name.clone(),
                        rules::home_record(h),
                        rules::share_for_new(&h.remote.share, "", &who_sees),
                    )
                })
                .collect()
        } else {
            let own: Vec<Plant> = self
                .k
                .plants
                .iter()
                .filter(|p| p.remote.remote.is_empty())
                .cloned()
                .collect();
            own.iter()
                .map(|p| {
                    let home_share = self
                        .k
                        .home(&p.home_id)
                        .map(|h| h.remote.share.clone())
                        .unwrap_or_default();
                    (
                        p.id.clone(),
                        p.name.clone(),
                        self.plant_data(p),
                        rules::share_for_new(&p.remote.share, &home_share, &who_sees),
                    )
                })
                .collect()
        };
        for (id, name, data, share) in records {
            let sid = format!("{}{id}", self.prefix);
            let hash = data_hash(&data);
            let (base, last) = self
                .k
                .state
                .own
                .sent
                .get(&sid)
                .cloned()
                .unwrap_or((0, String::new()));
            if last == hash {
                continue;
            }
            let r = self.post(json!({"c": collection, "id": sid, "base": base, "share": share, "deleted": false, "data": Value::Object(data)}))?;
            if r.get("ok").and_then(Value::as_bool) == Some(true) {
                let rev = r.get("rev").and_then(Value::as_i64).unwrap_or(base);
                self.k.state.own.sent.insert(sid, (rev, hash));
            } else if r.get("conflict").and_then(Value::as_bool) == Some(true) {
                let rev = r
                    .get("current")
                    .and_then(|c| c.get("rev"))
                    .and_then(Value::as_i64)
                    .unwrap_or(base);
                self.k.state.own.sent.insert(sid, (rev, String::new()));
            } else {
                self.refused(&name, &r);
            }
        }
        Ok(())
    }

    fn push_deletes(&mut self) -> Result<(), String> {
        let list = self.k.state.deletes.clone();
        if list.is_empty() {
            return Ok(());
        }
        let changes: Vec<Value> = list
            .iter()
            .map(|d| json!({"c": d.collection, "id": d.id, "base": 0, "deleted": true}))
            .collect();
        self.server.call(
            "POST",
            "/api/v1/sync",
            Some(&json!({"lastWins": true, "changes": changes})),
        )?;
        self.k.state.deletes.retain(|d| !list.contains(d));
        // own records deleted here: forgotten as sent
        Ok(())
    }
}

/// One round. The problem in words (None: all went), or Err when it stopped.
pub fn round(
    k: &mut Kept,
    phone: &dyn Phone,
    server: &dyn Server,
) -> Result<Option<String>, String> {
    let (Some(me), Some(prefix)) = (server.person(), server.prefix()) else {
        return Ok(None);
    };
    let homes_on = k.state.own.send_homes;
    let plants_on = k.state.own.send_plants;
    if !homes_on && !plants_on {
        return Ok(None);
    }
    let known: Option<Vec<String>> = server.hello().and_then(|h| {
        h.get("collections").and_then(Value::as_array).map(|a| {
            a.iter()
                .filter_map(|x| x.as_str().map(str::to_string))
                .collect()
        })
    });
    if let Some(known) = known {
        if !(known.iter().any(|c| c == HOMES) && known.iter().any(|c| c == PLANTS)) {
            k.state.own.server_too_old = true;
            let _ = k.save_state();
            return Ok(Some(SERVER_UPDATE.into()));
        }
    }
    k.state.own.server_too_old = false;
    let mut r = Round {
        server,
        me,
        prefix,
        names: server.people().into_iter().collect(),
        downloads: 0,
        now: phone.now(),
        refused: Vec::new(),
        k,
    };
    if homes_on {
        r.pull(HOMES)?;
    }
    if plants_on {
        r.pull(PLANTS)?;
    }
    if homes_on {
        r.push_edits(HOMES)?;
        r.push_own(HOMES)?;
    }
    if plants_on {
        r.push_edits(PLANTS)?;
        r.push_own(PLANTS)?;
    }
    r.push_deletes()?;
    let refused = std::mem::take(&mut r.refused);
    let k = r.k;
    k.state.own.last_sync = phone.now();
    let _ = k.save_state();
    phone.widgets_changed();
    phone.log(&format!("sync: done, {} turned down", refused.len()));
    Ok(summary(&refused))
}

/// What to say about what the server didn't keep: the first by name with why, and how many more.
pub fn summary(refused: &[(String, String)]) -> Option<String> {
    let (name, why) = refused.first()?;
    let first = if name.trim().is_empty() {
        format!("Something wasn't kept: {why}.")
    } else {
        format!("{} wasn't kept: {why}.", name.trim())
    };
    Some(match refused.len() - 1 {
        0 => first,
        1 => format!("{first} And 1 more."),
        n => format!("{first} And {n} more."),
    })
}

/// After leaving: what came from the server goes; this phone's own stay as its own.
pub fn left(k: &mut Kept, phone: &dyn Phone) {
    let now = phone.now();
    let gone_plants: Vec<String> = k
        .plants
        .iter()
        .filter(|p| !p.remote.remote.is_empty() && !p.remote.owner.is_empty())
        .map(|p| p.id.clone())
        .collect();
    for id in gone_plants {
        k.plants.retain(|p| p.id != id);
        let _ = k.store.forget(crate::keep::coll::PLANT, &id);
    }
    let gone_homes: Vec<String> = k
        .homes
        .iter()
        .filter(|h| !h.remote.remote.is_empty() && !h.remote.owner.is_empty())
        .map(|h| h.id.clone())
        .collect();
    for id in gone_homes {
        k.homes.retain(|h| h.id != id);
        let _ = k.store.forget(crate::keep::coll::HOME, &id);
    }
    let mine: Vec<Plant> = k
        .plants
        .iter()
        .filter(|p| !p.remote.remote.is_empty())
        .cloned()
        .collect();
    for mut p in mine {
        p.remote = Remote::default();
        let _ = k.save_plant(p, now);
    }
    let mine: Vec<Home> = k
        .homes
        .iter()
        .filter(|h| !h.remote.remote.is_empty())
        .cloned()
        .collect();
    for mut h in mine {
        h.remote = Remote::default();
        let _ = k.save_home(h, now);
    }
    k.state.server_hashes.clear();
    k.state.deletes.clear();
    k.state.own.since.clear();
    k.state.own.sent.clear();
    k.state.own.last_sync = 0;
    k.state.own.last_problem = None;
    k.state.own.server_too_old = false;
    let _ = k.save_state();
}

/// The line on Plenty Connect's page while the server can't keep plants.
pub fn note(k: &Kept, joined: bool) -> Option<String> {
    (joined && k.state.own.server_too_old).then(|| SERVER_UPDATE.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::act;
    use crate::fake::Fake;
    use plants::library::Library;
    use std::cell::RefCell;

    struct FakeServer {
        posted: RefCell<Vec<Value>>,
    }

    impl Server for FakeServer {
        fn call(&self, method: &str, path: &str, body: Option<&Value>) -> Result<Value, String> {
            if method == "POST" {
                self.posted
                    .borrow_mut()
                    .push(body.cloned().unwrap_or_default());
                return Ok(json!({"results": [{"ok": true, "rev": 4}]}));
            }
            if path.contains("c=planthomes") {
                return Ok(
                    json!({"changes": [{"id": "abc.h1", "rev": 2, "owner": "p2", "share": "household",
                    "data": {"name": "Mum's place", "spots": [], "created": 1, "changed": 1}}], "until": 3}),
                );
            }
            Ok(
                json!({"changes": [{"id": "abc.p1", "rev": 5, "owner": "p2", "share": "household",
                "data": {"name": "Fern", "homeId": "abc.h1", "every": {"water": 3}, "changed": 2}}], "until": 6}),
            )
        }
        fn upload(&self, b: &[u8], _m: &str) -> Result<String, String> {
            Ok(plants::sync::hash_of(b))
        }
        fn download(&self, _p: &str) -> Result<Vec<u8>, String> {
            Err("none".into())
        }
        fn person(&self) -> Option<String> {
            Some("p1".into())
        }
        fn prefix(&self) -> Option<String> {
            Some("dev123456789.".into())
        }
        fn people(&self) -> Vec<(String, String)> {
            vec![("p2".into(), "Emily".into())]
        }
        fn hello(&self) -> Option<Value> {
            Some(json!({"collections": ["planthomes", "plants"]}))
        }
    }

    #[test]
    fn the_household_comes_down_and_yours_go_up_once() {
        let t = tempfile::tempdir().unwrap();
        let f = Fake::new(t.path().to_path_buf());
        let mut k = Kept::open(&f).unwrap();
        let lib = Library::built_in();
        let h = act::add_home(&mut k, &f, "Home").unwrap();
        act::add_plant(
            &mut k,
            &f,
            &lib,
            act::NewPlant {
                name: "Basil".into(),
                home: h.clone(),
                ..Default::default()
            },
            "",
        )
        .unwrap();
        let s = FakeServer {
            posted: RefCell::new(Vec::new()),
        };
        assert_eq!(round(&mut k, &f, &s).unwrap(), None);
        let fern = k.plants.iter().find(|p| p.name == "Fern").unwrap();
        assert_eq!(fern.remote.owner, "Emily");
        let mums = k.homes.iter().find(|h| h.name == "Mum's place").unwrap();
        assert_eq!(fern.home_id, mums.id);
        let posted = s.posted.borrow().len();
        assert_eq!(posted, 2, "your home and your plant");
        let ids: Vec<String> = s
            .posted
            .borrow()
            .iter()
            .map(|b| b["changes"][0]["id"].as_str().unwrap().to_string())
            .collect();
        assert!(ids.contains(&format!("dev123456789.{h}")));
        // nothing changed: nothing goes again
        round(&mut k, &f, &s).unwrap();
        assert_eq!(s.posted.borrow().len(), posted);
        left(&mut k, &f);
        assert!(k.plants.iter().all(|p| p.name != "Fern"));
        assert!(k.plants.iter().any(|p| p.name == "Basil"));
    }

    #[test]
    fn an_older_server_is_said_once() {
        struct Old;
        impl Server for Old {
            fn call(&self, _m: &str, _p: &str, _b: Option<&Value>) -> Result<Value, String> {
                Err("x".into())
            }
            fn upload(&self, _b: &[u8], _m: &str) -> Result<String, String> {
                Err("x".into())
            }
            fn download(&self, _p: &str) -> Result<Vec<u8>, String> {
                Err("x".into())
            }
            fn person(&self) -> Option<String> {
                Some("p".into())
            }
            fn prefix(&self) -> Option<String> {
                Some("d.".into())
            }
            fn hello(&self) -> Option<Value> {
                Some(json!({"collections": ["todos"]}))
            }
        }
        let t = tempfile::tempdir().unwrap();
        let f = Fake::new(t.path().to_path_buf());
        let mut k = Kept::open(&f).unwrap();
        assert_eq!(
            round(&mut k, &f, &Old).unwrap().as_deref(),
            Some(SERVER_UPDATE)
        );
        assert_eq!(note(&k, true).as_deref(), Some(SERVER_UPDATE));
        assert_eq!(
            summary(&[
                ("Fern".into(), "the server is full".into()),
                ("x".into(), "y".into())
            ])
            .unwrap(),
            "Fern wasn't kept: the server is full. And 1 more."
        );
    }
}
