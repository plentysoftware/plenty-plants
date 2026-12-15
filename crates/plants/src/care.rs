//! When each plant needs what (0.20.4's `Care.kt`, handover §8). A plant's own numbers are its warm-season schedule;
//! Follow the seasons stretches watering in the cool (or the tropics' dry) season by its library entry (or half again)
//! and stops feeding outside the growing season; Follow the weather skips an outdoor plant's watering when rain
//! yesterday or due today reaches the setting, and brings it a day early on a hot day; a soil sensor decides watering
//! on its own. Snooze moves one task; Skip this time moves it on without doing it; Away mode pauses the reminder
//! (not the schedule). The rewrite adds the progress update reminder (key `progress`), scheduled like the rest.

use std::collections::HashMap;

use jiff::tz::TimeZone;

use crate::dates::{self, DAY};
use crate::library::Library;
use crate::model::{kind, Climate, Home, LogEntry, Plant, Task, MAX_LOG};
use crate::units;

/// The schedule's settings (Settings › Plants and care, and Away mode).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Settings {
    /// Follow the seasons (`seasons`, on).
    pub seasons: bool,
    /// Follow the weather (`weather_care`, on).
    pub weather: bool,
    /// Rain that counts as a watering, mm (`rain_skip_mm`, 6).
    pub rain_skip_mm: i32,
    /// A hot day, °C (`hot_day`, 33).
    pub hot_day: i32,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            seasons: true,
            weather: true,
            rain_skip_mm: 6,
            hot_day: 33,
        }
    }
}

/// A home's weather today, when the app has it (Open-Meteo, turned on).
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Report {
    /// Today's top, °C.
    pub max_today: f64,
    /// Rain due today, mm.
    pub rain_today: f64,
    /// Rain fallen yesterday, mm.
    pub rain_yesterday: f64,
}

/// What the app knows from outside: weather per home id, soil readings (%) per sensor.
#[derive(Debug, Clone, Default)]
pub struct Extra {
    /// Weather per home id.
    pub weather: HashMap<String, Report>,
    /// Soil moisture per sensor entity id.
    pub soil: HashMap<String, i32>,
}

/// How to show numbers in the reasons.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Shown {
    /// °F.
    pub fahrenheit: bool,
    /// Not metric (rain in inches).
    pub imperial: bool,
}

/// Whether it's the warm season at a home: October to March in the south (a home with no town counts as south,
/// as 0.20.4), April to September in the north.
pub fn is_warm_season(home: Option<&Home>, month: i8) -> bool {
    // a home with no town yet counts as south (0.20.4 read its 0° as north)
    let south = home.filter(|h| h.has_place()).map_or(-27.0, |h| h.lat) < 0.0;
    let summerish = (4..=9).contains(&month);
    if south {
        !summerish
    } else {
        summerish
    }
}

/// Days between this kind of care right now at this home (0: not now).
pub fn interval(
    p: &Plant,
    t: Task,
    home: Option<&Home>,
    lib: &Library,
    s: &Settings,
    month: i8,
) -> i32 {
    let base = p.every(t);
    if base <= 0 {
        return 0;
    }
    if !s.seasons {
        return base;
    }
    let warm = is_warm_season(home, month);
    let climate = Climate::of(home.map(|h| h.climate.as_str()).unwrap_or(""));
    let e = lib.get(&p.care_key);
    let times = |k: f64| ((f64::from(base) * k) as i32).max(1);
    match t {
        Task::Water => {
            if warm {
                times(match climate {
                    Climate::Arid => 0.85,
                    Climate::Cool => 1.1,
                    _ => 1.0,
                })
            } else {
                if e.is_some_and(|e| e.water_cool == 0) {
                    return 0;
                }
                let ratio = match e {
                    Some(e) if e.water_warm > 0 => {
                        f64::from(e.water_cool) / f64::from(e.water_warm)
                    }
                    _ => 1.5,
                };
                // the tropics' dry season is still warm: watering slows less
                times(if climate == Climate::Tropical {
                    ratio.min(1.3)
                } else {
                    ratio
                })
            }
        }
        Task::Fertilise => {
            if warm || climate == Climate::Tropical {
                base
            } else {
                0
            }
        }
        Task::Mist => {
            if warm {
                base
            } else {
                (f64::from(base) * 1.5) as i32
            }
        }
        _ => base,
    }
}

/// One task due today (or late).
#[derive(Debug, Clone, PartialEq)]
pub struct Due {
    /// The plant's id.
    pub plant_id: String,
    /// Its name (for sorting and the reminder).
    pub plant_name: String,
    /// The task.
    pub task: Task,
    /// Days late (0: due today).
    pub late: i64,
    /// Why it's shown the way it is ("Rain due, 14 mm", "Hot day, 36°", "Soil 18%"), or "".
    pub note: String,
    /// Rain means it isn't needed today: shown, not counted.
    pub skipped: bool,
}

/// Everything the schedule needs to know at once.
#[derive(Debug, Clone, Copy)]
pub struct Now<'a> {
    /// The time now (ms).
    pub at: i64,
    /// The phone's time zone.
    pub tz: &'a TimeZone,
    /// The care library.
    pub lib: &'a Library,
    /// The schedule's settings.
    pub settings: &'a Settings,
    /// How numbers are shown.
    pub shown: Shown,
}

/// What's due today (or overdue) across `plants`, with the reasons, in Today's order: counted ones first, the
/// latest first, then by task, then by name.
pub fn due(plants: &[Plant], homes: &[Home], extra: &Extra, now: &Now) -> Vec<Due> {
    let month = dates::month(now.at, now.tz);
    let end_today = dates::end_of_day(now.at, now.tz);
    let mut out = Vec::new();
    for p in plants.iter().filter(|p| p.is_growing()) {
        let home = homes.iter().find(|h| h.id == p.home_id);
        let spot = home.and_then(|h| h.spot(&p.spot_id));
        for t in Task::ALL {
            let mut d = Due {
                plant_id: p.id.clone(),
                plant_name: p.name.clone(),
                task: t,
                late: 0,
                note: String::new(),
                skipped: false,
            };
            if t == Task::Check {
                if p.check_at >= 1 && p.check_at <= end_today {
                    d.late = dates::days(p.check_at, now.at, now.tz).max(0);
                    d.note = p.check_why.clone();
                    out.push(d);
                }
                continue;
            }
            if p.snoozed(t) > now.at {
                continue;
            }
            let every = interval(p, t, home, now.lib, now.settings, month);
            if every <= 0 {
                continue;
            }
            let last = if p.last(t) > 0 { p.last(t) } else { p.created };
            let mut due_in = i64::from(every) - dates::days(last, now.at, now.tz);
            if t == Task::Water {
                match extra.soil.get(&p.sensor).filter(|_| !p.sensor.is_empty()) {
                    Some(reading) => {
                        // the sensor decides
                        due_in = if *reading < p.dry_below { 0 } else { 99 };
                        d.note = format!("Soil {reading}%");
                    }
                    None => {
                        let wx = home.and_then(|h| extra.weather.get(&h.id));
                        let outside = spot.is_some_and(|s| s.outdoors);
                        if let (Some(wx), true, true) = (wx, outside, now.settings.weather) {
                            let hot_words = || {
                                format!(
                                    "Hot day, {}°",
                                    units::deg(wx.max_today, now.shown.fahrenheit)
                                )
                            };
                            let hot = wx.max_today >= f64::from(now.settings.hot_day);
                            if hot && due_in == 1 {
                                due_in = 0;
                                d.note = hot_words();
                            }
                            if due_in <= 0 {
                                let rain = wx.rain_today.max(wx.rain_yesterday);
                                if rain >= f64::from(now.settings.rain_skip_mm) {
                                    d.skipped = true;
                                    d.note = if wx.rain_today >= wx.rain_yesterday {
                                        format!(
                                            "Rain due, {}",
                                            units::rain(wx.rain_today, !now.shown.imperial)
                                        )
                                    } else {
                                        format!(
                                            "Rained {}",
                                            units::rain(wx.rain_yesterday, !now.shown.imperial)
                                        )
                                    };
                                } else if hot && d.note.is_empty() {
                                    d.note = hot_words();
                                }
                            }
                        }
                    }
                }
            }
            if due_in <= 0 {
                d.late = -due_in;
                out.push(d);
            }
        }
    }
    out.sort_by(|a, b| {
        a.skipped
            .cmp(&b.skipped)
            .then(b.late.cmp(&a.late))
            .then(a.task.cmp(&b.task))
            .then(
                a.plant_name
                    .to_lowercase()
                    .cmp(&b.plant_name.to_lowercase()),
            )
    });
    out
}

/// Days until a task is next due for the plant's page (negative: late), or None when it's off right now.
pub fn next_in(p: &Plant, t: Task, home: Option<&Home>, now: &Now) -> Option<i64> {
    let every = interval(
        p,
        t,
        home,
        now.lib,
        now.settings,
        dates::month(now.at, now.tz),
    );
    if every <= 0 {
        return None;
    }
    let last = if p.last(t) > 0 { p.last(t) } else { p.created };
    Some(i64::from(every) - dates::days(last, now.at, now.tz))
}

/// What was done today, newest first (for "Done today" and "by Sarah"): (plant id, entry).
pub fn done_today<'a>(
    plants: &'a [Plant],
    now: i64,
    tz: &TimeZone,
) -> Vec<(&'a str, &'a LogEntry)> {
    let start = dates::start_of_day(now, tz);
    let mut out: Vec<(&str, &LogEntry)> = plants
        .iter()
        .flat_map(|p| {
            p.log
                .iter()
                .filter(move |e| e.at >= start && Task::of(&e.kind).is_some())
                .map(move |e| (p.id.as_str(), e))
        })
        .collect();
    out.sort_by_key(|(_, e)| std::cmp::Reverse(e.at));
    out
}

/// Marks a plant changed now (and, if it's on Plenty Connect, waiting to go up), as 0.20.4's `save`.
pub fn touch(p: &mut Plant, now: i64) {
    p.changed = now;
    p.remote.dirty = !p.remote.remote.is_empty() || p.remote.dirty;
}

/// Adds to a plant's journal (newest last, the newest [`MAX_LOG`] kept) and, for a kind of care, moves its schedule
/// on (its snooze goes; a follow-up checked is cleared). The plant is touched.
pub fn log_care(p: &mut Plant, task: Option<Task>, entry: LogEntry, now: i64) {
    let at = entry.at;
    p.log.push(entry);
    if p.log.len() > MAX_LOG {
        let cut = p.log.len() - MAX_LOG;
        p.log.drain(..cut);
    }
    if let Some(t) = task {
        p.set_last(t, at);
        p.clear_snooze(t);
        if t == Task::Check {
            p.check_at = 0;
            p.check_why.clear();
        }
    }
    touch(p, now);
}

/// Done: the task logged as done by `by` ("" you) now.
pub fn done(p: &mut Plant, t: Task, id: &str, by: &str, now: i64) {
    log_care(p, Some(t), LogEntry::new(id, t.key(), now, by, ""), now);
}

/// Skip this time: moved on without doing it (logged "Skipped", with the task's name).
pub fn skip(p: &mut Plant, t: Task, id: &str, by: &str, now: i64) {
    log_care(
        p,
        Some(t),
        LogEntry::new(id, kind::SKIPPED, now, by, t.name()),
        now,
    );
}

/// The snooze choices, in days (For a day, For 2 days, For 3 days, For 7 days).
pub const SNOOZE_DAYS: [i64; 4] = [1, 2, 3, 7];

/// Snooze: put off until an hour into the day `days` from today.
pub fn snooze(p: &mut Plant, t: Task, days: i64, now: i64, tz: &TimeZone) {
    let until = dates::start_of_day(now, tz) + days * DAY + 3_600_000;
    p.set_snoozed(t, until);
    touch(p, now);
}

/// Whether reminders are paused (Away mode until a time still to come).
pub fn away(away_until: i64, now: i64) -> bool {
    away_until > now
}

/// The daily reminder's words: the title ("3 plants need care today") and a line per task ("Water: Basil, Fern"),
/// from what's due and counted. None when nothing is.
pub fn reminder(due: &[Due]) -> Option<(String, Vec<String>)> {
    let counted: Vec<&Due> = due.iter().filter(|d| !d.skipped).collect();
    if counted.is_empty() {
        return None;
    }
    let mut ids: Vec<&str> = counted.iter().map(|d| d.plant_id.as_str()).collect();
    ids.sort_unstable();
    ids.dedup();
    let n = ids.len();
    let title = if n == 1 {
        "1 plant needs care today".to_string()
    } else {
        format!("{n} plants need care today")
    };
    let mut lines = Vec::new();
    let mut tasks: Vec<Task> = counted.iter().map(|d| d.task).collect();
    // in the order each task first appears, as 0.20.4's groupBy
    let mut seen = Vec::new();
    tasks.retain(|t| {
        if seen.contains(t) {
            false
        } else {
            seen.push(*t);
            true
        }
    });
    for t in tasks {
        let names: Vec<&str> = counted
            .iter()
            .filter(|d| d.task == t)
            .map(|d| d.plant_name.as_str())
            .collect();
        lines.push(format!("{}: {}", t.name(), names.join(", ")));
    }
    Some((title, lines))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Spot;

    fn tz() -> TimeZone {
        TimeZone::get("Australia/Brisbane").unwrap()
    }

    /// Noon on a day in 2026, Brisbane time.
    fn noon(month: i8, day: i8) -> i64 {
        jiff::civil::date(2026, month, day)
            .at(12, 0, 0, 0)
            .to_zoned(tz())
            .unwrap()
            .timestamp()
            .as_millisecond()
    }

    fn home(climate: Climate, lat: f64) -> Home {
        let mut h = Home::new("h", "Home", 0);
        h.climate = climate.key().into();
        h.lat = lat;
        h.lon = 146.0;
        let mut out = Spot::new("out", "Garden");
        out.outdoors = true;
        h.spots = vec![Spot::new("in", "Lounge"), out];
        h
    }

    fn plant(water: i32, last_days_ago: i64, at: i64) -> Plant {
        let mut p = Plant::new("p", "Basil", 0);
        p.home_id = "h".into();
        p.spot_id = "out".into();
        p.set_every(Task::Water, water);
        p.set_last(Task::Water, at - last_days_ago * DAY);
        p.created = at - 100 * DAY;
        p
    }

    fn now<'a>(at: i64, tz: &'a TimeZone, lib: &'a Library, s: &'a Settings) -> Now<'a> {
        Now {
            at,
            tz,
            lib,
            settings: s,
            shown: Shown::default(),
        }
    }

    #[test]
    fn seasons_by_hemisphere() {
        let south = home(Climate::Temperate, -27.0);
        assert!(is_warm_season(Some(&south), 12));
        assert!(!is_warm_season(Some(&south), 7));
        let north = home(Climate::Temperate, 51.0);
        assert!(is_warm_season(Some(&north), 7));
        assert!(is_warm_season(None, 1));
    }

    #[test]
    fn watering_through_the_year() {
        let lib = Library::built_in();
        let s = Settings::default();
        let mut p = plant(7, 0, 0);
        // warm season: as set, arid a little sooner, cool a little later
        assert_eq!(
            interval(
                &p,
                Task::Water,
                Some(&home(Climate::Temperate, -27.0)),
                &lib,
                &s,
                1
            ),
            7
        );
        assert_eq!(
            interval(
                &p,
                Task::Water,
                Some(&home(Climate::Arid, -27.0)),
                &lib,
                &s,
                1
            ),
            5
        );
        assert_eq!(
            interval(
                &p,
                Task::Water,
                Some(&home(Climate::Cool, -27.0)),
                &lib,
                &s,
                1
            ),
            7
        );
        // cool season, no library entry: half again; the tropics' dry season at most 1.3 times
        assert_eq!(
            interval(
                &p,
                Task::Water,
                Some(&home(Climate::Temperate, -27.0)),
                &lib,
                &s,
                7
            ),
            10
        );
        assert_eq!(
            interval(
                &p,
                Task::Water,
                Some(&home(Climate::Tropical, -19.0)),
                &lib,
                &s,
                7
            ),
            9
        );
        // with its entry: monstera 7 warm, 12 cool
        p.care_key = "monstera".into();
        assert_eq!(
            interval(
                &p,
                Task::Water,
                Some(&home(Climate::Temperate, -27.0)),
                &lib,
                &s,
                7
            ),
            12
        );
        // caladium rests dry in the cool season
        p.care_key = "caladium".into();
        assert_eq!(
            interval(
                &p,
                Task::Water,
                Some(&home(Climate::Temperate, -27.0)),
                &lib,
                &s,
                7
            ),
            0
        );
        // seasons off: as set
        let off = Settings {
            seasons: false,
            ..s
        };
        assert_eq!(
            interval(
                &p,
                Task::Water,
                Some(&home(Climate::Temperate, -27.0)),
                &lib,
                &off,
                7
            ),
            7
        );
    }

    #[test]
    fn feeding_and_misting_through_the_year() {
        let lib = Library::built_in();
        let s = Settings::default();
        let mut p = plant(7, 0, 0);
        p.set_every(Task::Fertilise, 14);
        p.set_every(Task::Mist, 4);
        let temperate = home(Climate::Temperate, -27.0);
        assert_eq!(
            interval(&p, Task::Fertilise, Some(&temperate), &lib, &s, 1),
            14
        );
        assert_eq!(
            interval(&p, Task::Fertilise, Some(&temperate), &lib, &s, 7),
            0
        );
        assert_eq!(
            interval(
                &p,
                Task::Fertilise,
                Some(&home(Climate::Tropical, -19.0)),
                &lib,
                &s,
                7
            ),
            14
        );
        assert_eq!(interval(&p, Task::Mist, Some(&temperate), &lib, &s, 7), 6);
        assert_eq!(interval(&p, Task::Rotate, Some(&temperate), &lib, &s, 7), 0);
    }

    #[test]
    fn due_late_and_in_order() {
        let lib = Library::built_in();
        let s = Settings::default();
        let tz = tz();
        let at = noon(1, 10);
        let mut a = plant(7, 9, at); // 2 days late
        a.id = "a".into();
        a.name = "Zebra".into();
        a.spot_id = "in".into();
        let mut b = plant(3, 3, at); // due today
        b.id = "b".into();
        b.name = "aloe".into();
        b.spot_id = "in".into();
        let mut c = plant(7, 2, at); // not yet
        c.id = "c".into();
        c.spot_id = "in".into();
        let homes = vec![home(Climate::Temperate, -27.0)];
        let d = due(
            &[a, b, c],
            &homes,
            &Extra::default(),
            &now(at, &tz, &lib, &s),
        );
        assert_eq!(d.len(), 2);
        assert_eq!((d[0].plant_id.as_str(), d[0].late), ("a", 2));
        assert_eq!((d[1].plant_id.as_str(), d[1].late), ("b", 0));
    }

    #[test]
    fn rain_skips_an_outdoor_watering() {
        let lib = Library::built_in();
        let s = Settings::default();
        let tz = tz();
        let at = noon(1, 10);
        let p = plant(3, 3, at);
        let homes = vec![home(Climate::Temperate, -27.0)];
        let mut extra = Extra::default();
        extra.weather.insert(
            "h".into(),
            Report {
                max_today: 25.0,
                rain_today: 14.0,
                rain_yesterday: 2.0,
            },
        );
        let d = due(
            std::slice::from_ref(&p),
            &homes,
            &extra,
            &now(at, &tz, &lib, &s),
        );
        assert!(d[0].skipped);
        assert_eq!(d[0].note, "Rain due, 14 mm");
        extra.weather.insert(
            "h".into(),
            Report {
                max_today: 25.0,
                rain_today: 0.0,
                rain_yesterday: 8.0,
            },
        );
        let d = due(
            std::slice::from_ref(&p),
            &homes,
            &extra,
            &now(at, &tz, &lib, &s),
        );
        assert_eq!(d[0].note, "Rained 8 mm");
        // under the setting: watered as usual
        extra.weather.insert(
            "h".into(),
            Report {
                max_today: 25.0,
                rain_today: 5.0,
                rain_yesterday: 0.0,
            },
        );
        let d = due(
            std::slice::from_ref(&p),
            &homes,
            &extra,
            &now(at, &tz, &lib, &s),
        );
        assert!(!d[0].skipped);
        // indoors, rain doesn't count
        let mut inside = p;
        inside.spot_id = "in".into();
        extra.weather.insert(
            "h".into(),
            Report {
                max_today: 25.0,
                rain_today: 30.0,
                rain_yesterday: 0.0,
            },
        );
        assert!(!due(&[inside], &homes, &extra, &now(at, &tz, &lib, &s))[0].skipped);
    }

    #[test]
    fn a_hot_day_waters_a_day_early() {
        let lib = Library::built_in();
        let s = Settings::default();
        let tz = tz();
        let at = noon(1, 10);
        let p = plant(3, 2, at); // due tomorrow
        let homes = vec![home(Climate::Temperate, -27.0)];
        let mut extra = Extra::default();
        extra.weather.insert(
            "h".into(),
            Report {
                max_today: 36.0,
                rain_today: 0.0,
                rain_yesterday: 0.0,
            },
        );
        let d = due(
            std::slice::from_ref(&p),
            &homes,
            &extra,
            &now(at, &tz, &lib, &s),
        );
        assert_eq!(d.len(), 1);
        assert_eq!(d[0].note, "Hot day, 36°");
        let f = Now {
            shown: Shown {
                fahrenheit: true,
                imperial: true,
            },
            ..now(at, &tz, &lib, &s)
        };
        assert_eq!(
            due(std::slice::from_ref(&p), &homes, &extra, &f)[0].note,
            "Hot day, 97°"
        );
        // weather off: nothing early
        let off = Settings {
            weather: false,
            ..s
        };
        assert!(due(&[p], &homes, &extra, &now(at, &tz, &lib, &off)).is_empty());
    }

    #[test]
    fn a_soil_sensor_decides() {
        let lib = Library::built_in();
        let s = Settings::default();
        let tz = tz();
        let at = noon(1, 10);
        let mut p = plant(7, 1, at); // not due by the calendar
        p.sensor = "sensor.basil".into();
        let homes = vec![home(Climate::Temperate, -27.0)];
        let mut extra = Extra::default();
        extra.soil.insert("sensor.basil".into(), 18);
        let d = due(
            std::slice::from_ref(&p),
            &homes,
            &extra,
            &now(at, &tz, &lib, &s),
        );
        assert_eq!((d.len(), d[0].note.as_str()), (1, "Soil 18%"));
        extra.soil.insert("sensor.basil".into(), 40);
        let mut late = p;
        late.set_last(Task::Water, at - 20 * DAY);
        assert!(due(&[late], &homes, &extra, &now(at, &tz, &lib, &s)).is_empty());
    }

    #[test]
    fn snooze_skip_done_and_check() {
        let lib = Library::built_in();
        let s = Settings::default();
        let tz = tz();
        let at = noon(1, 10);
        let homes = vec![home(Climate::Temperate, -27.0)];
        let mut p = plant(3, 5, at);
        p.spot_id = "in".into();
        snooze(&mut p, Task::Water, 1, at, &tz);
        assert!(due(
            &[p.clone()],
            &homes,
            &Extra::default(),
            &now(at, &tz, &lib, &s)
        )
        .is_empty());
        // the next day (after 1 am) it's back
        let next = at + DAY;
        assert_eq!(
            due(
                &[p.clone()],
                &homes,
                &Extra::default(),
                &now(next, &tz, &lib, &s)
            )
            .len(),
            1
        );
        skip(&mut p, Task::Water, "e1", "", at);
        assert_eq!(p.snoozed(Task::Water), 0);
        assert_eq!(p.log.last().unwrap().kind, kind::SKIPPED);
        assert_eq!(p.log.last().unwrap().text, "Water");
        assert!(due(
            &[p.clone()],
            &homes,
            &Extra::default(),
            &now(at, &tz, &lib, &s)
        )
        .is_empty());
        p.check_at = at - DAY;
        p.check_why = "Too much water".into();
        let d = due(
            &[p.clone()],
            &homes,
            &Extra::default(),
            &now(at, &tz, &lib, &s),
        );
        assert_eq!(
            (d[0].task, d[0].late, d[0].note.as_str()),
            (Task::Check, 1, "Too much water")
        );
        done(&mut p, Task::Check, "e2", "Sarah", at);
        assert_eq!(p.check_at, 0);
        assert_eq!(p.log.last().unwrap().by, "Sarah");
    }

    #[test]
    fn the_journal_keeps_the_newest_300() {
        let mut p = Plant::new("p", "P", 0);
        p.remote.remote = "dev.p".into();
        for i in 0..305 {
            log_care(
                &mut p,
                None,
                LogEntry::new(&format!("e{i}"), kind::NOTE, i, "", ""),
                1000,
            );
        }
        assert_eq!(p.log.len(), 300);
        assert_eq!(p.log[0].id, "e5");
        assert!(p.remote.dirty);
        assert_eq!(p.changed, 1000);
    }

    #[test]
    fn progress_updates_come_round_like_the_rest() {
        let lib = Library::built_in();
        let s = Settings::default();
        let tz = tz();
        let at = noon(7, 10);
        let mut p = plant(0, 0, at);
        p.set_every(Task::Progress, 30);
        p.set_last(Task::Progress, at - 31 * DAY);
        let homes = vec![home(Climate::Temperate, -27.0)];
        let d = due(&[p], &homes, &Extra::default(), &now(at, &tz, &lib, &s));
        assert_eq!((d[0].task, d[0].late), (Task::Progress, 1));
    }

    #[test]
    fn the_daily_reminder() {
        let d = |id: &str, name: &str, t: Task, skipped: bool| Due {
            plant_id: id.into(),
            plant_name: name.into(),
            task: t,
            late: 0,
            note: String::new(),
            skipped,
        };
        let list = vec![
            d("a", "Basil", Task::Water, false),
            d("b", "Fern", Task::Water, false),
            d("a", "Basil", Task::Fertilise, false),
            d("c", "Rose", Task::Water, true),
        ];
        let (title, lines) = reminder(&list).unwrap();
        assert_eq!(title, "2 plants need care today");
        assert_eq!(lines, vec!["Water: Basil, Fern", "Feed: Basil"]);
        assert!(reminder(&list[3..]).is_none());
        assert!(away(10, 5) && !away(0, 5));
    }
}
