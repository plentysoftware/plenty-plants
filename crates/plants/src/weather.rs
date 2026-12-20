//! Each home's weather, as 0.20.4's `Weather.kt` reads Open-Meteo: the forecast's JSON (kept per home id with the
//! moment it came, `_at`, in `plenty_plants_weather`, taken over as it is), the days around today, the rain fallen
//! yesterday and due today, today's top, the hottest of the last three days (Diagnose), the town search, and plain
//! words for the weather codes. Only the home's position is sent; the request is built here, sent by the app.

use jiff::civil::Date;
use serde_json::Value;

use crate::care;
use crate::json::{self, Obj};
use crate::model::Home;

/// Open-Meteo's forecast server (people can name their own).
pub const SERVER: &str = "https://api.open-meteo.com";
/// Open-Meteo's town search.
pub const GEO: &str = "https://geocoding-api.open-meteo.com";
/// A report is kept an hour before it's asked for again.
pub const HOUR: i64 = 3_600_000;

/// One day of the forecast (or the two days just gone).
#[derive(Debug, Clone, PartialEq)]
pub struct Day {
    /// `YYYY-MM-DD`, the home's own day.
    pub date: String,
    /// Top, °C.
    pub max: f64,
    /// Bottom, °C.
    pub min: f64,
    /// Rain, mm.
    pub rain: f64,
    /// The chance of rain, %.
    pub rain_chance: i64,
    /// The WMO weather code.
    pub code: i64,
}

/// A home's weather.
#[derive(Debug, Clone, PartialEq)]
pub struct Report {
    /// When it came (ms).
    pub at: i64,
    /// The temperature now, °C.
    pub now: f64,
    /// Humidity now, %.
    pub humidity: i64,
    /// The weather code now.
    pub code: i64,
    /// Two days back to two days on.
    pub days: Vec<Day>,
}

/// The forecast's address for a home (two days back, three on, the home's own time zone).
pub fn forecast_url(server: &str, lat: f64, lon: f64) -> String {
    let base = if server.trim().is_empty() {
        SERVER
    } else {
        server.trim()
    };
    format!(
        "{}/v1/forecast?latitude={lat}&longitude={lon}&current=temperature_2m,relative_humidity_2m,weather_code\
         &daily=temperature_2m_max,temperature_2m_min,precipitation_sum,precipitation_probability_max,weather_code\
         &past_days=2&forecast_days=3&timezone=auto",
        base.trim_end_matches('/')
    )
}

/// The answer kept with the moment it came (`_at`), as 0.20.4 kept it.
pub fn stamp(text: &str, at: i64) -> Option<String> {
    let mut o = json::object(text)?;
    o.insert("_at".into(), Value::from(at));
    Some(Value::Object(o).to_string())
}

/// Reads a kept (or fresh) answer. None when it isn't one, or has no days.
pub fn parse(text: &str) -> Option<Report> {
    let o = json::object(text)?;
    let cur = json::obj(&o, "current");
    let d = json::obj(&o, "daily");
    let col = |name: &str| -> &[Value] { d.map(|d| json::list(d, name)).unwrap_or(&[]) };
    let num =
        |name: &str, i: usize| -> f64 { col(name).get(i).and_then(Value::as_f64).unwrap_or(0.0) };
    let days: Vec<Day> = col("time")
        .iter()
        .enumerate()
        .map(|(i, t)| Day {
            date: t.as_str().unwrap_or("").to_string(),
            max: num("temperature_2m_max", i),
            min: num("temperature_2m_min", i),
            rain: num("precipitation_sum", i),
            rain_chance: num("precipitation_probability_max", i) as i64,
            code: num("weather_code", i) as i64,
        })
        .collect();
    if days.is_empty() {
        return None;
    }
    let c = |k: &str| cur.and_then(|c| c.get(k)).and_then(Value::as_f64);
    Some(Report {
        at: json::long(&o, "_at"),
        now: c("temperature_2m").unwrap_or(0.0),
        humidity: c("relative_humidity_2m").unwrap_or(0.0) as i64,
        code: c("weather_code").unwrap_or(0.0) as i64,
        days,
    })
}

impl Report {
    /// The day `offset` days from `today` (the phone's day).
    pub fn day(&self, today: Date, offset: i64) -> Option<&Day> {
        let key = today
            .checked_add(jiff::Span::new().days(offset))
            .ok()?
            .to_string();
        self.days.iter().find(|d| d.date == key)
    }

    /// Whether it's fresh enough not to ask again (an hour, and it knows today).
    pub fn fresh(&self, now: i64, today: Date) -> bool {
        now - self.at < HOUR && self.day(today, 0).is_some()
    }

    /// What the care schedule needs: today's top, rain today and yesterday.
    pub fn for_care(&self, today: Date) -> care::Report {
        care::Report {
            max_today: self.day(today, 0).map_or(self.now, |d| d.max),
            rain_today: self.day(today, 0).map_or(0.0, |d| d.rain),
            rain_yesterday: self.day(today, -1).map_or(0.0, |d| d.rain),
        }
    }

    /// What Diagnose needs: the hottest of the last three days, the coldest night, the week's rain.
    pub fn recent(&self, today: Date) -> Recent {
        let three: Vec<&Day> = [-2, -1, 0]
            .iter()
            .filter_map(|o| self.day(today, *o))
            .collect();
        Recent {
            max: three
                .iter()
                .map(|d| d.max)
                .fold(None, |m: Option<f64>, x| Some(m.map_or(x, |m| m.max(x))))
                .unwrap_or(self.now),
            min: self
                .days
                .iter()
                .map(|d| d.min)
                .fold(None, |m: Option<f64>, x| Some(m.map_or(x, |m| m.min(x)))),
            rain: self.days.iter().map(|d| d.rain).sum(),
        }
    }
}

/// The recent weather, as Diagnose weighs it.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Recent {
    /// The hottest of the last three days, °C.
    pub max: f64,
    /// The coldest night in the report, °C (None: no days).
    pub min: Option<f64>,
    /// Rain over the report's days, mm.
    pub rain: f64,
}

/// Plain words for a WMO weather code ("storms", "light rain"), as 0.20.4's.
pub fn words(code: i64) -> &'static str {
    match code {
        0 => "clear",
        1 | 2 => "partly cloudy",
        45 | 48 => "fog",
        51 | 53 | 55 | 56 | 57 => "drizzle",
        61 | 63 | 66 | 80 | 81 => "rain",
        65 | 67 | 82 => "heavy rain",
        71 | 73 | 75 | 77 | 85 | 86 => "snow",
        95 | 96 | 99 => "storms",
        _ => "cloudy",
    }
}

/// Today's weather card's second line, as 0.20.4 chose it: a rain skip, a hot day, rain due, or the humidity.
pub fn card_line(
    r: &Report,
    today: Date,
    outdoor_plants: bool,
    settings: &care::Settings,
    metric: bool,
) -> String {
    let c = r.for_care(today);
    let skip = f64::from(settings.rain_skip_mm);
    if outdoor_plants && (c.rain_today >= skip || c.rain_yesterday >= skip) {
        format!(
            "Outdoor plants skip watering: {} of rain",
            crate::units::rain(c.rain_today.max(c.rain_yesterday), metric)
        )
    } else if outdoor_plants && c.max_today >= f64::from(settings.hot_day) {
        "Hot day: outdoor plants are watered a day early".into()
    } else if c.rain_today >= 1.0 {
        format!(
            "Rain due today: {}",
            crate::units::rain(c.rain_today, metric)
        )
    } else {
        format!("Humidity {}%", r.humidity)
    }
}

/// Today's weather card's first line ("26° and drizzle · top of 32°").
pub fn card_title(r: &Report, today: Date, fahrenheit: bool) -> String {
    let day = r.day(today, 0);
    format!(
        "{}° and {} · top of {}°",
        crate::units::deg(r.now, fahrenheit),
        words(day.map_or(r.code, |d| d.code)),
        crate::units::deg(day.map_or(r.now, |d| d.max), fahrenheit)
    )
}

/// A town from the search.
#[derive(Debug, Clone, PartialEq)]
pub struct Place {
    /// The town.
    pub name: String,
    /// Its state or region.
    pub region: String,
    /// Its country.
    pub country: String,
    /// Latitude.
    pub lat: f64,
    /// Longitude.
    pub lon: f64,
}

impl Place {
    /// "Canberra, Australian Capital Territory".
    pub fn label(&self) -> String {
        [self.name.as_str(), self.region.as_str()]
            .iter()
            .filter(|s| !s.trim().is_empty())
            .copied()
            .collect::<Vec<_>>()
            .join(", ")
    }

    /// Sets a home's town, its position and (the first time, or when asked) the climate it guesses.
    pub fn apply_to(&self, h: &mut Home) {
        h.place = self.label();
        h.lat = self.lat;
        h.lon = self.lon;
        h.climate = crate::model::Climate::guess(self.lat).key().to_string();
    }
}

/// The town search's address (None when fewer than two letters were typed).
pub fn search_url(q: &str) -> Option<String> {
    let q = q.trim();
    if q.chars().count() < 2 {
        return None;
    }
    Some(format!(
        "{GEO}/v1/search?name={}&count=10&language=en&format=json",
        crate::identify::form_encode(q)
    ))
}

/// The town search's answer.
pub fn read_search(text: &str) -> Vec<Place> {
    let Some(o) = json::object(text) else {
        return Vec::new();
    };
    json::objects(&o, "results")
        .map(|p: &Obj| Place {
            name: json::text(p, "name"),
            region: json::text(p, "admin1"),
            country: json::text(p, "country"),
            lat: json::double_or(p, "latitude", 0.0),
            lon: json::double_or(p, "longitude", 0.0),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const ANSWER: &str = r#"{"current":{"temperature_2m":26.4,"relative_humidity_2m":71,"weather_code":51},
      "daily":{"time":["2026-12-13","2026-12-14","2026-12-15","2026-12-16","2026-12-17"],
      "temperature_2m_max":[31,34.2,32.1,30,29],"temperature_2m_min":[22,23,9.5,21,20],
      "precipitation_sum":[0,7.2,1.4,12,0],"precipitation_probability_max":[0,80,40,90,10],
      "weather_code":[1,61,51,63,2]}}"#;

    fn today() -> Date {
        Date::constant(2026, 12, 15)
    }

    #[test]
    fn reads_open_meteo_and_its_days() {
        let r = parse(&stamp(ANSWER, 1000).unwrap()).unwrap();
        assert_eq!(r.at, 1000);
        assert_eq!(r.humidity, 71);
        let c = r.for_care(today());
        assert_eq!(c.max_today, 32.1);
        assert_eq!(c.rain_today, 1.4);
        assert_eq!(c.rain_yesterday, 7.2);
        let rec = r.recent(today());
        assert_eq!(rec.max, 34.2);
        assert_eq!(rec.min, Some(9.5));
        assert!((rec.rain - 20.6).abs() < 1e-9);
        assert!(r.fresh(1000 + HOUR - 1, today()));
        assert!(!r.fresh(1000 + HOUR, today()));
        assert!(parse("{}").is_none());
    }

    #[test]
    fn the_card_says_what_matters_most() {
        let r = parse(ANSWER).unwrap();
        let s = care::Settings::default();
        assert_eq!(
            card_title(&r, today(), false),
            "26° and drizzle · top of 32°"
        );
        assert_eq!(
            card_line(&r, today(), true, &s, true),
            "Outdoor plants skip watering: 7 mm of rain"
        );
        assert_eq!(
            card_line(&r, today(), false, &s, true),
            "Rain due today: 1 mm"
        );
        assert_eq!(words(95), "storms");
        assert_eq!(words(4), "cloudy");
    }

    #[test]
    fn town_search() {
        assert!(search_url("a").is_none());
        assert_eq!(
            search_url(" Canberra ").unwrap(),
            "https://geocoding-api.open-meteo.com/v1/search?name=Canberra&count=10&language=en&format=json"
        );
        let p = read_search(
            r#"{"results":[{"name":"Canberra","admin1":"Australian Capital Territory","country":"Australia","latitude":-35.23,"longitude":149.2}]}"#,
        );
        assert_eq!(p[0].label(), "Canberra, Australian Capital Territory");
        let mut h = Home::new("h", "Home", 0);
        p[0].apply_to(&mut h);
        assert_eq!(h.climate, "temperate");
        assert!(h.has_place());
    }
}
