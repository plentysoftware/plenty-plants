//! The care library built into the app (`data/care.json`, our own data carried across from 0.20.4 as it is):
//! watering, feeding, light and pet safety for the plants people grow most in Australian homes and gardens, plus the
//! tools' data (`weeds.json`, `pests.json`, `veggies.json`, `guides.json`). It works offline and is the first "Plant
//! info and care" source.
//!
//! ```
//! let lib = plants::library::Library::built_in();
//! let e = lib.find("Monstera deliciosa", "").unwrap();
//! assert_eq!(e.key, "monstera");
//! assert_eq!(plants::library::clean("  Monstera ×  Deliciosa "), "monstera x deliciosa");
//! ```

use serde_json::Value;

use crate::json::{self, Obj};
use crate::model::{toxicity, Plant, Task};

/// The care library's file.
pub const CARE_JSON: &str = include_str!("../data/care.json");
/// Queensland's weeds (restricted and others), checked December 2026.
pub const WEEDS_JSON: &str = include_str!("../data/weeds.json");
/// The pest guide.
pub const PESTS_JSON: &str = include_str!("../data/pests.json");
/// The veggie calendar.
pub const VEGGIES_JSON: &str = include_str!("../data/veggies.json");
/// The care guides.
pub const GUIDES_JSON: &str = include_str!("../data/guides.json");

/// One plant in the care library.
#[derive(Debug, Clone, PartialEq)]
pub struct Entry {
    /// Its key (what a plant's `careKey` names).
    pub key: String,
    /// Its common name.
    pub name: String,
    /// Other names.
    pub aka: Vec<String>,
    /// Its scientific name.
    pub sci: String,
    /// Scientific names (cleaned) it matches, a plant's name starting with one.
    pub matches: Vec<String>,
    /// Days between waterings in the warm season.
    pub water_warm: i32,
    /// And in the cool season (0: let it rest dry).
    pub water_cool: i32,
    /// Days between feeds (0 none).
    pub feed: i32,
    /// Days between mists (0 none).
    pub mist: i32,
    /// The light it needs.
    pub light: String,
    /// `pets`, `pets-severe`, `cats-severe`, `irritant`, `safe` or `check`.
    pub toxic: String,
    /// Why.
    pub toxic_note: String,
    /// How easy it is.
    pub level: String,
    /// About it.
    pub about: String,
    /// Care tips.
    pub tips: Vec<String>,
    /// Grown outside.
    pub outdoor: bool,
    /// `indoor`, `outdoor`, `herb`, `weed`…
    pub kind: String,
}

impl Entry {
    fn from_json(p: &Obj) -> Option<Entry> {
        let key = json::text(p, "key");
        if key.is_empty() {
            return None;
        }
        let water = json::list(p, "water");
        let at = |i: usize, d: i32| {
            water
                .get(i)
                .and_then(Value::as_f64)
                .map(|f| f as i32)
                .unwrap_or(d)
        };
        Some(Entry {
            key,
            name: json::text(p, "name"),
            aka: json::words(p, "aka"),
            sci: json::text(p, "sci"),
            matches: json::words(p, "match"),
            water_warm: if water.is_empty() { 7 } else { at(0, 0) },
            water_cool: if water.is_empty() { 10 } else { at(1, 0) },
            feed: json::int(p, "feed"),
            mist: json::int(p, "mist"),
            light: json::text_or(p, "light", "medium"),
            toxic: json::text_or(p, "toxic", "check"),
            toxic_note: json::text(p, "toxicNote"),
            level: json::text(p, "level"),
            about: json::text(p, "about"),
            tips: json::words(p, "tips"),
            outdoor: json::boolean(p, "outdoor"),
            kind: json::text_or(p, "kind", "indoor"),
        })
    }

    /// Toxic to pets or people in some way.
    pub fn is_toxic(&self) -> bool {
        matches!(
            self.toxic.as_str(),
            "pets" | "pets-severe" | "cats-severe" | "irritant"
        )
    }

    /// A weed.
    pub fn is_weed(&self) -> bool {
        self.kind == "weed"
    }
}

/// The care library.
#[derive(Debug, Clone, Default)]
pub struct Library {
    /// Every entry, in the file's order.
    pub entries: Vec<Entry>,
}

/// A name made ready for matching: lower case, "×" as "x", spaces squeezed.
pub fn clean(s: &str) -> String {
    s.to_lowercase()
        .replace('×', "x")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

impl Library {
    /// The library from a care file (an unreadable file is an empty library, as 0.20.4).
    pub fn parse(text: &str) -> Library {
        let entries = json::object(text)
            .map(|o| {
                json::objects(&o, "plants")
                    .filter_map(Entry::from_json)
                    .collect()
            })
            .unwrap_or_default();
        Library { entries }
    }

    /// The library built into the app.
    pub fn built_in() -> Library {
        Library::parse(CARE_JSON)
    }

    /// An entry by its key ("" is none).
    pub fn get(&self, key: &str) -> Option<&Entry> {
        if key.is_empty() {
            return None;
        }
        self.entries.iter().find(|e| e.key == key)
    }

    /// The entry for a scientific name (the longest match wins), else for a common name or other name.
    pub fn find(&self, scientific: &str, common: &str) -> Option<&Entry> {
        let s = clean(scientific);
        if !s.is_empty() {
            let mut best: Option<&Entry> = None;
            let mut best_len = 0;
            for e in &self.entries {
                for m in &e.matches {
                    if s.starts_with(m.as_str()) && m.len() > best_len {
                        best = Some(e);
                        best_len = m.len();
                    }
                }
            }
            if best.is_some() {
                return best;
            }
        }
        let c = common.trim().to_lowercase();
        if c.is_empty() {
            return None;
        }
        self.entries
            .iter()
            .find(|e| e.name.to_lowercase() == c || e.aka.iter().any(|a| a.to_lowercase() == c))
    }

    /// Entries whose name, other names or scientific name holds `q`, by name (all of them for nothing typed).
    pub fn search(&self, q: &str) -> Vec<&Entry> {
        let w = q.trim().to_lowercase();
        let mut out: Vec<&Entry> = self
            .entries
            .iter()
            .filter(|e| {
                w.is_empty()
                    || e.name.to_lowercase().contains(&w)
                    || e.sci.to_lowercase().contains(&w)
                    || e.aka.iter().any(|a| a.to_lowercase().contains(&w))
            })
            .collect();
        out.sort_by(|a, b| a.name.cmp(&b.name));
        out
    }
}

/// A plant's schedule and safety from its library entry (a new plant, or Care from changed): water every warm-season
/// interval; feed and mist when the entry has them; turn every 30 days when it's an indoor plant.
pub fn apply_to(p: &mut Plant, e: &Entry) {
    p.care_key = e.key.clone();
    p.every.clear();
    p.set_every(Task::Water, e.water_warm);
    if e.feed > 0 {
        p.set_every(Task::Fertilise, e.feed);
    }
    if e.mist > 0 {
        p.set_every(Task::Mist, e.mist);
    }
    if !e.outdoor || e.kind == "indoor" {
        p.set_every(Task::Rotate, 30);
    }
    p.toxicity = if e.is_toxic() {
        toxicity::TOXIC.into()
    } else if e.toxic == "safe" {
        toxicity::SAFE.into()
    } else {
        String::new()
    };
    p.toxic_note = e.toxic_note.clone();
    p.light_need = e.light.clone();
    if p.scientific.is_empty() {
        p.scientific = e.sci.clone();
    }
}

/// One of Queensland's weeds.
#[derive(Debug, Clone, PartialEq)]
pub struct Weed {
    /// Its key.
    pub key: String,
    /// Its name.
    pub name: String,
    /// Its scientific name.
    pub sci: String,
    /// Scientific names (cleaned) it matches.
    pub matches: Vec<String>,
    /// `restricted` or another status.
    pub status: String,
}

/// The weeds list.
pub fn weeds() -> Vec<Weed> {
    json::object(WEEDS_JSON)
        .map(|o| {
            json::objects(&o, "weeds")
                .map(|w| Weed {
                    key: json::text(w, "key"),
                    name: json::text(w, "name"),
                    sci: json::text(w, "sci"),
                    matches: json::words(w, "match"),
                    status: json::text(w, "status"),
                })
                .collect()
        })
        .unwrap_or_default()
}

/// The weed a scientific name is, if any (the longest match).
pub fn weed_for<'a>(weeds: &'a [Weed], scientific: &str) -> Option<&'a Weed> {
    let s = clean(scientific);
    if s.is_empty() {
        return None;
    }
    weeds
        .iter()
        .flat_map(|w| w.matches.iter().map(move |m| (w, m)))
        .filter(|(_, m)| s.starts_with(m.as_str()))
        .max_by_key(|(_, m)| m.len())
        .map(|(w, _)| w)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_library_reads() {
        let lib = Library::built_in();
        assert_eq!(lib.entries.len(), 78);
        let a = lib.get("aglaonema").unwrap();
        assert_eq!((a.water_warm, a.water_cool, a.feed), (5, 9, 21));
        assert!(a.is_toxic());
        assert!(lib.get("").is_none());
        assert!(lib.search("").len() == 78);
        assert!(lib.search("evergreen").iter().any(|e| e.key == "aglaonema"));
    }

    #[test]
    fn names_match_most_specific_first() {
        let lib = Library::built_in();
        assert_eq!(
            lib.find("Aglaonema 'Silver Bay'", "").unwrap().key,
            "aglaonema"
        );
        assert_eq!(lib.find("", "chinese evergreen").unwrap().key, "aglaonema");
        assert!(lib.find("Nothingus atall", "").is_none());
    }

    #[test]
    fn a_new_plant_takes_its_entry() {
        let lib = Library::built_in();
        let e = lib.get("aglaonema").unwrap();
        let mut p = Plant::new("p", "Chinese Evergreen", 0);
        apply_to(&mut p, e);
        assert_eq!(p.every(Task::Water), 5);
        assert_eq!(p.every(Task::Fertilise), 21);
        assert_eq!(p.every(Task::Mist), 0);
        assert_eq!(p.every(Task::Rotate), 30);
        assert!(p.is_toxic());
        assert_eq!(p.scientific, "Aglaonema");
    }

    #[test]
    fn weeds_read_and_match() {
        let w = weeds();
        assert!(w.len() > 5);
        assert_eq!(weed_for(&w, "Lantana camara").unwrap().key, "lantana");
        assert!(weed_for(&w, "").is_none());
    }

    #[test]
    fn the_tools_data_reads() {
        for (name, text, key) in [
            ("pests", PESTS_JSON, "pests"),
            ("veggies", VEGGIES_JSON, "veggies"),
            ("guides", GUIDES_JSON, "guides"),
        ] {
            let o = json::object(text).unwrap();
            assert!(!json::list(&o, key).is_empty(), "{name}");
        }
    }
}
