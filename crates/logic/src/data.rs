//! Your data, Backups and the settings file (handover §7.4, §9.4): Plants' own zip both ways
//! (`plenty-plants-YYYY-MM-DD-HHmm.zip`, `plants.json` and `photos/`; bringing one in only adds what isn't here, "That
//! isn't a Plenty Plants file", "Added 3 plants and 1 home"), Plants and the care journal as CSV (export only),
//! Transfer between devices (the zip), Send to a phone nearby (`PLENTYPLANTS1:`), Backups (Plenty Core's schedule,
//! the zip), the settings file (Plants' two travelling files and the shared settings, with today's rules: online
//! sources, AI and Who sees only ever more private) and What's stored. Keys never go in any of them.

use std::collections::BTreeMap;
use std::io::Cursor;

use plants::export;
use plenty_backup::schedule::{self, Every};
use plenty_backup::settings::{self as rules_of, Setting, Value as SValue};
use serde_json::{json, Map, Value};

use crate::keep::{Kept, Problem};
use crate::phone::{tz, Ids, Phone};
use crate::views;

/// A copy on Plenty Connect holds at most 8 MB.
pub const CONNECT_MAX: usize = 8 * 1024 * 1024;

fn as_setting(v: &Value) -> Option<Setting> {
    Some(match v {
        Value::Bool(b) => Setting::Bool(*b),
        Value::Number(n) if n.is_i64() => {
            let i = n.as_i64()?;
            i32::try_from(i).map_or(Setting::Long(i), Setting::Int)
        }
        Value::Number(n) => Setting::Float(n.as_f64()? as f32),
        Value::String(s) => Setting::Text(s.clone()),
        Value::Array(a) => Setting::Texts(
            a.iter()
                .filter_map(|x| x.as_str().map(str::to_string))
                .collect(),
        ),
        _ => return None,
    })
}

fn current(k: &Kept) -> BTreeMap<String, Setting> {
    k.state
        .settings
        .iter()
        .filter_map(|(key, v)| Some((key.clone(), as_setting(v)?)))
        .collect()
}

/// The settings file's JSON: the shared settings and Plants' own (never keys or this phone's own).
pub fn settings_json(k: &Kept) -> Value {
    let rules = plants::settings::rules();
    let mut all = rules.defaults.clone();
    all.extend(current(k));
    let stays = |key: &str| {
        rules.phone_only.iter().any(|p| p == key)
            || plants::settings::KEYS_NEVER_TRAVEL.contains(&key)
    };
    let mut o = Map::new();
    o.insert("plenty_settings".into(), json!(1));
    o.insert("app".into(), json!(crate::APP_ID));
    o.insert("Prefs".into(), Value::Object(k.state.shared.to_prefs()));
    o.insert(
        plants::settings::PREFS.into(),
        Value::Object(rules_of::file_json(&all, &stays)),
    );
    Value::Object(o)
}

/// Takes a settings file (or Plenty Connect's copy) by the rules. How many settings changed.
pub fn take_settings(k: &mut Kept, v: &Value) -> usize {
    let Some(o) = v.as_object() else { return 0 };
    let mut n = 0;
    if let Some(p) = o.get("Prefs").and_then(Value::as_object) {
        for (key, val) in p {
            if key == "plenty_secure_screen" || key == "plenty_screenshots_asked" {
                continue;
            }
            let value = match val {
                Value::Bool(b) => plenty_ui::settings::Value::Bool(*b),
                Value::Number(x) => plenty_ui::settings::Value::Int(x.as_i64().unwrap_or(0)),
                Value::String(s) => plenty_ui::settings::Value::Text(s.clone()),
                _ => continue,
            };
            if k.state.shared.set(key, &value) {
                n += 1;
            }
        }
    }
    if let Some(m) = o.get(plants::settings::PREFS).and_then(Value::as_object) {
        let incoming: Vec<(String, SValue)> = m
            .iter()
            .filter_map(|(key, v)| Some((key.clone(), rules_of::typed_value(v)?)))
            .collect();
        let taken = rules_of::accept(&current(k), &incoming, &plants::settings::rules());
        for (key, s) in taken {
            k.state.settings.insert(key, crate::keep::setting_value(&s));
            n += 1;
        }
    }
    let _ = k.save_state();
    n
}

/// Everything as Plants' own zip: (name, bytes).
pub fn export_zip(k: &mut Kept, phone: &dyn Phone) -> Result<(String, Vec<u8>), String> {
    let own_homes: Vec<_> = k
        .homes
        .iter()
        .filter(|h| h.remote.is_mine())
        .cloned()
        .collect();
    let own_plants: Vec<_> = k
        .plants
        .iter()
        .filter(|p| p.remote.is_mine())
        .cloned()
        .collect();
    let json = export::plants_json(&own_homes, &own_plants, &k.supplies);
    let photos = export::photos_of(&own_plants);
    let kept = &*k;
    let out = export::write_zip(Cursor::new(Vec::new()), &json, true, &photos, &mut |n| {
        kept.photo_bytes(n)
    })
    .map_err(|e| e.words().to_string())?;
    Ok((export::file_name(phone.now(), &tz(phone)), out.into_inner()))
}

/// Brings in Plants' zip (0.20.4's or this app's): only what isn't here is added. The words to say.
pub fn bring_in(k: &mut Kept, phone: &dyn Phone, bytes: &[u8]) -> Result<String, String> {
    if bytes.len() as u64 > export::MAX_FILE {
        return Err("That file is too big.".into());
    }
    let opened = export::open_zip(Cursor::new(bytes)).map_err(|e| e.words().to_string())?;
    let ids = Ids::new(phone);
    let mut renamed: BTreeMap<String, String> = BTreeMap::new();
    for (old, b) in &opened.photos {
        if let Ok(n) = k.save_raw_photo(b, &ids) {
            renamed.insert(old.clone(), n);
        }
    }
    let homes: Vec<String> = k.homes.iter().map(|h| h.id.clone()).collect();
    let plants: Vec<String> = k.plants.iter().map(|p| p.id.clone()).collect();
    let supplies: Vec<String> = k.supplies.iter().map(|s| s.id.clone()).collect();
    let now = phone.now();
    let added = export::import(
        &opened.json,
        &|id| homes.iter().any(|x| x == id),
        &|id| plants.iter().any(|x| x == id),
        &|id| supplies.iter().any(|x| x == id),
        &|old| renamed.get(old).cloned(),
        now,
        &mut ids.maker(),
    );
    for h in &added.homes {
        k.save_home(h.clone(), now).map_err(|p| p.0)?;
    }
    for p in &added.plants {
        k.save_plant(p.clone(), now).map_err(|p| p.0)?;
    }
    for s in &added.supplies {
        k.save_supply(s.clone(), now).map_err(|p| p.0)?;
    }
    let _ = k.save_state();
    crate::act::changed(phone);
    Ok(added.words())
}

impl Kept {
    /// Keeps a photo's bytes as they are (from a zip), under a new name.
    pub fn save_raw_photo(&mut self, bytes: &[u8], ids: &Ids) -> Result<String, Problem> {
        if bytes.len() as u64 > plants::sync::MAX_PHOTO_BYTES {
            return Err(Problem("That photo is too big (over 30 MB).".into()));
        }
        let h = plants::sync::hash_of(bytes);
        if let Some(n) = self.photo_named(&h) {
            return Ok(n);
        }
        let name = format!("{}.jpg", ids.next());
        let dir = self.photos_dir();
        std::fs::create_dir_all(&dir)?;
        std::fs::write(dir.join(&name), bytes)?;
        self.state.device_hashes.insert(name.clone(), h);
        Ok(name)
    }
}

/// Plants as CSV: (name, bytes).
pub fn plants_csv(k: &Kept, phone: &dyn Phone) -> (String, Vec<u8>) {
    let u = views::units(k, phone);
    let text = export::plants_csv(
        &k.plants,
        &k.homes,
        &|ms| views::date_words(&u, ms, phone),
        &tz(phone),
    );
    ("plenty-plants.csv".into(), text.into_bytes())
}

/// The care journal as CSV: (name, bytes).
pub fn journal_csv(k: &Kept, phone: &dyn Phone, me: &str) -> (String, Vec<u8>) {
    let u = views::units(k, phone);
    let text = export::journal_csv(
        &k.plants,
        &|ms| views::date_words(&u, ms, phone),
        &tz(phone),
        me,
    );
    ("plenty-plants-care-journal.csv".into(), text.into_bytes())
}

/// Send to a phone nearby: the plants (with as many photos as fit in 30 MB) as `PLENTYPLANTS1:` words, and
/// whether every photo fitted.
pub fn send_once(k: &Kept, plants: &[plants::model::Plant]) -> Result<(String, bool), String> {
    let home = plants.first().and_then(|p| k.home(&p.home_id));
    let (json, photos, all) = export::send_once(plants, home, &|n| {
        k.photo_path(n)
            .and_then(|p| std::fs::metadata(p).ok())
            .map(|m| m.len())
    });
    let out = export::write_zip(Cursor::new(Vec::new()), &json, false, &photos, &mut |n| {
        k.photo_bytes(n)
    })
    .map_err(|e| e.words().to_string())?;
    Ok((export::send_text(&out.into_inner()), all))
}

/// Words that came from a phone nearby (or a label of `PLENTYPLANTS1:`): brought in.
pub fn received(k: &mut Kept, phone: &dyn Phone, text: &str) -> Result<String, String> {
    let zip = export::read_send(text).ok_or("That isn't a Plenty Plants file")?;
    bring_in(k, phone, &zip)
}

/// How often backups are made.
pub fn every(k: &Kept) -> Every {
    Every::from_name(&k.state.own.backup_every)
}

/// How many backups stay.
pub fn keep(k: &Kept) -> usize {
    schedule::default_keep(every(k), k.state.own.backup_keep)
}

/// Whether a backup is due.
pub fn due(k: &Kept, joined: bool, now_ms: i64) -> bool {
    let o = &k.state.own;
    let somewhere = o.backup_folder.is_some() || (joined && o.backup_to_connect);
    somewhere && schedule::due(every(k), o.backup_last, now_ms)
}

/// A backup made (or not): noted.
pub fn noted(k: &mut Kept, made: &Result<(), String>, now_ms: i64) {
    match made {
        Ok(()) => {
            k.state.own.backup_last = now_ms;
            k.state.own.backup_problem = None;
        }
        Err(e) => k.state.own.backup_problem = Some(e.clone()),
    }
    let _ = k.save_state();
}

/// A picked folder's name for the screen.
pub fn folder_name(tree: &str) -> String {
    let id = tree.rsplit('/').next().unwrap_or(tree);
    let id = id
        .replace("%3A", ":")
        .replace("%2F", "/")
        .replace("%20", " ");
    let name = id.rsplit(['/', ':']).find(|s| !s.is_empty()).unwrap_or("");
    if name.is_empty() || name == "primary" {
        "Phone storage".into()
    } else {
        name.to_string()
    }
}

/// Backups' page (Plenty Core's), with Plants' line about photos making backups big.
pub fn backups_page(
    k: &Kept,
    password: bool,
    joined: bool,
    now_ms: i64,
) -> plenty_ui::settings::Page {
    let o = &k.state.own;
    let mut p = plenty_ui::settings::backups(&plenty_ui::settings::Backups {
        folder: o.backup_folder.as_deref().map(folder_name),
        every: o.backup_every.clone(),
        password,
        joined,
        to_connect: o.backup_to_connect,
        last: o.backup_last,
        now: now_ms,
        problem: o.backup_problem.clone(),
        keep: keep(k),
    });
    if joined {
        p.sections.push(plenty_ui::settings::make::section(
            None,
            vec![plenty_ui::settings::make::note(
                "A copy on Plenty Connect holds up to 8 MB. Photos make most Plants backups bigger than that, so they stay in the folder.",
            )],
        ));
    }
    p
}

/// What's stored on this phone, in words.
pub fn whats_stored(k: &Kept) -> String {
    let photos = std::fs::read_dir(k.photos_dir())
        .map(|d| d.count())
        .unwrap_or(0);
    let binned = k.bin_rows().len();
    let n = |count: usize, one: &str, many: &str| {
        format!("{count} {}", if count == 1 { one } else { many })
    };
    format!(
        "{}, {}, {}, {}, {}, {} in the recycle bin.",
        n(k.homes.len(), "home", "homes"),
        n(k.plants.len(), "plant", "plants"),
        n(k.supplies.len(), "supply", "supplies"),
        n(k.scans.len(), "recent scan", "recent scans"),
        n(photos, "photo", "photos"),
        binned
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::act;
    use crate::fake::Fake;
    use plants::library::Library;

    #[test]
    fn the_zip_both_ways_and_the_settings_rules() {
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
                home: h,
                ..Default::default()
            },
            "",
        )
        .unwrap();
        let (name, zip) = export_zip(&mut k, &f).unwrap();
        assert!(name.starts_with("plenty-plants-2026-12-15-"));
        // into a second phone
        let t2 = tempfile::tempdir().unwrap();
        let f2 = Fake::new(t2.path().to_path_buf());
        let mut k2 = Kept::open(&f2).unwrap();
        assert_eq!(
            bring_in(&mut k2, &f2, &zip).unwrap(),
            "Added 1 plant and 1 home"
        );
        assert_eq!(
            bring_in(&mut k2, &f2, &zip).unwrap(),
            "Added 0 plants and 0 homes"
        );
        assert_eq!(
            bring_in(&mut k2, &f2, b"PK nope").unwrap_err(),
            "That isn't a Plenty Plants file"
        );
        let (send, all) = send_once(&k, &k.plants.clone()).unwrap();
        assert!(send.starts_with("PLENTYPLANTS1:") && all);
        // a settings file: online sources only ever off
        k.set("on_weather-openmeteo", json!(false)).unwrap();
        let mut file = settings_json(&k);
        file["plenty_plants"]["on_weather-openmeteo"] = json!({"t": "b", "v": true});
        file["plenty_plants"]["hot_day"] = json!({"t": "i", "v": 35});
        take_settings(&mut k, &file);
        assert!(!k.flag("on_weather-openmeteo"));
        assert_eq!(k.care_settings().hot_day, 35);
        assert!(!settings_json(&k).to_string().contains("plantnet_key"));
        let (cn, csv) = plants_csv(&k, &f);
        assert_eq!(cn, "plenty-plants.csv");
        assert!(String::from_utf8(csv).unwrap().contains("Basil"));
    }
}
