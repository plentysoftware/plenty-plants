//! What's kept (handover §9): Plenty Core's store holds every home, plant, supply and recent scan as 0.20.4 wrote
//! them (the engine's shapes, unknown fields kept), with plants, homes and progress updates going to the store's
//! 30-day bin when deleted (no question: family answer 36). Photos stay files in 0.20.4's `files/photos`, under the
//! names 0.20.4 gave them, so plants, Plenty Connect's hashes and other devices all still find them. Beside the store,
//! `plants-app.json` keeps the settings, the home on show (this phone's own), the sync bookkeeping (photo hashes on
//! the server and for other devices, deletes still to send) and whether the takeover ran.
//!
//! The lists are loaded once and kept in memory; each change writes only what changed.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use plants::bin;
use plants::json::{self, Obj};
use plants::model::{Home, Plant, Scan, Supply};
use plants::sync::Delete;
use plenty_store::{Store, StoreError};
use serde_json::{json, Value};

use crate::phone::{Ids, Phone};

/// The app's state file, beside the store.
pub const STATE_FILE: &str = "plants-app.json";

/// The store's collections.
pub mod coll {
    /// Homes (with the bin).
    pub const HOME: &str = plants::bin::HOME;
    /// Plants (with the bin).
    pub const PLANT: &str = plants::bin::PLANT;
    /// Progress updates, only while in the bin (a live update lives on its plant).
    pub const PROGRESS: &str = plants::bin::PROGRESS;
    /// Supplies.
    pub const SUPPLY: &str = "supply";
    /// Recent scans.
    pub const SCAN: &str = "scan";
}

/// Where a binned home keeps which plants were in it.
const INSIDE: &str = "_inside";

/// Something that stopped keeping, in plain words.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Problem(pub String);

impl std::fmt::Display for Problem {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl From<StoreError> for Problem {
    fn from(e: StoreError) -> Problem {
        Problem(e.to_string())
    }
}

impl From<std::io::Error> for Problem {
    fn from(_: std::io::Error) -> Problem {
        Problem("The phone's storage couldn't be written. Is it full?".into())
    }
}

/// This phone's own state, beside the store.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct State {
    /// Plants' settings (`plenty_plants` and `plenty_plants_sources` keys), as plain JSON values.
    pub settings: BTreeMap<String, Value>,
    /// The home Today and Plants show ("" all homes): this phone's own.
    pub home: String,
    /// Photo name → its hash on Plenty Connect.
    pub server_hashes: BTreeMap<String, String>,
    /// Photo name → its SHA-256 for other devices.
    pub device_hashes: BTreeMap<String, String>,
    /// Server deletes still to send.
    pub deletes: Vec<Delete>,
    /// 0.20.4's files have been taken over (or there were none).
    pub taken_over: bool,
}

impl State {
    fn read(text: &str) -> State {
        let Some(o) = json::object(text) else {
            return State::default();
        };
        let map = |k: &str| -> BTreeMap<String, String> {
            json::obj(&o, k)
                .map(|m| {
                    m.iter()
                        .filter_map(|(k, v)| Some((k.clone(), v.as_str()?.to_string())))
                        .collect()
                })
                .unwrap_or_default()
        };
        State {
            settings: json::obj(&o, "settings")
                .map(|m| m.iter().map(|(k, v)| (k.clone(), v.clone())).collect())
                .unwrap_or_default(),
            home: json::text(&o, "home"),
            server_hashes: map("serverHashes"),
            device_hashes: map("deviceHashes"),
            deletes: plants::sync::read_deletes(&json::text(&o, "deletes")),
            taken_over: json::boolean(&o, "takenOver"),
        }
    }

    fn write(&self) -> String {
        json!({
            "settings": self.settings,
            "home": self.home,
            "serverHashes": self.server_hashes,
            "deviceHashes": self.device_hashes,
            "deletes": plants::sync::write_deletes(&self.deletes),
            "takenOver": self.taken_over,
        })
        .to_string()
    }
}

/// Everything kept, open.
pub struct Kept {
    /// The store.
    pub store: Store,
    dir: PathBuf,
    /// Homes.
    pub homes: Vec<Home>,
    /// Plants.
    pub plants: Vec<Plant>,
    /// Supplies.
    pub supplies: Vec<Supply>,
    /// Recent scans, newest first.
    pub scans: Vec<Scan>,
    /// This phone's own state.
    pub state: State,
}

fn obj_of(v: &Value) -> Obj {
    v.as_object().cloned().unwrap_or_default()
}

impl Kept {
    /// Opens (or makes) what's kept in `dir`.
    pub fn open_in(dir: &Path, now: i64, ids: &Ids) -> Result<Kept, Problem> {
        fs::create_dir_all(dir)?;
        let store = Store::open(dir)?;
        let mut new_id = ids.maker();
        let homes = store
            .list(coll::HOME)?
            .iter()
            .map(|s| Home::from_json(&obj_of(&s.data), now, &mut new_id))
            .collect();
        let plants = store
            .list(coll::PLANT)?
            .iter()
            .map(|s| Plant::from_json(&obj_of(&s.data), now, &mut new_id))
            .collect();
        let supplies = store
            .list(coll::SUPPLY)?
            .iter()
            .map(|s| Supply::from_json(&obj_of(&s.data), &mut new_id))
            .collect();
        let mut scans: Vec<Scan> = store
            .list(coll::SCAN)?
            .iter()
            .map(|s| Scan::from_json(&obj_of(&s.data), &mut new_id))
            .collect();
        scans.sort_by_key(|s| std::cmp::Reverse(s.at));
        let state = fs::read_to_string(dir.join(STATE_FILE))
            .map(|t| State::read(&t))
            .unwrap_or_default();
        Ok(Kept {
            store,
            dir: dir.to_path_buf(),
            homes,
            plants,
            supplies,
            scans,
            state,
        })
    }

    /// Opens what's kept on the phone.
    pub fn open(phone: &dyn Phone) -> Result<Kept, Problem> {
        let dir = phone
            .data_dir()
            .ok_or_else(|| Problem("The app's folder couldn't be found.".into()))?;
        Kept::open_in(&dir, phone.now(), &Ids::new(phone))
    }

    /// Writes the state file (atomically: a new file, then renamed over the old).
    pub fn save_state(&self) -> Result<(), Problem> {
        let tmp = self.dir.join(format!("{STATE_FILE}.tmp"));
        fs::write(&tmp, self.state.write())?;
        fs::rename(&tmp, self.dir.join(STATE_FILE))?;
        Ok(())
    }

    /// Saves a plant (added or changed).
    pub fn save_plant(&mut self, p: Plant, now: i64) -> Result<(), Problem> {
        self.store
            .put(coll::PLANT, &p.id, Value::Object(p.to_json()), now)?;
        match self.plants.iter_mut().find(|x| x.id == p.id) {
            Some(x) => *x = p,
            None => self.plants.push(p),
        }
        Ok(())
    }

    /// Saves a home (added or changed).
    pub fn save_home(&mut self, h: Home, now: i64) -> Result<(), Problem> {
        self.store
            .put(coll::HOME, &h.id, Value::Object(h.to_json()), now)?;
        match self.homes.iter_mut().find(|x| x.id == h.id) {
            Some(x) => *x = h,
            None => self.homes.push(h),
        }
        Ok(())
    }

    /// Saves a supply.
    pub fn save_supply(&mut self, s: Supply, now: i64) -> Result<(), Problem> {
        self.store
            .put(coll::SUPPLY, &s.id, Value::Object(s.to_json()), now)?;
        match self.supplies.iter_mut().find(|x| x.id == s.id) {
            Some(x) => *x = s,
            None => self.supplies.push(s),
        }
        Ok(())
    }

    /// Adds a recent scan (the newest 40 kept).
    pub fn add_scan(&mut self, s: Scan, now: i64) -> Result<(), Problem> {
        self.store
            .put(coll::SCAN, &s.id, Value::Object(s.to_json()), now)?;
        plants::model::add_scan(&mut self.scans, s);
        let keep: Vec<&str> = self.scans.iter().map(|s| s.id.as_str()).collect();
        for old in self.store.list(coll::SCAN)? {
            if !keep.contains(&old.id.as_str()) {
                self.store.forget(coll::SCAN, &old.id)?;
            }
        }
        Ok(())
    }

    /// Deletes a plant: to the bin (30 days). If it was on Plenty Connect, the server delete waits to be sent.
    pub fn delete_plant(&mut self, id: &str, now: i64) -> Result<(), Problem> {
        let Some(i) = self.plants.iter().position(|p| p.id == id) else {
            return Ok(());
        };
        let p = self.plants.remove(i);
        self.store
            .put(coll::PLANT, &p.id, Value::Object(p.to_json()), now)?;
        self.store.delete(coll::PLANT, &p.id, now)?;
        self.server_delete(plants::sync::PLANTS, &p.remote.remote);
        self.save_state()
    }

    /// Deletes a home: to the bin with which plants were in it (they stay, with no home).
    pub fn delete_home(&mut self, id: &str, now: i64) -> Result<(), Problem> {
        let Some(i) = self.homes.iter().position(|h| h.id == id) else {
            return Ok(());
        };
        let h = self.homes.remove(i);
        let inside_ids: Vec<String> = self
            .plants
            .iter()
            .filter(|p| p.home_id == h.id)
            .map(|p| p.id.clone())
            .collect();
        let binned = bin::home(&h, &mut self.plants, now);
        let inside = json::object(&binned.data)
            .and_then(|o| o.get("plants").cloned())
            .unwrap_or(Value::Array(Vec::new()));
        let mut data = h.to_json();
        data.insert(INSIDE.into(), inside);
        self.store
            .put(coll::HOME, &h.id, Value::Object(data), now)?;
        self.store.delete(coll::HOME, &h.id, now)?;
        let moved: Vec<Plant> = self
            .plants
            .iter()
            .filter(|p| inside_ids.contains(&p.id))
            .cloned()
            .collect();
        for p in moved {
            self.store
                .put(coll::PLANT, &p.id, Value::Object(p.to_json()), now)?;
        }
        self.server_delete(plants::sync::HOMES, &h.remote.remote);
        self.save_state()
    }

    /// Deletes a progress update: off its plant, to the bin.
    pub fn delete_progress(&mut self, plant: &str, update: &str, now: i64) -> Result<(), Problem> {
        let Some(p) = self.plants.iter_mut().find(|p| p.id == plant) else {
            return Ok(());
        };
        let Some(u) = plants::progress::remove(p, update, now) else {
            return Ok(());
        };
        let binned = bin::progress(p, &u);
        let p = p.clone();
        self.store.put(
            coll::PROGRESS,
            &u.id,
            serde_json::from_str(&binned.data).unwrap_or(Value::Null),
            now,
        )?;
        self.store.delete(coll::PROGRESS, &u.id, now)?;
        self.save_plant(p, now)
    }

    fn server_delete(&mut self, collection: &str, remote: &str) {
        if !remote.is_empty() {
            let d = Delete {
                collection: collection.into(),
                id: remote.into(),
            };
            if !self.state.deletes.contains(&d) {
                self.state.deletes.push(d);
            }
        }
    }

    /// Puts something back from the bin (as this phone's own).
    pub fn put_back(&mut self, collection: &str, id: &str, now: i64) -> Result<bool, Problem> {
        let Some(s) = self.store.bin(collection)?.into_iter().find(|s| s.id == id) else {
            return Ok(false);
        };
        let text = s.data.to_string();
        match collection {
            coll::PLANT => {
                let Some(p) = bin::restore_plant(&text, now) else {
                    return Ok(false);
                };
                self.store.put_back(coll::PLANT, id)?;
                self.save_plant(p, now)?;
            }
            coll::HOME => {
                let mut o = obj_of(&s.data);
                let inside = o.remove(INSIDE).unwrap_or(Value::Array(Vec::new()));
                let data = json!({"home": Value::Object(o), "plants": inside}).to_string();
                let before: Vec<String> = self.plants.iter().map(|p| p.home_id.clone()).collect();
                let Some(h) = bin::restore_home(&data, &mut self.plants, now) else {
                    return Ok(false);
                };
                self.store.put_back(coll::HOME, id)?;
                self.save_home(h, now)?;
                let changed: Vec<Plant> = self
                    .plants
                    .iter()
                    .zip(before)
                    .filter(|(p, b)| p.home_id != *b)
                    .map(|(p, _)| p.clone())
                    .collect();
                for p in changed {
                    self.save_plant(p, now)?;
                }
            }
            coll::PROGRESS => {
                let mut plants = std::mem::take(&mut self.plants);
                let back = bin::restore_progress(&text, &mut plants, now);
                self.plants = plants;
                if back.is_none() {
                    return Ok(false);
                }
                self.store.forget(coll::PROGRESS, id)?;
                let plant = json::object(&text)
                    .map(|o| json::text(&o, "plant"))
                    .unwrap_or_default();
                if let Some(p) = self.plants.iter().find(|p| p.id == plant).cloned() {
                    self.save_plant(p, now)?;
                }
            }
            _ => return Ok(false),
        }
        Ok(true)
    }

    /// A setting's value (its default when it was never set).
    pub fn setting(&self, key: &str) -> Option<Value> {
        self.state.settings.get(key).cloned().or_else(|| {
            let d = plants::settings::defaults();
            let s = plants::settings::source_defaults();
            d.get(key).or_else(|| s.get(key)).map(setting_value)
        })
    }

    /// The schedule's settings.
    pub fn care_settings(&self) -> plants::care::Settings {
        let b = |k: &str, d: bool| self.setting(k).and_then(|v| v.as_bool()).unwrap_or(d);
        let i = |k: &str, d: i32| {
            self.setting(k)
                .and_then(|v| v.as_i64())
                .map(|v| v as i32)
                .unwrap_or(d)
        };
        plants::care::Settings {
            seasons: b("seasons", true),
            weather: b("weather_care", true),
            rain_skip_mm: i("rain_skip_mm", 6),
            hot_day: i("hot_day", 33),
        }
    }
}

/// A Plenty Core setting as plain JSON.
pub fn setting_value(s: &plenty_backup::settings::Setting) -> Value {
    use plenty_backup::settings::Setting;
    match s {
        Setting::Bool(b) => json!(b),
        Setting::Int(i) => json!(i),
        Setting::Long(l) => json!(l),
        Setting::Float(f) => json!(f),
        Setting::Text(t) => json!(t),
        Setting::Texts(t) => json!(t),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fake::Fake;
    use plants::model::Spot;

    fn open(dir: &Path) -> (Fake, Kept) {
        let f = Fake::new(dir.to_path_buf());
        let k = Kept::open(&f).unwrap();
        (f, k)
    }

    #[test]
    fn kept_across_opens() {
        let t = tempfile::tempdir().unwrap();
        let (f, mut k) = open(t.path());
        let now = f.now();
        let mut h = Home::new("h", "Home", now);
        h.spots.push(Spot::new("s", "Lounge"));
        k.save_home(h, now).unwrap();
        let mut p = Plant::new("p", "Monstera", now);
        p.home_id = "h".into();
        k.save_plant(p, now).unwrap();
        k.state.home = "h".into();
        k.save_state().unwrap();
        let (_, again) = open(t.path());
        assert_eq!(again.homes[0].spots[0].name, "Lounge");
        assert_eq!(again.plants[0].home_id, "h");
        assert_eq!(again.state.home, "h");
        assert_eq!(again.care_settings(), plants::care::Settings::default());
    }

    #[test]
    fn deleting_goes_to_the_bin_and_comes_back() {
        let t = tempfile::tempdir().unwrap();
        let (f, mut k) = open(t.path());
        let now = f.now();
        let mut h = Home::new("h", "Home", now);
        h.remote.remote = "dev.h".into();
        h.spots.push(Spot::new("s", "Lounge"));
        k.save_home(h, now).unwrap();
        let mut p = Plant::new("p", "Monstera", now - 5);
        p.home_id = "h".into();
        p.spot_id = "s".into();
        k.save_plant(p, now).unwrap();
        k.delete_home("h", now + 1).unwrap();
        assert!(k.homes.is_empty());
        assert_eq!(k.plants[0].home_id, "");
        assert_eq!(k.state.deletes.len(), 1);
        assert_eq!(k.store.bin(coll::HOME).unwrap().len(), 1);
        // reopened, the plant is still without a home
        let (_, mut k) = open(t.path());
        assert_eq!(k.plants[0].home_id, "");
        assert!(k.put_back(coll::HOME, "h", now + 2).unwrap());
        assert_eq!(k.homes[0].remote.remote, "");
        assert_eq!(
            (k.plants[0].home_id.as_str(), k.plants[0].spot_id.as_str()),
            ("h", "s")
        );
        // a plant
        k.delete_plant("p", now + 3).unwrap();
        assert!(k.plants.is_empty());
        assert!(k.put_back(coll::PLANT, "p", now + 4).unwrap());
        assert_eq!(k.plants[0].name, "Monstera");
        assert!(!k.put_back(coll::PLANT, "nothing", now).unwrap());
    }

    #[test]
    fn a_progress_update_goes_to_the_bin_and_back() {
        let t = tempfile::tempdir().unwrap();
        let (f, mut k) = open(t.path());
        let now = f.now();
        let mut p = Plant::new("p", "Monstera", now);
        let u = plants::model::Progress::from_json(
            &json::object(r#"{"id":"u","at":5,"height":40}"#).unwrap(),
            &mut || "x".into(),
        );
        plants::progress::save(&mut p, u, now);
        k.save_plant(p, now).unwrap();
        k.delete_progress("p", "u", now + 1).unwrap();
        assert!(k.plants[0].progress.is_empty());
        let (_, mut k) = open(t.path());
        assert!(k.plants[0].progress.is_empty());
        assert!(k.put_back(coll::PROGRESS, "u", now + 2).unwrap());
        assert_eq!(k.plants[0].progress[0].height, Some(40.0));
        let (_, k) = open(t.path());
        assert_eq!(k.plants[0].progress.len(), 1);
    }

    #[test]
    fn recent_scans_keep_forty() {
        let t = tempfile::tempdir().unwrap();
        let (f, mut k) = open(t.path());
        for i in 0..42 {
            let s = Scan::from_json(
                &json::object(&format!(r#"{{"id":"s{i}","kind":"identify","at":{i}}}"#)).unwrap(),
                &mut || "x".into(),
            );
            k.add_scan(s, f.now()).unwrap();
        }
        let (_, k) = open(t.path());
        assert_eq!(k.scans.len(), 40);
        assert_eq!(k.scans[0].id, "s41");
    }
}
