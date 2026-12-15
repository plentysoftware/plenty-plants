//! What comes from outside, only when the person turned it on (handover §3, §8): each home's weather from Open-Meteo
//! (or their own server), kept an hour; the town search; the soil sensors from Home Assistant through Plenty
//! Connect, kept 15 minutes; a plant's Wikipedia summary and GBIF's family. Never on the screen's thread.

use plants::weather::{self, Place};
use serde_json::Value;

use crate::connect::Server;
use crate::keep::Kept;
use crate::phone::{today, Phone};
use crate::{net, sources};

/// Sensors are kept 15 minutes.
pub const SENSORS_FRESH: i64 = 15 * 60_000;

/// One soil sensor.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sensor {
    /// Home Assistant's entity id.
    pub entity: String,
    /// Its name.
    pub name: String,
    /// Moisture, %.
    pub value: i32,
}

/// The sensors as last fetched (0.20.4's `last` JSON: `{"sensors":[…]}`).
pub fn sensors(k: &Kept) -> Vec<Sensor> {
    let Some(o) = plants::json::object(&k.state.sensors) else {
        return Vec::new();
    };
    plants::json::objects(&o, "sensors")
        .map(|s| {
            let entity = plants::json::text(s, "entity");
            let name = plants::json::text(s, "name");
            Sensor {
                name: if name.is_empty() {
                    entity.clone()
                } else {
                    name
                },
                entity,
                value: plants::json::double_or(s, "value", 0.0) as i32,
            }
        })
        .collect()
}

/// When the sensors were last fetched.
fn sensors_at(k: &Kept) -> i64 {
    plants::json::object(&k.state.sensors)
        .map(|o| plants::json::long(&o, "_at"))
        .unwrap_or(0)
}

/// Fetches the household's soil sensors through Plenty Connect (when stale, or `force`). The problem in words, if any.
pub fn fetch_sensors(
    k: &mut Kept,
    phone: &dyn Phone,
    server: &dyn Server,
    force: bool,
) -> Option<String> {
    if !force && phone.now() - sensors_at(k) < SENSORS_FRESH {
        return None;
    }
    match server.call("GET", "/api/v1/plants/sensors", None) {
        Ok(mut v) => {
            if let Some(o) = v.as_object_mut() {
                o.insert("_at".into(), Value::from(phone.now()));
            }
            k.state.sensors = v.to_string();
            let _ = k.save_state();
            sensors(k)
                .is_empty()
                .then(|| "Your server has no soil sensors from Home Assistant.".to_string())
        }
        Err(e) if e.starts_with("unknown") || e.contains("not found") => Some(
            "Your Plenty Connect server needs an update before it can show soil sensors.".into(),
        ),
        Err(e) if e.contains("ha-access") => {
            Some("Your server can't reach Home Assistant. Check its token on the server.".into())
        }
        Err(_) => Some("Couldn't reach your Plenty Connect server.".into()),
    }
}

/// Fetches each home's weather that's over an hour old (only when the weather is on and the home has a town).
/// Returns whether any changed.
pub fn fetch_weather(k: &mut Kept, phone: &dyn Phone, force: bool) -> bool {
    if !sources::weather_on(k, phone) {
        return false;
    }
    let Some(http) = phone.http() else {
        return false;
    };
    let server = sources::weather_server(k, phone);
    let day = today(phone);
    let mut any = false;
    let homes: Vec<(String, f64, f64)> = k
        .homes
        .iter()
        .filter(|h| h.has_place())
        .map(|h| (h.id.clone(), h.lat, h.lon))
        .collect();
    for (id, lat, lon) in homes {
        let fresh = k
            .state
            .weather
            .get(&id)
            .and_then(|s| weather::parse(s))
            .is_some_and(|r| r.fresh(phone.now(), day));
        if fresh && !force {
            continue;
        }
        let url = weather::forecast_url(&server, lat, lon);
        if let Ok(text) = net::get_text(&http, &url) {
            if let Some(kept) =
                weather::stamp(&text, phone.now()).filter(|s| weather::parse(s).is_some())
            {
                k.state.weather.insert(id, kept);
                any = true;
            }
        }
    }
    if any {
        let _ = k.save_state();
    }
    any
}

/// Towns matching what was typed (Open-Meteo's town search).
pub fn search_towns(phone: &dyn Phone, q: &str) -> Result<Vec<Place>, String> {
    let Some(url) = weather::search_url(q) else {
        return Ok(Vec::new());
    };
    let http = phone.http().ok_or("No connection.")?;
    net::get_text(&http, &url).map(|t| weather::read_search(&t))
}

/// A plant's summary from Wikipedia (when it's on): (summary, the page's address).
pub fn wikipedia(phone: &dyn Phone, name: &str) -> Option<(String, String)> {
    let http = phone.http()?;
    let title = name.trim().replace(' ', "_");
    if title.is_empty() {
        return None;
    }
    let url = format!(
        "https://en.wikipedia.org/api/rest_v1/page/summary/{}",
        plants::labels::uri_encode(&title)
    );
    let text = net::get_text(&http, &url).ok()?;
    let o = plants::json::object(&text)?;
    let extract = plants::json::text(&o, "extract");
    let page = plants::json::obj(&o, "content_urls")
        .and_then(|c| plants::json::obj(c, "mobile"))
        .map(|m| plants::json::text(m, "page"))
        .unwrap_or_default();
    (!extract.is_empty()).then_some((extract, page))
}

/// A plant's family and accepted name from GBIF (when it's on).
pub fn gbif(phone: &dyn Phone, scientific: &str) -> Option<(String, String)> {
    let http = phone.http()?;
    if scientific.trim().is_empty() {
        return None;
    }
    let url = format!(
        "https://api.gbif.org/v1/species/match?name={}",
        plants::identify::form_encode(scientific.trim())
    );
    let text = net::get_text(&http, &url).ok()?;
    let o = plants::json::object(&text)?;
    let family = plants::json::text(&o, "family");
    let name = plants::json::text(&o, "canonicalName");
    (!family.is_empty() || !name.is_empty()).then_some((family, name))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fake::Fake;
    use serde_json::json;

    struct Sensors;
    impl Server for Sensors {
        fn call(&self, _m: &str, _p: &str, _b: Option<&Value>) -> Result<Value, String> {
            Ok(
                json!({"sensors": [{"entity": "sensor.fern_moisture", "name": "Fern", "value": 18.6}]}),
            )
        }
        fn upload(&self, _b: &[u8], _m: &str) -> Result<String, String> {
            Err(String::new())
        }
        fn download(&self, _p: &str) -> Result<Vec<u8>, String> {
            Err(String::new())
        }
        fn person(&self) -> Option<String> {
            None
        }
    }

    #[test]
    fn soil_sensors_through_plenty_connect() {
        let t = tempfile::tempdir().unwrap();
        let f = Fake::new(t.path().to_path_buf());
        let mut k = Kept::open(&f).unwrap();
        assert!(fetch_sensors(&mut k, &f, &Sensors, false).is_none());
        let s = sensors(&k);
        assert_eq!(
            (s[0].entity.as_str(), s[0].value),
            ("sensor.fern_moisture", 18)
        );
        // kept 15 minutes
        assert!(fetch_sensors(&mut k, &f, &Sensors, false).is_none());
        assert!(
            !fetch_weather(&mut k, &f, true),
            "the weather is off to start with"
        );
    }
}
