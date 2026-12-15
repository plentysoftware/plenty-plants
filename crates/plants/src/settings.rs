//! Plenty Plants' own settings and their rules (0.20.4's `PlantsPrefs` and `Sources`, handover §7.2, §7.3 and §9.4):
//! the keys, their defaults, the values a settings file may give them, and the ones a file can only make more
//! private (every online source, AI, and Who sees new plants). Keys and the sources people add never travel: they
//! live in `plenty_plants_keys`, sealed on this phone, never in a settings file, Transfer, an export or the server.
//! The home on show (`home`) is this phone's own.

use std::collections::BTreeMap;

use plenty_backup::settings::{Rules, Setting, TextRule};

/// 0.20.4's settings file (`shared_prefs/plenty_plants.xml`).
pub const PREFS: &str = "plenty_plants";
/// Which sources are on, their order, and AI's on/off, kind and model (`plenty_plants_sources.xml`).
pub const SOURCES: &str = "plenty_plants_sources";
/// Keys, addresses and the sources people add: this phone only (`plenty_plants_keys.xml`).
pub const KEYS: &str = "plenty_plants_keys";
/// The soil sensor list cache.
pub const SENSORS: &str = "plenty_plants_sensors";
/// The weather cache.
pub const WEATHER: &str = "plenty_plants_weather";

/// The settings areas of Sources and AI.
pub const AREAS: [&str; 5] = ["identify", "diagnose", "info", "safety", "weather"];

/// The built-in sources' ids (kept exactly: they're in settings files and orders).
pub mod source {
    /// The identifier on this phone.
    pub const ID_PHONE: &str = "id-phone";
    /// The Plenty Connect server's identifier.
    pub const ID_SERVER: &str = "id-server";
    /// Pl@ntNet.
    pub const ID_PLANTNET: &str = "id-plantnet";
    /// Ask the iNaturalist community (a link).
    pub const ID_INAT: &str = "id-inat";
    /// The plant checker on this phone.
    pub const DX_CHECKER: &str = "dx-checker";
    /// Pl@ntNet's diseases.
    pub const DX_PLANTNET: &str = "dx-plantnet";
    /// The care library.
    pub const INFO_LIBRARY: &str = "info-library";
    /// Wikipedia.
    pub const INFO_WIKIPEDIA: &str = "info-wikipedia";
    /// GBIF.
    pub const INFO_GBIF: &str = "info-gbif";
    /// The safety list on this phone.
    pub const SAFETY_LIST: &str = "safety-list";
    /// The ASPCA list (a link).
    pub const SAFETY_ASPCA: &str = "safety-aspca";
    /// Queensland's weeds on this phone.
    pub const SAFETY_WEEDS: &str = "safety-weeds";
    /// Open-Meteo.
    pub const WEATHER_OPENMETEO: &str = "weather-openmeteo";
}

/// The built-in sources that work on the phone and send nothing: on to start with.
pub const ON_PHONE: [&str; 5] = [
    source::ID_PHONE,
    source::DX_CHECKER,
    source::INFO_LIBRARY,
    source::SAFETY_LIST,
    source::SAFETY_WEEDS,
];

/// The built-in online sources (and links): off to start with, and a settings file can only switch them off.
pub const ONLINE: [&str; 8] = [
    source::ID_SERVER,
    source::ID_PLANTNET,
    source::ID_INAT,
    source::DX_PLANTNET,
    source::INFO_WIKIPEDIA,
    source::INFO_GBIF,
    source::SAFETY_ASPCA,
    source::WEATHER_OPENMETEO,
];

/// Which area each built-in source is in.
pub fn area_of(id: &str) -> &'static str {
    match id.split('-').next().unwrap_or("") {
        "id" => "identify",
        "dx" => "diagnose",
        "info" => "info",
        "safety" => "safety",
        _ => "weather",
    }
}

/// The kinds of AI people can set up (`ai_kind`; "" none yet).
pub const AI_KINDS: [&str; 4] = ["", "openai", "anthropic", "server"];

/// What never travels from the keys file.
pub const KEYS_NEVER_TRAVEL: [&str; 4] = ["custom", "plantnet_key", "ai_url", "ai_key"];

/// `plenty_plants`' settings with their defaults (and kinds). Left out: `home` (this phone's own) and
/// `asked_notifications`.
pub fn defaults() -> BTreeMap<String, Setting> {
    let mut m = BTreeMap::new();
    let mut put = |k: &str, v: Setting| {
        m.insert(k.to_string(), v);
    };
    put("seasons", Setting::Bool(true));
    put("weather_care", Setting::Bool(true));
    put("rain_skip_mm", Setting::Int(6));
    put("hot_day", Setting::Int(33));
    put("household", Setting::Texts(Vec::new()));
    put("remind", Setting::Bool(true));
    put("remind_at", Setting::Int(7 * 60));
    put("sort", Setting::Text("care".into()));
    put("who_sees", Setting::Text("household".into()));
    put("my_name", Setting::Text(String::new()));
    put("away_until", Setting::Long(0));
    m
}

/// `plenty_plants_sources`' settings with their defaults: on-phone sources on, online ones off, no orders, AI off.
pub fn source_defaults() -> BTreeMap<String, Setting> {
    let mut m = BTreeMap::new();
    for id in ON_PHONE {
        m.insert(format!("on_{id}"), Setting::Bool(true));
    }
    for id in ONLINE {
        m.insert(format!("on_{id}"), Setting::Bool(false));
    }
    for a in AREAS {
        m.insert(format!("order_{a}"), Setting::Text(String::new()));
    }
    m.insert("ai_on".into(), Setting::Bool(false));
    m.insert("ai_kind".into(), Setting::Text(String::new()));
    m.insert("ai_model".into(), Setting::Text(String::new()));
    m
}

fn plain(v: &str, max: usize) -> bool {
    v.encode_utf16().count() <= max && !v.chars().any(|c| (c as u32) < 0x20)
}

/// Whether an order (`order_<area>`) is one a file may give: up to 2,000 of `A-Za-z0-9,_-`.
pub fn order_ok(v: &str) -> bool {
    v.len() <= 2000
        && v.bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b',' || b == b'_' || b == b'-')
}

/// The values a settings file may give the text settings.
pub fn text_ok(key: &str, v: &str) -> Option<bool> {
    Some(match key {
        "sort" => ["care", "name", "recent"].contains(&v),
        "who_sees" => ["household", "private"].contains(&v),
        "my_name" => plain(v, 60),
        "ai_kind" => AI_KINDS.contains(&v),
        "ai_model" => plain(v, 120),
        k if k.starts_with("order_") => order_ok(v),
        _ => return None,
    })
}

/// The settings a file can only make more private, each with its safe value.
pub fn guarded() -> BTreeMap<String, Option<Setting>> {
    let mut m = BTreeMap::new();
    for id in ONLINE {
        m.insert(format!("on_{id}"), Some(Setting::Bool(false)));
    }
    m.insert("ai_on".into(), Some(Setting::Bool(false)));
    m.insert("who_sees".into(), Some(Setting::Text("private".into())));
    m
}

/// Plenty Core's settings rules for Plants' two travelling files.
pub fn rules() -> Rules {
    let mut defaults = defaults();
    defaults.extend(source_defaults());
    let mut app_text: std::collections::HashMap<String, TextRule> =
        std::collections::HashMap::new();
    let keys: Vec<String> = ["sort", "who_sees", "my_name", "ai_kind", "ai_model"]
        .iter()
        .map(|s| s.to_string())
        .chain(AREAS.iter().map(|a| format!("order_{a}")))
        .collect();
    for k in keys {
        let key = k.clone();
        app_text.insert(
            k,
            Box::new(move |v: &str| text_ok(&key, v).unwrap_or(false)),
        );
    }
    Rules {
        app_text,
        any_keys: false,
        defaults,
        guarded: guarded(),
        phone_only: vec!["home".into(), "asked_notifications".into()],
    }
}

/// The rain choices (mm) and the hot-day choices (°C) on Plants and care.
pub const RAIN_CHOICES: [i32; 5] = [3, 6, 10, 15, 25];
/// The hot-day choices, °C.
pub const HOT_CHOICES: [i32; 5] = [30, 32, 33, 35, 38];
/// The daily reminder's times (minutes after midnight): 6, 7, 8 or 9 am, 12 pm, 5, 6 or 7 pm.
pub const REMIND_TIMES: [i32; 8] = [360, 420, 480, 540, 720, 1020, 1080, 1140];

/// A source order as kept (`id-phone,id-plantnet`) read back, unknown ids kept in their place.
pub fn order(text: &str) -> Vec<String> {
    text.split(',')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(String::from)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use plenty_backup::settings::{accept, is_secret, Value};

    // 0.20.4's Plants020Test.settingsFilesHaveEveryDefault
    #[test]
    fn every_default() {
        let d = defaults();
        assert_eq!(d.get("remind"), Some(&Setting::Bool(true)));
        assert_eq!(d.get("remind_at"), Some(&Setting::Int(420)));
        assert_eq!(d.get("away_until"), Some(&Setting::Long(0)));
        assert!(!d.contains_key("home"));
        let s = source_defaults();
        for id in ONLINE {
            assert_eq!(
                s.get(&format!("on_{id}")),
                Some(&Setting::Bool(false)),
                "{id}"
            );
        }
        for id in ON_PHONE {
            assert_eq!(
                s.get(&format!("on_{id}")),
                Some(&Setting::Bool(true)),
                "{id}"
            );
        }
        assert_eq!(s.get("ai_on"), Some(&Setting::Bool(false)));
        for k in KEYS_NEVER_TRAVEL {
            assert!(!s.contains_key(k), "{k}");
        }
        assert!(is_secret("plantnet_key"));
        assert!(is_secret("ai_url"));
    }

    // 0.20.4's Plants020Test.aFileCanOnlyMakeThingsMorePrivate
    #[test]
    fn a_file_can_only_make_things_more_private() {
        let rules = rules();
        let now = BTreeMap::from([
            ("ai_on".to_string(), Setting::Bool(false)),
            ("on_weather-openmeteo".to_string(), Setting::Bool(false)),
            ("who_sees".to_string(), Setting::Text("private".into())),
        ]);
        let incoming = vec![
            ("ai_on".to_string(), Value::Bool(true)),
            ("on_weather-openmeteo".to_string(), Value::Bool(true)),
            ("who_sees".to_string(), Value::Text("household".into())),
            ("sort".to_string(), Value::Text("name".into())),
            ("ai_kind".to_string(), Value::Text("somewhere-else".into())),
            (
                "order_identify".to_string(),
                Value::Text("id-phone,id-plantnet".into()),
            ),
            ("home".to_string(), Value::Text("h1".into())),
        ];
        let took: BTreeMap<String, Setting> = accept(&now, &incoming, &rules).into_iter().collect();
        assert!(!took.contains_key("ai_on"));
        assert!(!took.contains_key("on_weather-openmeteo"));
        assert!(!took.contains_key("who_sees"));
        assert!(!took.contains_key("ai_kind"));
        assert!(!took.contains_key("home"));
        assert_eq!(took.get("sort"), Some(&Setting::Text("name".into())));
        assert_eq!(
            took.get("order_identify"),
            Some(&Setting::Text("id-phone,id-plantnet".into()))
        );
        // switching off is always fine
        let on = BTreeMap::from([
            ("ai_on".to_string(), Setting::Bool(true)),
            ("who_sees".to_string(), Setting::Text("household".into())),
        ]);
        let off: BTreeMap<String, Setting> = accept(
            &on,
            &[
                ("ai_on".into(), Value::Bool(false)),
                ("who_sees".into(), Value::Text("private".into())),
            ],
            &rules,
        )
        .into_iter()
        .collect();
        assert_eq!(off.get("ai_on"), Some(&Setting::Bool(false)));
        assert_eq!(off.get("who_sees"), Some(&Setting::Text("private".into())));
    }

    // 0.20.4's Plants020Test.onlineSourcesStartOff
    #[test]
    fn online_sources_start_off() {
        assert!(ONLINE.contains(&source::ID_PLANTNET));
        assert!(ONLINE.contains(&source::WEATHER_OPENMETEO));
        assert!(ONLINE.contains(&source::ID_SERVER));
        assert!(!ONLINE.contains(&source::ID_PHONE));
        assert!(ONLINE.iter().all(|o| !ON_PHONE.contains(o)));
        assert_eq!(ONLINE.len() + ON_PHONE.len(), 13);
        assert_eq!(area_of(source::DX_PLANTNET), "diagnose");
        assert_eq!(area_of(source::WEATHER_OPENMETEO), "weather");
    }

    #[test]
    fn text_rules() {
        assert_eq!(text_ok("my_name", &"x".repeat(60)), Some(true));
        assert_eq!(text_ok("my_name", &"x".repeat(61)), Some(false));
        assert_eq!(text_ok("ai_model", "a\nb"), Some(false));
        assert_eq!(text_ok("order_safety", "a b"), Some(false));
        assert_eq!(text_ok("unknown", "x"), None);
        assert_eq!(
            order("id-phone, ,id-plantnet"),
            vec!["id-phone", "id-plantnet"]
        );
    }
}
