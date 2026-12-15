//! The takeover of 0.20.4 (handover §9.1), once, the first time the Rust app opens: its `plants.json` into Plenty
//! Core's store (every field kept), its photos left where they are, both photo-hash files and the waiting server
//! deletes into the state file, its settings (Plants' two travelling files) into the state file, its keys and the
//! sources people added sealed on this phone, and the shared bin's `plant` and `plant_home` entries into the store's
//! bin with the day they were really deleted. The old files are only read, never changed. Nothing personal is logged:
//! counts only.

use std::fs;

use plants::takeover as old;
use plenty_store::takeover::{read_left, MAIN_PREFS};
use plenty_store::TakenIn;
use serde_json::{json, Value};

use crate::keep::{coll, Kept, Problem};
use crate::phone::{Ids, Phone};

/// What the takeover brought across, in counts.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Report {
    /// Homes.
    pub homes: usize,
    /// Plants.
    pub plants: usize,
    /// Supplies.
    pub supplies: usize,
    /// Recent scans.
    pub scans: usize,
    /// Photos named by the data that are on the phone.
    pub photos: usize,
    /// Photos named by the data that weren't there.
    pub photos_missing: usize,
    /// Things in the bin.
    pub binned: usize,
    /// Settings taken.
    pub settings: usize,
    /// Secrets sealed (keys, addresses, the sources people added).
    pub secrets: usize,
    /// Entries or files that couldn't be read (left where they were).
    pub skipped: usize,
}

/// The secrets' names (Plenty Core's `secret`), the same as 0.20.4's key names.
pub mod secret {
    /// The Pl@ntNet key.
    pub const PLANTNET_KEY: &str = "plantnet_key";
    /// The AI's address.
    pub const AI_URL: &str = "ai_url";
    /// The AI's key.
    pub const AI_KEY: &str = "ai_key";
    /// The sources people added (their JSON list, as 0.20.4 kept it).
    pub const ADDED: &str = "custom";
}

/// Takes over 0.20.4's files, once (again does nothing). Returns what came across.
pub fn run(phone: &dyn Phone, kept: &mut Kept) -> Result<Report, Problem> {
    let mut r = Report::default();
    if kept.state.taken_over {
        return Ok(r);
    }
    let Some(app) = phone.app_dir() else {
        return Ok(r);
    };
    let now = phone.now();
    let ids = Ids::new(phone);
    let files = app.join("files");

    let taken = match fs::read_to_string(files.join(old::paths::PLANTS)) {
        Ok(text) => match old::read_plants(&text, now, &mut ids.maker()) {
            Some(t) => Some(t),
            None => {
                r.skipped += 1;
                None
            }
        },
        Err(_) => None,
    };
    let had_data = taken.as_ref().is_some_and(old::Taken::had_data);
    if let Some(t) = taken {
        r.skipped += t.skipped;
        let photos = phone.photos_dir();
        for n in t.photos() {
            let here = photos
                .as_ref()
                .is_some_and(|d| plants::sync::safe_photo_name(&n) && d.join(&n).is_file());
            if here {
                r.photos += 1;
            } else {
                r.photos_missing += 1;
            }
        }
        let put = |c: &str, id: &str, data: Value| {
            kept.store.take_in(&TakenIn {
                collection: c.into(),
                id: id.into(),
                rev: 0,
                deleted: false,
                deleted_at: None,
                waiting: false,
                data,
            })
        };
        for h in &t.homes {
            put(coll::HOME, &h.id, Value::Object(h.to_json()))?;
        }
        for p in &t.plants {
            put(coll::PLANT, &p.id, Value::Object(p.to_json()))?;
        }
        for s in &t.supplies {
            put(coll::SUPPLY, &s.id, Value::Object(s.to_json()))?;
        }
        for s in &t.scans {
            put(coll::SCAN, &s.id, Value::Object(s.to_json()))?;
        }
        r.homes = t.homes.len();
        r.plants = t.plants.len();
        r.supplies = t.supplies.len();
        r.scans = t.scans.len();
        kept.homes = t.homes;
        kept.plants = t.plants;
        kept.supplies = t.supplies;
        kept.scans = t.scans;
    }

    // the sync bookkeeping
    if let Ok(text) = fs::read_to_string(files.join(old::paths::SERVER_HASHES)) {
        kept.state.server_hashes = old::read_hashes(&text);
    }
    if let Ok(text) = fs::read_to_string(files.join(old::paths::DEVICE_HASHES)) {
        kept.state.device_hashes = old::read_hashes(&text);
    }
    if let Ok(text) = fs::read_to_string(files.join(old::paths::DELETES)) {
        kept.state.deletes = plants::sync::read_deletes(&text);
    }

    // settings and keys
    let left = read_left(
        &app,
        &[
            MAIN_PREFS,
            plants::settings::PREFS,
            plants::settings::SOURCES,
            plants::settings::KEYS,
            plants::settings::SENSORS,
            plants::settings::WEATHER,
        ],
    );
    r.skipped += left.unreadable.len();
    let empty = Default::default();
    let prefs = left.prefs.get(plants::settings::PREFS).unwrap_or(&empty);
    let sources = left.prefs.get(plants::settings::SOURCES).unwrap_or(&empty);
    let keys_file = left.prefs.get(plants::settings::KEYS).unwrap_or(&empty);
    let keys = old::keys(keys_file, sources);
    let (settings, home) = old::settings(prefs, sources, &keys, had_data);
    for (k, v) in settings {
        kept.state.settings.insert(k, v.plain());
        r.settings += 1;
    }
    kept.state.home = home;
    // the shared settings (look, region, screenshots, the bin) and App lock, as Plenty Core reads them for every app
    if let Some(main) = left.prefs.get(MAIN_PREFS).filter(|m| !m.is_empty()) {
        let plain: serde_json::Map<String, Value> =
            main.iter().map(|(k, v)| (k.clone(), v.plain())).collect();
        kept.state.shared = plenty_ui::shared::Shared::from_prefs(&plain);
        kept.state.lock = plenty_ui::lock::Lock::from_prefs(&plain);
    }
    // the weather and sensor caches (both can be fetched again)
    if let Some(wx) = left.prefs.get(plants::settings::WEATHER) {
        for (home, v) in wx {
            if let Some(text) = v
                .plain()
                .as_str()
                .filter(|t| plants::weather::parse(t).is_some())
            {
                kept.state.weather.insert(home.clone(), text.to_string());
            }
        }
    }
    if let Some(sensors) = left.prefs.get(plants::settings::SENSORS) {
        if let Some(last) = sensors
            .get("last")
            .and_then(|v| v.plain().as_str().map(str::to_string))
        {
            let at = sensors
                .get("at")
                .and_then(|v| v.plain().as_i64())
                .unwrap_or(0);
            if let Some(mut o) = plants::json::object(&last) {
                o.insert("_at".into(), Value::from(at));
                kept.state.sensors = Value::Object(o).to_string();
            }
        }
    }
    kept.state.welcomed = had_data;
    let mut seal = |name: &str, value: &str| {
        if !value.is_empty() {
            phone.keep_secret(name, value);
            r.secrets += 1;
        }
    };
    seal(secret::PLANTNET_KEY, &keys.plantnet_key);
    seal(secret::AI_URL, &keys.ai_url);
    seal(secret::AI_KEY, &keys.ai_key);
    if !keys.added.is_empty() {
        let list: Vec<Value> = keys
            .added
            .iter()
            .map(|s| json!({"id": s.id, "area": s.area, "name": s.name, "about": s.about, "kind": s.kind, "url": s.url, "key": s.key}))
            .collect();
        seal(secret::ADDED, &Value::Array(list).to_string());
    }

    // the bin: 0.20.4's plants and homes, with the day they went in
    match left.bin {
        Some(Ok(entries)) => {
            for e in entries {
                let (collection, data) = match e.kind.as_str() {
                    plants::bin::PLANT => (
                        coll::PLANT,
                        plants::json::object(&e.data).map(Value::Object),
                    ),
                    plants::bin::HOME => (
                        coll::HOME,
                        plants::json::object(&e.data).and_then(|o| {
                            let mut home = plants::json::obj(&o, "home")?.clone();
                            home.insert(
                                "_inside".into(),
                                o.get("plants").cloned().unwrap_or(json!([])),
                            );
                            Some(Value::Object(home))
                        }),
                    ),
                    _ => continue,
                };
                let Some(data) = data else {
                    r.skipped += 1;
                    continue;
                };
                let id = data
                    .get("id")
                    .and_then(Value::as_str)
                    .filter(|s| !s.is_empty())
                    .map(String::from)
                    .unwrap_or_else(|| e.id.clone());
                // something with the same id that's here and alive stays as it is
                if kept.store.get(collection, &id)?.is_some() {
                    continue;
                }
                kept.store.take_in(&TakenIn {
                    collection: collection.into(),
                    id,
                    rev: 0,
                    deleted: true,
                    deleted_at: Some(e.at),
                    waiting: false,
                    data,
                })?;
                r.binned += 1;
            }
        }
        Some(Err(_)) => r.skipped += 1,
        None => {}
    }

    kept.state.taken_over = true;
    kept.save_state()?;
    phone.log(&format!(
        "takeover: {} homes, {} plants, {} supplies, {} scans, {} photos ({} missing), {} binned, {} settings, {} secrets, {} skipped",
        r.homes, r.plants, r.supplies, r.scans, r.photos, r.photos_missing, r.binned, r.settings, r.secrets, r.skipped
    ));
    Ok(r)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fake::Fake;
    use std::path::Path;

    const PLANTS: &str = r#"{"app":"Plenty Plants","version":1,"homes":[{"id":"h1","name":"Home","lat":-19.3,"lon":146.7,"climate":"tropical","spots":[{"id":"s1","name":"Lounge","light":"medium","outdoors":false,"lux":0,"luxAt":0}],"created":1,"changed":1,"remote":"","rev":0,"dirty":false,"owner":"","share":""}],"plants":[{"id":"p1","name":"Monstera","homeId":"h1","spotId":"s1","status":"growing","careKey":"monstera","every":{"water":7},"last":{"water":5},"snoozed":{},"photos":["a1.jpg","gone.jpg"],"log":[{"id":"l1","kind":"water","at":5,"by":"","text":"","photo":""}],"created":1,"changed":5},{"id":"p2","name":"Cutting","parentId":"p1","status":"propagating"}],"supplies":[{"id":"u1","name":"Neem oil","low":true}],"scans":[]}"#;

    fn old_install(dir: &Path) {
        let files = dir.join("files");
        fs::create_dir_all(files.join("photos")).unwrap();
        fs::write(files.join("plants.json"), PLANTS).unwrap();
        fs::write(files.join("photos").join("a1.jpg"), b"jpeg").unwrap();
        let a = "A".repeat(43);
        fs::write(
            files.join("plants_photo_hashes.json"),
            format!(r#"{{"a1.jpg":"{a}"}}"#),
        )
        .unwrap();
        fs::write(files.join("plants_remote_deletes.txt"), "plants abc.9\n").unwrap();
        let home = r#"{"id":"h9","name":"Old flat","spots":[]}"#;
        let bin = serde_json::json!([
            {"id": "b1", "kind": "plant", "title": "Fern", "detail": "growing", "at": 1_797_000_000_000i64, "data": r#"{"id":"p9","name":"Fern"}"#},
            {"id": "b2", "kind": "plant_home", "title": "Old flat", "detail": "", "at": 1_797_100_000_000i64, "data": format!(r#"{{"home":{home},"plants":[{{"id":"p2","spot":""}}]}}"#)},
            {"id": "b3", "kind": "note", "title": "Not ours", "detail": "", "at": 1, "data": "{}"}
        ]);
        fs::write(files.join("plenty_recycle_bin.json"), bin.to_string()).unwrap();
        let prefs = dir.join("shared_prefs");
        fs::create_dir_all(&prefs).unwrap();
        fs::write(prefs.join("plenty_plants.xml"), r#"<?xml version='1.0' encoding='utf-8' standalone='yes' ?>
<map><boolean name="seasons" value="false" /><string name="home">h1</string><int name="hot_day" value="35" /></map>"#).unwrap();
        fs::write(
            prefs.join("plenty_plants_sources.xml"),
            r#"<map><boolean name="on_weather-openmeteo" value="true" /></map>"#,
        )
        .unwrap();
        fs::write(
            prefs.join("plenty_plants_sensors.xml"),
            r#"<map><string name="last">{&quot;sensors&quot;:[{&quot;entity&quot;:&quot;sensor.fern&quot;,&quot;name&quot;:&quot;Fern&quot;,&quot;value&quot;:31}]}</string><long name="at" value="5" /></map>"#,
        )
        .unwrap();
        fs::write(prefs.join("plenty_plants_keys.xml"), r#"<map><boolean name="moved" value="true" /><boolean name="set_020" value="true" /><string name="plantnet_key">2b10secret</string></map>"#).unwrap();
    }

    #[test]
    fn everything_comes_across_once() {
        let t = tempfile::tempdir().unwrap();
        old_install(t.path());
        let f = Fake::new(t.path().to_path_buf());
        let mut k = Kept::open(&f).unwrap();
        let r = run(&f, &mut k).unwrap();
        assert_eq!(
            (r.homes, r.plants, r.supplies, r.photos, r.photos_missing),
            (1, 2, 1, 1, 1)
        );
        assert_eq!(r.binned, 2);
        assert_eq!(r.secrets, 1);
        assert_eq!(
            f.secret(secret::PLANTNET_KEY).as_deref(),
            Some("2b10secret")
        );
        assert_eq!(k.state.home, "h1");
        assert_eq!(k.state.deletes.len(), 1);
        assert_eq!(k.state.server_hashes.len(), 1);
        assert!(!k.care_settings().seasons);
        assert_eq!(k.care_settings().hot_day, 35);
        assert_eq!(k.setting("on_weather-openmeteo"), Some(json!(true)));
        assert!(k.state.welcomed);
        assert_eq!(crate::outside::sensors(&k)[0].value, 31);
        // nothing personal in the log
        let log = f.logged.borrow().join(" ");
        assert!(!log.contains("Monstera") && !log.contains("2b10"));
        // the old files are untouched
        assert_eq!(
            fs::read_to_string(t.path().join("files/plants.json")).unwrap(),
            PLANTS
        );
        // reopened: all there, and the takeover doesn't run again
        let mut k = Kept::open(&f).unwrap();
        assert_eq!(k.plants.len(), 2);
        assert_eq!(
            k.plants
                .iter()
                .find(|p| p.id == "p1")
                .unwrap()
                .every(plants::model::Task::Water),
            7
        );
        assert_eq!(run(&f, &mut k).unwrap(), Report::default());
        // the bin: the plant and the home come back as 0.20.4 put them in
        assert_eq!(
            k.store.bin(coll::PLANT).unwrap()[0].deleted_at,
            Some(1_797_000_000_000)
        );
        assert!(k.put_back(coll::HOME, "h9", f.now()).unwrap());
        assert!(k.homes.iter().any(|h| h.name == "Old flat"));
    }

    #[test]
    fn a_new_install_has_nothing_to_take() {
        let t = tempfile::tempdir().unwrap();
        let f = Fake::new(t.path().to_path_buf());
        let mut k = Kept::open(&f).unwrap();
        let r = run(&f, &mut k).unwrap();
        assert_eq!(r, Report::default());
        assert!(k.state.taken_over);
        assert_eq!(k.setting("on_weather-openmeteo"), Some(json!(false)));
    }

    #[test]
    fn a_broken_file_is_left_alone() {
        let t = tempfile::tempdir().unwrap();
        fs::create_dir_all(t.path().join("files")).unwrap();
        fs::write(t.path().join("files/plants.json"), "{broken").unwrap();
        let f = Fake::new(t.path().to_path_buf());
        let mut k = Kept::open(&f).unwrap();
        let r = run(&f, &mut k).unwrap();
        assert_eq!(r.skipped, 1);
        assert!(k.plants.is_empty());
        assert_eq!(
            fs::read_to_string(t.path().join("files/plants.json")).unwrap(),
            "{broken"
        );
    }
}
