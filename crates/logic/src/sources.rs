//! Where Plants gets its answers, area by area (0.20.4's `Sources`, handover §7.3): Identify, Diagnose, Plant info
//! and care, Safety and Weather. The sources on the phone start on; every online one (and AI) starts off and is
//! turned on by the person; each area has its own order and its own Add a source. Sources people add, the Pl@ntNet
//! key and AI's address and key are sealed on this phone (Plenty Core's secret), never in a settings file, Transfer,
//! an export or the server. And the AI write-ups (0.20.4's `Ai`): an OpenAI-style API, Anthropic's, or the Plenty
//! Connect server, off to start with; only a diagnosis's facts and one photo are sent.

use plants::settings::{source as ids, AREAS, ONLINE};
use serde_json::{json, Value};

use crate::keep::{Kept, Problem};
use crate::phone::Phone;
use crate::takeover::secret;

/// A source you add: Pl@ntNet or a server like it.
pub const KIND_PLANTNET: &str = "plantnet";
/// Plant.id.
pub const KIND_PLANTID: &str = "plantid";
/// A web page with `{name}` and `{scientific}`.
pub const KIND_LINK: &str = "link";
/// An Open-Meteo server.
pub const KIND_OPENMETEO: &str = "openmeteo";

/// One source.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Source {
    /// Its id (`id-phone`, `my-1a2b3c4d`).
    pub id: String,
    /// Its area.
    pub area: String,
    /// Its name.
    pub name: String,
    /// What it is.
    pub about: String,
    /// Built in.
    pub built_in: bool,
    /// What a source you added is.
    pub kind: String,
    /// Its address.
    pub url: String,
    /// Its key.
    pub key: String,
}

/// An area's name and line.
pub fn area_name(area: &str) -> &'static str {
    match area {
        "identify" => "Identify",
        "diagnose" => "Diagnose",
        "info" => "Plant info and care",
        "safety" => "Safety",
        "weather" => "Weather",
        _ => "",
    }
}

/// What an area's page says at the top.
pub fn area_line(area: &str) -> &'static str {
    match area {
        "identify" => "Where Plants looks when you identify a plant, tried in this order.",
        "diagnose" => "What works out what's wrong with a plant.",
        "info" => "Where a plant's care notes and summary come from.",
        "safety" => "What says whether a plant is toxic, or a weed.",
        "weather" => "Each home's weather, for rain skips, hot days and Diagnose.",
        _ => "",
    }
}

fn built(id: &str, area: &str, name: &str, about: &str) -> Source {
    Source {
        id: id.into(),
        area: area.into(),
        name: name.into(),
        about: about.into(),
        built_in: true,
        kind: String::new(),
        url: String::new(),
        key: String::new(),
    }
}

/// The built-in sources, with 0.20.4's names and words.
pub fn built_ins() -> Vec<Source> {
    vec![
        built(ids::ID_PHONE, "identify", "On this phone", "The Iris plant identifier, built in (about 1,500 common plants). Works offline; photos never leave the phone."),
        built(ids::ID_SERVER, "identify", "Your Plenty Connect server", "Identifies on your own server, if it has a plant identifier set up."),
        built(ids::ID_PLANTNET, "identify", "Pl@ntNet", "Over 50,000 plants from a worldwide science project. Needs your free key (500 a day)."),
        built(ids::ID_INAT, "identify", "iNaturalist", "A link to ask the iNaturalist community when nothing else is sure."),
        built(ids::DX_CHECKER, "diagnose", "Plant checker", "Built in: works through what you noticed, the plant's care, its spot and the weather. Works offline."),
        built(ids::DX_PLANTNET, "diagnose", "Pl@ntNet diseases", "Looks at your close-ups for diseases. Uses your Pl@ntNet key."),
        built(ids::INFO_LIBRARY, "info", "Care library", "Built in: watering, feeding, light and pet safety for common Australian plants. Works offline."),
        built(ids::INFO_WIKIPEDIA, "info", "Wikipedia", "A short summary of the plant."),
        built(ids::INFO_GBIF, "info", "GBIF", "The plant's family and accepted scientific name."),
        built(ids::SAFETY_LIST, "safety", "Care library safety", "Built in: which plants are toxic to cats, dogs and people."),
        built(ids::SAFETY_ASPCA, "safety", "ASPCA plant list", "A link to the ASPCA's list of plants toxic and safe for pets."),
        built(ids::SAFETY_WEEDS, "safety", "Queensland weeds", "Built in: warns when a plant is a restricted invasive plant or a weed in Queensland."),
        built(ids::WEATHER_OPENMETEO, "weather", "Open-Meteo", "Free weather for each home, from national weather models (the Bureau of Meteorology's included). Only the home's position is sent."),
    ]
}

/// The sources people added (sealed on this phone).
pub fn added(phone: &dyn Phone) -> Vec<Source> {
    let text = phone.secret(secret::ADDED).unwrap_or_default();
    serde_json::from_str::<Value>(&text)
        .ok()
        .and_then(|v| v.as_array().cloned())
        .unwrap_or_default()
        .iter()
        .filter_map(|o| {
            let t = |k: &str| o.get(k).and_then(Value::as_str).unwrap_or("").to_string();
            let id = t("id");
            (!id.is_empty()).then(|| Source {
                id,
                area: t("area"),
                name: t("name"),
                about: t("about"),
                built_in: false,
                kind: t("kind"),
                url: t("url"),
                key: t("key"),
            })
        })
        .collect()
}

fn save_added(phone: &dyn Phone, list: &[Source]) {
    let v: Vec<Value> = list
        .iter()
        .map(|s| json!({"id": s.id, "area": s.area, "name": s.name, "about": s.about, "kind": s.kind, "url": s.url, "key": s.key}))
        .collect();
    phone.keep_secret(secret::ADDED, &Value::Array(v).to_string());
}

/// Adds (or changes) a source; a new one is switched on.
pub fn add(k: &mut Kept, phone: &dyn Phone, mut s: Source) -> Result<Source, Problem> {
    if s.id.is_empty() {
        let seed: String = crate::phone::Ids::new(phone)
            .next()
            .chars()
            .take(8)
            .collect();
        s.id = format!("my-{seed}");
    }
    s.url = s.url.trim().to_string();
    s.key = s.key.trim().to_string();
    s.built_in = false;
    let mut list: Vec<Source> = added(phone).into_iter().filter(|x| x.id != s.id).collect();
    list.push(s.clone());
    save_added(phone, &list);
    set_on(k, &s.id, true)?;
    Ok(s)
}

/// Removes a source you added.
pub fn remove(k: &mut Kept, phone: &dyn Phone, id: &str) -> Result<(), Problem> {
    let list: Vec<Source> = added(phone).into_iter().filter(|x| x.id != id).collect();
    save_added(phone, &list);
    k.state.settings.remove(&format!("on_{id}"));
    k.save_state()
}

/// A source by id.
pub fn get(phone: &dyn Phone, id: &str) -> Option<Source> {
    built_ins()
        .into_iter()
        .chain(added(phone))
        .find(|s| s.id == id)
}

/// Whether a source is on: on-phone ones and ones you added start on, built-in online ones off.
pub fn is_on(k: &Kept, id: &str) -> bool {
    k.state
        .settings
        .get(&format!("on_{id}"))
        .and_then(Value::as_bool)
        .unwrap_or(!ONLINE.contains(&id))
}

/// Turns a source on or off.
pub fn set_on(k: &mut Kept, id: &str, on: bool) -> Result<(), Problem> {
    k.set(&format!("on_{id}"), json!(on))
}

/// An area's sources in the order they're tried.
pub fn in_area(k: &Kept, phone: &dyn Phone, area: &str) -> Vec<Source> {
    let all: Vec<Source> = built_ins()
        .into_iter()
        .chain(added(phone))
        .filter(|s| s.area == area)
        .collect();
    let order = plants::settings::order(&k.words(&format!("order_{area}")));
    let mut indexed: Vec<(usize, Source)> = all
        .iter()
        .enumerate()
        .map(|(i, s)| {
            (
                order.iter().position(|o| *o == s.id).unwrap_or(1000 + i),
                s.clone(),
            )
        })
        .collect();
    indexed.sort_by_key(|x| x.0);
    indexed.into_iter().map(|x| x.1).collect()
}

/// The sources switched on in an area, in order.
pub fn active(k: &Kept, phone: &dyn Phone, area: &str) -> Vec<Source> {
    in_area(k, phone, area)
        .into_iter()
        .filter(|s| is_on(k, &s.id))
        .collect()
}

/// How the order changes: up or down one, to the top, to the bottom.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Move {
    /// Up one.
    Up,
    /// Down one.
    Down,
    /// To the top.
    Top,
    /// To the bottom.
    Bottom,
}

/// Moves a source within its area.
pub fn move_source(
    k: &mut Kept,
    phone: &dyn Phone,
    area: &str,
    id: &str,
    how: Move,
) -> Result<(), Problem> {
    let mut list: Vec<String> = in_area(k, phone, area).into_iter().map(|s| s.id).collect();
    let Some(i) = list.iter().position(|x| x == id) else {
        return Ok(());
    };
    let last = list.len().saturating_sub(1);
    let j = match how {
        Move::Up => i.saturating_sub(1),
        Move::Down => (i + 1).min(last),
        Move::Top => 0,
        Move::Bottom => last,
    };
    let x = list.remove(i);
    list.insert(j, x);
    k.set(&format!("order_{area}"), json!(list.join(",")))
}

/// How many of an area's sources are on ("2 on" or "Off").
pub fn on_count(k: &Kept, phone: &dyn Phone, area: &str) -> String {
    let n = active(k, phone, area).len();
    if n == 0 {
        "Off".into()
    } else {
        format!("{n} on")
    }
}

/// How many online sources are on in an area (Privacy and security › Going online).
pub fn online_on(k: &Kept, phone: &dyn Phone, area: &str) -> usize {
    active(k, phone, area)
        .iter()
        .filter(|s| !plants::settings::ON_PHONE.contains(&s.id.as_str()))
        .count()
}

/// The Pl@ntNet key ("" none).
pub fn plantnet_key(phone: &dyn Phone) -> String {
    phone.secret(secret::PLANTNET_KEY).unwrap_or_default()
}

/// Saving a key is saying yes to Pl@ntNet: it's turned on for Identify and Diagnose.
pub fn set_plantnet_key(k: &mut Kept, phone: &dyn Phone, key: &str) -> Result<(), Problem> {
    phone.keep_secret(secret::PLANTNET_KEY, key.trim());
    if !key.trim().is_empty() {
        set_on(k, ids::ID_PLANTNET, true)?;
        set_on(k, ids::DX_PLANTNET, true)?;
    }
    Ok(())
}

/// The Open-Meteo server people added and turned on ("" Open-Meteo's own).
pub fn weather_server(k: &Kept, phone: &dyn Phone) -> String {
    added(phone)
        .into_iter()
        .find(|s| s.area == "weather" && s.kind == KIND_OPENMETEO && is_on(k, &s.id))
        .map(|s| s.url)
        .unwrap_or_default()
}

/// Whether the weather may be asked for (Open-Meteo, or a server people added, on).
pub fn weather_on(k: &Kept, phone: &dyn Phone) -> bool {
    is_on(k, ids::WEATHER_OPENMETEO) || !weather_server(k, phone).is_empty()
}

/// Every area, in order.
pub fn areas() -> [&'static str; 5] {
    AREAS
}

// ------------------------------------------------------------------------------------------------ AI

/// The AI set-up.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Ai {
    /// AI write-ups on.
    pub on: bool,
    /// `openai`, `anthropic`, `server`, or "".
    pub kind: String,
    /// Its address (sealed).
    pub url: String,
    /// Its key (sealed).
    pub key: String,
    /// The model.
    pub model: String,
}

impl Ai {
    /// Ready to ask: on, set up, with a model (the server needs none).
    pub fn ready(&self) -> bool {
        self.on && !self.kind.is_empty() && (self.kind == "server" || !self.model.is_empty())
    }
}

/// The AI's words for its kind.
pub fn ai_kind_name(kind: &str) -> &'static str {
    match kind {
        "openai" => "OpenAI-style API",
        "anthropic" => "Anthropic (Claude)",
        "local" => "A model on your computer or server",
        "server" => "My Plenty Connect server",
        _ => "Not set up",
    }
}

/// The AI set-up as kept.
pub fn ai(k: &Kept, phone: &dyn Phone) -> Ai {
    Ai {
        on: k.flag("ai_on"),
        kind: k.words("ai_kind"),
        url: phone.secret(secret::AI_URL).unwrap_or_default(),
        key: phone.secret(secret::AI_KEY).unwrap_or_default(),
        model: k.words("ai_model"),
    }
}

/// Keeps the AI set-up (the address and key sealed).
pub fn set_ai(k: &mut Kept, phone: &dyn Phone, a: &Ai) -> Result<(), Problem> {
    phone.keep_secret(secret::AI_URL, a.url.trim());
    phone.keep_secret(secret::AI_KEY, a.key.trim());
    k.state.settings.insert("ai_kind".into(), json!(a.kind));
    k.state.settings.insert(
        "ai_model".into(),
        json!(a.model.trim().chars().take(120).collect::<String>()),
    );
    k.state.settings.insert("ai_on".into(), json!(a.on));
    k.save_state()
}

/// Forget this set-up.
pub fn forget_ai(k: &mut Kept, phone: &dyn Phone) -> Result<(), Problem> {
    phone.keep_secret(secret::AI_URL, "");
    phone.keep_secret(secret::AI_KEY, "");
    k.state.settings.remove("ai_kind");
    k.state.settings.remove("ai_model");
    k.state.settings.insert("ai_on".into(), json!(false));
    k.save_state()
}

/// An AI request: its address, headers and body.
pub type AiRequest = (String, Vec<(&'static str, String)>, String);

/// The AI's request: (address, headers, body) for the kind; None for the server (sent through Plenty Connect).
pub fn ai_request(a: &Ai, prompt: &str, photo_base64: Option<&str>) -> Option<AiRequest> {
    match a.kind.as_str() {
        "openai" | "local" => {
            let base = if a.url.trim().is_empty() {
                "https://api.openai.com/v1".to_string()
            } else {
                a.url.trim().trim_end_matches('/').to_string()
            };
            let url = if base.ends_with("/chat/completions") {
                base
            } else {
                format!("{base}/chat/completions")
            };
            let mut content = vec![json!({"type": "text", "text": prompt})];
            if let Some(p) = photo_base64 {
                content.push(json!({"type": "image_url", "image_url": {"url": format!("data:image/jpeg;base64,{p}")}}));
            }
            let body = json!({"model": a.model, "max_tokens": 500, "messages": [{"role": "user", "content": content}]});
            let mut h = Vec::new();
            if !a.key.is_empty() {
                h.push(("Authorization", format!("Bearer {}", a.key)));
            }
            Some((url, h, body.to_string()))
        }
        "anthropic" => {
            let base = if a.url.trim().is_empty() {
                "https://api.anthropic.com".to_string()
            } else {
                a.url.trim().trim_end_matches('/').to_string()
            };
            let mut content = Vec::new();
            if let Some(p) = photo_base64 {
                content.push(json!({"type": "image", "source": {"type": "base64", "media_type": "image/jpeg", "data": p}}));
            }
            content.push(json!({"type": "text", "text": prompt}));
            let body = json!({"model": a.model, "max_tokens": 500, "messages": [{"role": "user", "content": content}]});
            Some((
                format!("{base}/v1/messages"),
                vec![
                    ("x-api-key", a.key.clone()),
                    ("anthropic-version", "2023-06-01".into()),
                ],
                body.to_string(),
            ))
        }
        _ => None,
    }
}

/// The AI's answer in words, from its kind's answer.
pub fn ai_answer(kind: &str, text: &str) -> Option<String> {
    let v: Value = serde_json::from_str(text).ok()?;
    let s = match kind {
        "anthropic" => v
            .get("content")?
            .as_array()?
            .iter()
            .filter(|c| c.get("type").and_then(Value::as_str) == Some("text"))
            .filter_map(|c| c.get("text").and_then(Value::as_str))
            .collect::<Vec<_>>()
            .join("\n"),
        "server" => v.get("text")?.as_str()?.to_string(),
        _ => v
            .get("choices")?
            .get(0)?
            .get("message")?
            .get("content")?
            .as_str()?
            .to_string(),
    };
    let s = s.trim().to_string();
    (!s.is_empty()).then_some(s)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fake::Fake;

    #[test]
    fn online_ones_start_off_and_order_moves() {
        let t = tempfile::tempdir().unwrap();
        let f = Fake::new(t.path().to_path_buf());
        let mut k = Kept::open(&f).unwrap();
        assert!(is_on(&k, ids::ID_PHONE));
        assert!(!is_on(&k, ids::ID_PLANTNET));
        assert_eq!(on_count(&k, &f, "identify"), "1 on");
        assert_eq!(on_count(&k, &f, "weather"), "Off");
        move_source(&mut k, &f, "identify", ids::ID_INAT, Move::Top).unwrap();
        assert_eq!(in_area(&k, &f, "identify")[0].id, ids::ID_INAT);
        let s = add(
            &mut k,
            &f,
            Source {
                id: String::new(),
                area: "weather".into(),
                name: "Mine".into(),
                about: String::new(),
                built_in: false,
                kind: KIND_OPENMETEO.into(),
                url: " https://wx.home ".into(),
                key: String::new(),
            },
        )
        .unwrap();
        assert!(s.id.starts_with("my-"));
        assert_eq!(weather_server(&k, &f), "https://wx.home");
        assert!(weather_on(&k, &f));
        // never in the settings: only "on_<id>"
        assert!(!k
            .state
            .settings
            .values()
            .any(|v| v.to_string().contains("wx.home")));
        remove(&mut k, &f, &s.id).unwrap();
        assert!(!weather_on(&k, &f));
        set_plantnet_key(&mut k, &f, " 2b10x ").unwrap();
        assert_eq!(plantnet_key(&f), "2b10x");
        assert!(is_on(&k, ids::DX_PLANTNET));
    }

    #[test]
    fn ai_requests_and_answers() {
        let a = Ai {
            on: true,
            kind: "anthropic".into(),
            url: String::new(),
            key: "k".into(),
            model: "m".into(),
        };
        assert!(a.ready());
        let (url, h, body) = ai_request(&a, "hi", Some("QUJD")).unwrap();
        assert_eq!(url, "https://api.anthropic.com/v1/messages");
        assert_eq!(h[0], ("x-api-key", "k".into()));
        assert!(body.contains("\"media_type\":\"image/jpeg\""));
        assert_eq!(
            ai_answer(
                "anthropic",
                r#"{"content":[{"type":"text","text":" ready "}]}"#
            )
            .as_deref(),
            Some("ready")
        );
        assert_eq!(
            ai_answer("openai", r#"{"choices":[{"message":{"content":"ok"}}]}"#).as_deref(),
            Some("ok")
        );
        let o = Ai {
            kind: "openai".into(),
            url: "http://192.168.1.2:11434/v1/".into(),
            ..a
        };
        assert_eq!(
            ai_request(&o, "x", None).unwrap().0,
            "http://192.168.1.2:11434/v1/chat/completions"
        );
    }
}
