//! The takeover of 0.20.4's files (handover §9.1): each is read once, checked, and handed to the app logic, which
//! moves it into Plenty Core's store. The old files are only read, never changed (a broken one is left where it is).
//! Every field is kept, unknown ones too; anything unreadable is left out, never a crash.
//!
//! | 0.20.4 | Here |
//! |---|---|
//! | `files/plants.json` (`"app":"Plenty Plants"`) | [`read_plants`] |
//! | `files/photos/` | photos keep their names ([`Taken::photos`]) |
//! | `files/plants_photo_sha.json`, `plants_photo_hashes.json` | [`read_hashes`] (photos aren't sent again) |
//! | `files/plants_remote_deletes.txt` | [`crate::sync::read_deletes`] |
//! | prefs `plenty_plants`, `plenty_plants_sources` | [`settings`] (through Plenty Core's settings rules) |
//! | prefs `plenty_plants_keys` | [`keys`] (sealed on this phone, never sent anywhere) |
//! | the shared bin's `plant` and `plant_home` | Plenty Core's bin takeover, put back by [`crate::bin`] |

use std::collections::BTreeMap;

use plenty_store::takeover::Pref;
use serde_json::Value;

use crate::json::{self, Obj};
use crate::model::{Home, Plant, Scan, Supply};
use crate::settings::{self, ONLINE};

/// Where 0.20.4 kept things, under the app's `files` folder.
pub mod paths {
    /// Everything but photos.
    pub const PLANTS: &str = "plants.json";
    /// Photos.
    pub const PHOTOS: &str = "photos";
    /// Plenty Connect's photo hashes.
    pub const SERVER_HASHES: &str = crate::sync::SERVER_HASHES_FILE;
    /// Other-device sync's photo hashes.
    pub const DEVICE_HASHES: &str = crate::sync::DEVICE_HASHES_FILE;
    /// Server deletes waiting.
    pub const DELETES: &str = crate::sync::DELETES_FILE;
}

/// What 0.20.4's `plants.json` held.
#[derive(Debug, Clone, Default)]
pub struct Taken {
    /// Homes.
    pub homes: Vec<Home>,
    /// Plants.
    pub plants: Vec<Plant>,
    /// Supplies.
    pub supplies: Vec<Supply>,
    /// Recent scans, newest first (the newest 40).
    pub scans: Vec<Scan>,
    /// Entries that couldn't be read (left out).
    pub skipped: usize,
}

impl Taken {
    /// Every photo name the data uses (to check they're in `files/photos`).
    pub fn photos(&self) -> Vec<String> {
        let mut out: Vec<String> = Vec::new();
        for n in self
            .plants
            .iter()
            .flat_map(|p| p.all_photos())
            .chain(self.scans.iter().map(|s| s.photo.clone()))
        {
            if !n.is_empty() && !out.contains(&n) {
                out.push(n);
            }
        }
        out
    }

    /// Whether there was anything at all (0.20.4's "had data", for its old source defaults).
    pub fn had_data(&self) -> bool {
        !self.homes.is_empty() || !self.plants.is_empty()
    }
}

/// 0.20.4's `plants.json`. None when it can't be read at all (0.20.4 set such a file aside and started empty; here
/// it's left where it is). Lists that aren't lists are empty; an entry that isn't an object is skipped.
pub fn read_plants(text: &str, now: i64, new_id: &mut dyn FnMut() -> String) -> Option<Taken> {
    let o = json::object(text)?;
    let mut t = Taken::default();
    let each = |key: &str, t: &mut Taken, f: &mut dyn FnMut(&Obj, &mut Taken)| {
        for v in json::list(&o, key) {
            match v.as_object() {
                Some(e) => f(e, t),
                None => t.skipped += 1,
            }
        }
    };
    each("homes", &mut t, &mut |e, t| {
        t.homes.push(Home::from_json(e, now, new_id))
    });
    each("plants", &mut t, &mut |e, t| {
        t.plants.push(Plant::from_json(e, now, new_id))
    });
    each("supplies", &mut t, &mut |e, t| {
        t.supplies.push(Supply::from_json(e, new_id))
    });
    each("scans", &mut t, &mut |e, t| {
        t.scans.push(Scan::from_json(e, new_id))
    });
    t.scans.sort_by_key(|s| std::cmp::Reverse(s.at));
    t.scans.truncate(crate::model::MAX_SCANS);
    Some(t)
}

/// A photo hash file (`{"<photo name>": "<hash>"}`); anything else is empty, unsafe names and non-hashes left out.
pub fn read_hashes(text: &str) -> BTreeMap<String, String> {
    json::object(text)
        .map(|o| {
            o.iter()
                .filter_map(|(k, v)| Some((k.clone(), v.as_str()?.to_string())))
                .filter(|(k, v)| crate::sync::safe_photo_name(k) && crate::sync::is_hash(v))
                .collect()
        })
        .unwrap_or_default()
}

/// A source people added (kept in the keys file, this phone only).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AddedSource {
    /// Its id.
    pub id: String,
    /// Its area.
    pub area: String,
    /// Its name.
    pub name: String,
    /// About it.
    pub about: String,
    /// `plantnet`, `plantid`, `link` or `openmeteo`.
    pub kind: String,
    /// Its address.
    pub url: String,
    /// Its key.
    pub key: String,
}

/// The keys and the sources people added: this phone only, kept sealed.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Keys {
    /// Sources people added.
    pub added: Vec<AddedSource>,
    /// The Pl@ntNet key.
    pub plantnet_key: String,
    /// The AI's address.
    pub ai_url: String,
    /// The AI's key.
    pub ai_key: String,
    /// 0.20.4 had set its new defaults (`set_020`).
    pub set_020: bool,
}

/// The sources people added, from their JSON list.
pub fn read_added(text: &str) -> Vec<AddedSource> {
    match serde_json::from_str::<Value>(text) {
        Ok(Value::Array(a)) => a
            .iter()
            .filter_map(Value::as_object)
            .map(|o| AddedSource {
                id: json::text(o, "id"),
                area: json::text(o, "area"),
                name: json::text(o, "name"),
                about: json::text(o, "about"),
                kind: json::text(o, "kind"),
                url: json::text(o, "url"),
                key: json::text(o, "key"),
            })
            .filter(|s| !s.id.is_empty())
            .collect(),
        _ => Vec::new(),
    }
}

fn text(p: &BTreeMap<String, Pref>, k: &str) -> Option<String> {
    match p.get(k) {
        Some(Pref::Text(s)) => Some(s.clone()),
        _ => None,
    }
}

/// The keys from `plenty_plants_keys` (and, from before 0.20.0, still in `plenty_plants_sources` when they were
/// never moved, as 0.20.4 moved them on its first read).
pub fn keys(keys: &BTreeMap<String, Pref>, sources: &BTreeMap<String, Pref>) -> Keys {
    let moved = matches!(keys.get("moved"), Some(Pref::Bool(true)));
    let pick = |k: &str| {
        text(keys, k)
            .or_else(|| if moved { None } else { text(sources, k) })
            .unwrap_or_default()
    };
    Keys {
        added: read_added(&pick("custom")),
        plantnet_key: pick("plantnet_key"),
        ai_url: pick("ai_url"),
        ai_key: pick("ai_key"),
        set_020: matches!(keys.get("set_020"), Some(Pref::Bool(true))),
    }
}

/// The settings to take from `plenty_plants` and `plenty_plants_sources`, as the settings file's JSON values
/// (for Plenty Core's settings rules), and the home on show (this phone's own). Keys never come through here. When
/// 0.20.4 hadn't yet set its new defaults on an install with data, online sources not set either way stay on (as
/// 0.20.4 would have kept them on its next start).
pub fn settings(
    prefs: &BTreeMap<String, Pref>,
    sources: &BTreeMap<String, Pref>,
    keys: &Keys,
    had_data: bool,
) -> (Vec<(String, Pref)>, String) {
    let defaults = settings::defaults();
    let source_defaults = settings::source_defaults();
    let mut out: Vec<(String, Pref)> = Vec::new();
    for (k, v) in prefs {
        if defaults.contains_key(k) {
            out.push((k.clone(), v.clone()));
        }
    }
    for (k, v) in sources {
        if source_defaults.contains_key(k) {
            out.push((k.clone(), v.clone()));
        }
    }
    if !keys.set_020 && had_data {
        for id in ONLINE {
            let k = format!("on_{id}");
            if !sources.contains_key(&k) {
                out.push((k, Pref::Bool(true)));
            }
        }
    }
    (out, text(prefs, "home").unwrap_or_default())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Task;
    use plenty_store::takeover::read_prefs;

    fn ids() -> impl FnMut() -> String {
        let mut n = 0;
        move || {
            n += 1;
            format!("id{n}")
        }
    }

    /// `plants.json` as 0.20.4's PlantStore writes it (org.json's compact form), two homes, a cutting, a wishlist
    /// plant, a sensor, a supply and a scan.
    const OLD: &str = r#"{"app":"Plenty Plants","version":1,"homes":[{"id":"h1","name":"Home","place":"Canberra, Australian Capital Territory","lat":-35.3,"lon":149.1,"climate":"tropical","spots":[{"id":"s1","name":"Lounge","light":"medium","outdoors":false,"lux":1800,"luxAt":1765000000000},{"id":"s2","name":"Patio","light":"sun","outdoors":true,"lux":0,"luxAt":0}],"created":1760000000000,"changed":1760000000000,"remote":"","rev":0,"dirty":false,"owner":"","share":""},{"id":"sabc","name":"Mum's","place":"","lat":0,"lon":0,"climate":"temperate","spots":[],"created":1,"changed":2,"remote":"dev9.h7","rev":4,"dirty":false,"owner":"Mum","share":"household"}],"plants":[{"id":"p1","name":"Monstera","scientific":"Monstera deliciosa","family":"Araceae","homeId":"h1","spotId":"s1","status":"growing","careKey":"monstera","every":{"water":7,"fertilise":14,"rotate":30},"last":{"water":1765700000000},"snoozed":{},"toxicity":"toxic","toxicNote":"","lightNeed":"medium","potCm":20,"notes":"","photos":["a1.jpg","a2.jpg"],"log":[{"id":"l1","kind":"added","at":1760000000000,"by":"","text":"","photo":""},{"id":"l2","kind":"photo","at":1761000000000,"by":"Emily","text":"","photo":"a2.jpg"}],"parentId":"","sensor":"sensor.monstera","dryBelow":25,"checkAt":0,"checkWhy":"","created":1760000000000,"changed":1765700000000,"remote":"","rev":0,"dirty":false,"owner":"","share":"","viewOnly":false},{"id":"p2","name":"Monstera cutting","scientific":"","family":"","homeId":"h1","spotId":"s2","status":"propagating","careKey":"","every":{},"last":{},"snoozed":{},"toxicity":"","toxicNote":"","lightNeed":"","potCm":0,"notes":"","photos":[],"log":[],"parentId":"p1","sensor":"","dryBelow":25,"checkAt":0,"checkWhy":"","created":1,"changed":1,"remote":"","rev":0,"dirty":false,"owner":"","share":"","viewOnly":false},{"id":"p3","name":"Fiddle-leaf fig","status":"wishlist"},"not an object"],"supplies":[{"id":"u1","name":"Neem oil","amount":"1 bottle","low":true,"note":""}],"scans":[{"id":"c1","kind":"identify","at":1765000000000,"title":"Monstera","detail":"91% · Monstera deliciosa","plantId":"p1","photo":"a1.jpg","data":"{\"candidates\":[]}"}]}"#;

    #[test]
    fn plants_json_from_0204() {
        let t = read_plants(OLD, 5, &mut ids()).unwrap();
        assert_eq!(
            (
                t.homes.len(),
                t.plants.len(),
                t.supplies.len(),
                t.scans.len(),
                t.skipped
            ),
            (2, 3, 1, 1, 1)
        );
        let m = &t.plants[0];
        assert_eq!(m.every(Task::Water), 7);
        assert_eq!(m.log[1].by, "Emily");
        assert_eq!(m.sensor, "sensor.monstera");
        assert_eq!(t.plants[1].parent_id, "p1");
        assert_eq!(t.plants[2].status, "wishlist");
        assert_eq!(t.plants[2].created, 5);
        assert_eq!(t.homes[1].remote.owner, "Mum");
        assert_eq!(t.homes[0].spots[0].lux, 1800);
        assert!(t.supplies[0].low);
        assert_eq!(t.photos(), vec!["a1.jpg", "a2.jpg"]);
        assert!(t.had_data());
        // byte for byte where it matters: each plant written back reads the same
        for p in &t.plants {
            let again = Plant::from_json(&p.to_json(), 0, &mut ids());
            assert_eq!(&again, p);
        }
        assert!(read_plants("{broken", 5, &mut ids()).is_none());
    }

    #[test]
    fn photo_hashes() {
        let a = "A".repeat(43);
        let h = read_hashes(&format!(
            r#"{{"a1.jpg":"{a}","../x":"{a}","b.jpg":"short","c.jpg":1}}"#
        ));
        assert_eq!(h.len(), 1);
        assert_eq!(h.get("a1.jpg"), Some(&a));
        assert!(read_hashes("[]").is_empty());
    }

    #[test]
    fn prefs_from_0204() {
        let prefs = read_prefs(
            r#"<?xml version='1.0' encoding='utf-8' standalone='yes' ?>
<map>
    <boolean name="seasons" value="false" />
    <int name="rain_skip_mm" value="10" />
    <string name="sort">name</string>
    <string name="home">h1</string>
    <long name="away_until" value="1766000000000" />
    <set name="household"><string>dog</string><string>kids</string></set>
    <boolean name="asked_notifications" value="true" />
</map>"#,
        )
        .unwrap();
        let sources = read_prefs(
            r#"<?xml version='1.0' encoding='utf-8' standalone='yes' ?>
<map>
    <boolean name="on_id-plantnet" value="true" />
    <string name="order_identify">id-plantnet,id-phone</string>
    <string name="ai_kind">anthropic</string>
</map>"#,
        )
        .unwrap();
        let kp = read_prefs(r#"<?xml version='1.0' encoding='utf-8' standalone='yes' ?>
<map>
    <boolean name="moved" value="true" />
    <boolean name="set_020" value="true" />
    <string name="plantnet_key">2b10abc</string>
    <string name="custom">[{&quot;id&quot;:&quot;my1&quot;,&quot;area&quot;:&quot;identify&quot;,&quot;name&quot;:&quot;Home server&quot;,&quot;kind&quot;:&quot;plantnet&quot;,&quot;url&quot;:&quot;http://192.168.1.5:8080&quot;,&quot;key&quot;:&quot;&quot;}]</string>
</map>"#).unwrap();
        let k = keys(&kp, &sources);
        assert_eq!(k.plantnet_key, "2b10abc");
        assert_eq!(k.added.len(), 1);
        assert_eq!(k.added[0].url, "http://192.168.1.5:8080");
        let (took, home) = settings(&prefs, &sources, &k, true);
        assert_eq!(home, "h1");
        let names: Vec<&str> = took.iter().map(|(k, _)| k.as_str()).collect();
        assert!(
            names.contains(&"seasons")
                && names.contains(&"household")
                && names.contains(&"on_id-plantnet")
        );
        assert!(
            !names.contains(&"home")
                && !names.contains(&"asked_notifications")
                && !names.contains(&"plantnet_key")
        );
        // 0.20.4 hadn't set its defaults yet: online sources that were never set stay on
        let old = Keys {
            set_020: false,
            ..k.clone()
        };
        let (took, _) = settings(&prefs, &sources, &old, true);
        assert!(took.contains(&("on_weather-openmeteo".to_string(), Pref::Bool(true))));
        let (fresh, _) = settings(&prefs, &sources, &old, false);
        assert!(!fresh.iter().any(|(k, _)| k == "on_weather-openmeteo"));
    }

    #[test]
    fn keys_never_moved_are_found_with_the_sources() {
        let sources = read_prefs(r#"<map><string name="ai_key">sk-1</string><string name="ai_url">https://api.anthropic.com</string></map>"#).unwrap();
        let k = keys(&BTreeMap::new(), &sources);
        assert_eq!(
            (k.ai_key.as_str(), k.ai_url.as_str()),
            ("sk-1", "https://api.anthropic.com")
        );
        let moved = read_prefs(r#"<map><boolean name="moved" value="true" /></map>"#).unwrap();
        assert_eq!(keys(&moved, &sources).ai_key, "");
    }
}
