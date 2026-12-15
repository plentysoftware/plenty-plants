//! What each screen shows, in words (handover §5): Today (the weather card, follow-ups, today's care, skipped for
//! rain, done today, what's next), the Plants grid with its chips and sort, a plant's sections, Switch to's tiles,
//! Scan's recent scans. The screens only lay these out.

use std::collections::HashMap;

use jiff::civil::Date;
use plants::care::{self, Due, Extra, Now, Shown};
use plants::library::Library;
use plants::model::{kind, status, Home, Light, Plant, Task};
use plants::progress::JournalItem;
use plenty_ui::region::Region;

use crate::keep::Kept;
use crate::phone::{today, tz, Phone};

/// Format's units, dates and clock.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Units {
    /// Metric (cm, mm, lux).
    pub metric: bool,
    /// °F.
    pub fahrenheit: bool,
    /// Format's date pattern.
    pub date_format: String,
    /// The 24-hour clock.
    pub h24: bool,
}

/// Format's units for this phone.
pub fn units(k: &Kept, phone: &dyn Phone) -> Units {
    let r = Region::new(k.state.shared.region.clone(), &phone.country(), None, None);
    Units {
        metric: r.metric(),
        fahrenheit: r.fahrenheit(),
        date_format: r.date_format(),
        h24: r.use_24_hour(),
    }
}

/// A day in Format's date ("15/12/2026").
pub fn date_words(u: &Units, ms: i64, phone: &dyn Phone) -> String {
    let d = jiff::Timestamp::from_millisecond(ms)
        .map(|t| t.to_zoned(tz(phone)).date())
        .unwrap_or_default();
    plenty_ui::settings::show_date(
        &u.date_format,
        (i32::from(d.year()), d.month() as u32, d.day() as u32),
    )
}

/// A day in words ("2 December", "2 December 2025" when not this year).
pub fn day_words(ms: i64, phone: &dyn Phone) -> String {
    let d = jiff::Timestamp::from_millisecond(ms)
        .map(|t| t.to_zoned(tz(phone)).date())
        .unwrap_or_default();
    let m = MONTHS
        .get(usize::try_from(d.month() - 1).unwrap_or(0))
        .unwrap_or(&"");
    if d.year() == today(phone).year() {
        format!("{} {m}", d.day())
    } else {
        format!("{} {m} {}", d.day(), d.year())
    }
}

/// The months.
pub const MONTHS: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];

/// A weekday's name.
pub fn weekday(d: Date) -> &'static str {
    use jiff::civil::Weekday::*;
    match d.weekday() {
        Monday => "Monday",
        Tuesday => "Tuesday",
        Wednesday => "Wednesday",
        Thursday => "Thursday",
        Friday => "Friday",
        Saturday => "Saturday",
        Sunday => "Sunday",
    }
}

/// "Today", "Yesterday" or the day.
pub fn when_words(ms: i64, phone: &dyn Phone) -> String {
    let z = tz(phone);
    let days = plants::dates::days(ms, phone.now(), &z);
    match days {
        0 => "Today".into(),
        1 => "Yesterday".into(),
        _ => day_words(ms, phone),
    }
}

/// What the app knows from outside: each home's weather (when it's kept) and the soil sensors.
pub fn extra(k: &Kept, phone: &dyn Phone) -> Extra {
    let day = today(phone);
    let mut weather = HashMap::new();
    for (home, text) in &k.state.weather {
        if let Some(r) = plants::weather::parse(text) {
            if r.day(day, 0).is_some() {
                weather.insert(home.clone(), r.for_care(day));
            }
        }
    }
    Extra {
        weather,
        soil: crate::outside::sensors(k)
            .into_iter()
            .map(|s| (s.entity, s.value))
            .collect(),
    }
}

/// What's due across every plant (Today, the reminder, the widget).
pub fn due_all(k: &Kept, phone: &dyn Phone, lib: &Library) -> Vec<Due> {
    due_in(k, phone, lib, &k.plants)
}

fn due_in(k: &Kept, phone: &dyn Phone, lib: &Library, plants: &[Plant]) -> Vec<Due> {
    let u = units(k, phone);
    let z = tz(phone);
    let s = k.care_settings();
    let now = Now {
        at: phone.now(),
        tz: &z,
        lib,
        settings: &s,
        shown: Shown {
            fahrenheit: u.fahrenheit,
            imperial: !u.metric,
        },
    };
    care::due(plants, &k.homes, &extra(k, phone), &now)
}

/// The home on show, if it's still here.
pub fn shown_home(k: &Kept) -> Option<&Home> {
    k.home(&k.state.home)
}

/// The plants on Today and Plants (the home on show's, or every home's).
pub fn plants_shown(k: &Kept) -> Vec<&Plant> {
    match shown_home(k) {
        Some(h) => k.plants.iter().filter(|p| p.home_id == h.id).collect(),
        None => k.plants.iter().collect(),
    }
}

/// The main title: the home on show with its chevron (Switch to), "All homes", or the tab's name with no home.
pub fn title(k: &Kept, tab: &str) -> (String, bool) {
    if k.homes.is_empty() {
        return (tab.into(), false);
    }
    match shown_home(k) {
        Some(h) => (h.name.clone(), true),
        None => ("All homes".into(), true),
    }
}

/// Where a plant is ("Home › Lounge", "Lounge", "No home").
pub fn place(k: &Kept, p: &Plant, with_home: bool) -> String {
    let Some(h) = k.home(&p.home_id) else {
        return "No home".into();
    };
    let spot = h.spot(&p.spot_id).map(|s| s.name.clone());
    match (with_home, spot) {
        (true, Some(s)) => format!("{} › {s}", h.name),
        (true, None) => h.name.clone(),
        (false, Some(s)) => s,
        (false, None) => h.name.clone(),
    }
}

/// A task card on Today.
#[derive(Debug, Clone, PartialEq)]
pub struct TaskCard {
    /// The plant.
    pub plant: String,
    /// The task.
    pub task: Task,
    /// The plant's name.
    pub title: String,
    /// "Water · Bedroom · 1 day late".
    pub line: String,
    /// Late (shown in bold accent text).
    pub late: bool,
    /// The plant's photo.
    pub photo: String,
    /// Rain means it isn't needed.
    pub skipped: bool,
}

/// A follow-up card.
#[derive(Debug, Clone, PartialEq)]
pub struct FollowUp {
    /// The plant.
    pub plant: String,
    /// "Check on Monstera".
    pub title: String,
    /// "Follow-up: too much water (root rot)".
    pub line: String,
}

/// Today.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Today {
    /// No home yet: "Add your home".
    pub no_home: bool,
    /// No plants: the empty screen.
    pub no_plants: bool,
    /// Away until (words), when away.
    pub away: Option<String>,
    /// The weather card: (title, line, rain icon), or the words when it's off or there's no town.
    pub weather: Option<(String, String, bool)>,
    /// The weather is off (tap: what it sends).
    pub weather_off: bool,
    /// The home has no town.
    pub no_place: bool,
    /// Follow-ups due.
    pub follow_ups: Vec<FollowUp>,
    /// Today's care, counted ones.
    pub cards: Vec<TaskCard>,
    /// Skipped for rain.
    pub skipped: Vec<TaskCard>,
    /// Done today: (plant, "Watered · Basil · by Emily").
    pub done: Vec<(String, String)>,
    /// "4 to do · 0 done".
    pub counts: String,
    /// "Next: Basil, Thursday" when all's done.
    pub next: String,
}

fn late_words(late: i64) -> String {
    match late {
        0 => String::new(),
        1 => "1 day late".into(),
        n => format!("{n} days late"),
    }
}

/// Today's cards, for the home on show and the chosen spot ("" every spot).
pub fn today_view(k: &Kept, phone: &dyn Phone, lib: &Library, spot: &str) -> Today {
    let mut t = Today {
        no_home: k.homes.is_empty(),
        ..Today::default()
    };
    if t.no_home {
        return t;
    }
    let shown: Vec<Plant> = plants_shown(k)
        .into_iter()
        .filter(|p| spot.is_empty() || p.spot_id == spot)
        .cloned()
        .collect();
    t.no_plants = !k
        .plants
        .iter()
        .any(|p| p.is_growing() || p.status == status::PROPAGATING);
    let now = phone.now();
    let away_until = k.number("away_until", 0);
    if care::away(away_until, now) {
        t.away = Some(format!("Away until {}", day_words(away_until, phone)));
    }
    // the weather card (one home on show)
    let u = units(k, phone);
    if let Some(h) = shown_home(k) {
        if !h.has_place() {
            t.no_place = true;
        } else {
            let wx = k
                .state
                .weather
                .get(&h.id)
                .and_then(|s| plants::weather::parse(s));
            match wx {
                Some(r) if r.day(today(phone), 0).is_some() => {
                    let outdoor = k.plants.iter().any(|p| {
                        p.home_id == h.id && h.spot(&p.spot_id).is_some_and(|s| s.outdoors)
                    });
                    let day = today(phone);
                    let rain = r.for_care(day).rain_today >= 1.0;
                    t.weather = Some((
                        plants::weather::card_title(&r, day, u.fahrenheit),
                        plants::weather::card_line(&r, day, outdoor, &k.care_settings(), u.metric),
                        rain,
                    ));
                }
                _ => {
                    t.weather_off =
                        k.care_settings().weather && !crate::sources::weather_on(k, phone);
                }
            }
        }
    }
    let due = due_in(k, phone, lib, &shown);
    for d in due {
        let Some(p) = shown.iter().find(|p| p.id == d.plant_id) else {
            continue;
        };
        if d.task == Task::Check {
            t.follow_ups.push(FollowUp {
                plant: p.id.clone(),
                title: format!("Check on {}", p.name),
                line: format!("Follow-up: {}", p.check_why),
            });
            continue;
        }
        let mut parts = vec![d.task.name().to_string()];
        let sp = place(k, p, false);
        if !sp.is_empty() {
            parts.push(sp);
        }
        let late = late_words(d.late);
        if !late.is_empty() {
            parts.push(late);
        }
        if !d.note.is_empty() {
            parts.push(d.note.clone());
        }
        let card = TaskCard {
            plant: p.id.clone(),
            task: d.task,
            title: p.name.clone(),
            line: parts.join(" · "),
            late: d.late > 0,
            photo: p.photo().to_string(),
            skipped: d.skipped,
        };
        if d.skipped {
            t.skipped.push(card);
        } else {
            t.cards.push(card);
        }
    }
    let z = tz(phone);
    for (pid, e) in care::done_today(&shown, now, &z) {
        let name = shown
            .iter()
            .find(|p| p.id == pid)
            .map(|p| p.name.clone())
            .unwrap_or_default();
        let mut line = format!("{} · {name}", kind::done_name(&e.kind));
        if !e.by.is_empty() {
            line.push_str(&format!(" · by {}", e.by));
        }
        t.done.push((pid.to_string(), line));
    }
    t.counts = format!("{} to do · {} done", t.cards.len(), t.done.len());
    if t.cards.is_empty() && !t.no_plants {
        t.next = next_up(k, phone, lib, &shown).unwrap_or_default();
    }
    t
}

/// "Next: Basil, Thursday": the soonest watering (or other task) to come.
pub fn next_up(k: &Kept, phone: &dyn Phone, lib: &Library, plants: &[Plant]) -> Option<String> {
    let u = units(k, phone);
    let z = tz(phone);
    let s = k.care_settings();
    let now = Now {
        at: phone.now(),
        tz: &z,
        lib,
        settings: &s,
        shown: Shown {
            fahrenheit: u.fahrenheit,
            imperial: !u.metric,
        },
    };
    let mut best: Option<(i64, &str)> = None;
    for p in plants.iter().filter(|p| p.is_growing()) {
        let home = k.home(&p.home_id);
        for t in [Task::Water, Task::Fertilise, Task::Mist, Task::Rotate] {
            if let Some(d) = care::next_in(p, t, home, &now) {
                if d >= 1 && best.is_none_or(|b| d < b.0) {
                    best = Some((d, p.name.as_str()));
                }
            }
        }
    }
    let (days, name) = best?;
    let day = today(phone)
        .checked_add(jiff::Span::new().days(days))
        .unwrap_or_default();
    let when = if days == 1 {
        "tomorrow".to_string()
    } else {
        weekday(day).to_string()
    };
    Some(format!("Next: {name}, {when}"))
}

/// The Plants chips.
pub const CHIPS: [&str; 6] = [
    "All",
    "Needs care",
    "Pet-safe",
    "Toxic",
    "Propagating",
    "Wishlist",
];

/// A tile on Plants.
#[derive(Debug, Clone, PartialEq)]
pub struct Tile {
    /// The plant.
    pub id: String,
    /// Its name.
    pub name: String,
    /// Its spot (or home).
    pub spot: String,
    /// One status line.
    pub line: String,
    /// The line says it needs care (text accent).
    pub needs: bool,
    /// The Toxic tag.
    pub toxic: bool,
    /// Its photo.
    pub photo: String,
}

/// The Plants grid for a chip, the search and the sort (`care`, `name`, `recent`).
pub fn tiles(
    k: &Kept,
    phone: &dyn Phone,
    lib: &Library,
    chip: usize,
    query: &str,
) -> (Vec<Tile>, String) {
    let mut shown = plants_shown(k);
    // the Wishlist shows wishlist plants that aren't in any home yet too, whichever home is on show
    if chip == 5 {
        for p in &k.plants {
            if p.status == status::WISHLIST
                && p.home_id.is_empty()
                && !shown.iter().any(|x| x.id == p.id)
            {
                shown.push(p);
            }
        }
    }
    let due: Vec<String> = due_all(k, phone, lib)
        .into_iter()
        .filter(|d| !d.skipped)
        .map(|d| d.plant_id)
        .collect();
    let q = query.trim().to_lowercase();
    let mut list: Vec<&Plant> = shown
        .into_iter()
        .filter(|p| q.is_empty() || p.search_text().contains(&q))
        .filter(|p| match chip {
            1 => due.contains(&p.id),
            2 => p.toxicity == plants::model::toxicity::SAFE,
            3 => p.is_toxic(),
            4 => p.status == status::PROPAGATING,
            5 => p.status == status::WISHLIST,
            _ => p.status != status::WISHLIST || chip == 5,
        })
        .collect();
    match k.words("sort").as_str() {
        "name" => list.sort_by_key(|p| p.name.to_lowercase()),
        "recent" => list.sort_by_key(|p| std::cmp::Reverse(p.created)),
        _ => list.sort_by_key(|p| (!due.contains(&p.id), p.name.to_lowercase())),
    }
    let u = units(k, phone);
    let z = tz(phone);
    let s = k.care_settings();
    let now = Now {
        at: phone.now(),
        tz: &z,
        lib,
        settings: &s,
        shown: Shown {
            fahrenheit: u.fahrenheit,
            imperial: !u.metric,
        },
    };
    let tiles = list
        .into_iter()
        .map(|p| {
            let needs = due.contains(&p.id);
            let line = if needs {
                "Needs care".to_string()
            } else if p.status == status::PROPAGATING {
                "Propagating".into()
            } else if p.status == status::WISHLIST {
                "Wishlist".into()
            } else if p.status == status::GONE {
                "Gone".into()
            } else if !p.remote.owner.is_empty() {
                format!("{}'s", p.remote.owner)
            } else {
                match care::next_in(p, Task::Water, k.home(&p.home_id), &now) {
                    Some(1) => "Water tomorrow".into(),
                    Some(d) if d > 1 => format!("Water in {d} days"),
                    _ => String::new(),
                }
            };
            Tile {
                id: p.id.clone(),
                name: p.name.clone(),
                spot: place(k, p, false),
                line,
                needs,
                toxic: p.is_toxic(),
                photo: p.photo().to_string(),
            }
        })
        .collect::<Vec<_>>();
    let empty = if !tiles.is_empty() {
        String::new()
    } else if chip == 5 {
        "Your wishlist is empty. Identify a plant you like and add it to the wishlist.".into()
    } else {
        "Nothing here".into()
    };
    (tiles, empty)
}

/// The chips with counts ("All (5)").
pub fn chip_words(k: &Kept) -> Vec<String> {
    let n = plants_shown(k)
        .iter()
        .filter(|p| p.status != status::WISHLIST)
        .count();
    CHIPS
        .iter()
        .enumerate()
        .map(|(i, c)| {
            if i == 0 {
                format!("{c} ({n})")
            } else {
                (*c).to_string()
            }
        })
        .collect()
}

/// A Switch to tile: (id, name, line, on show).
pub fn homes_tiles(k: &Kept) -> Vec<(String, String, String, bool)> {
    let count = |n: usize| {
        if n == 1 {
            "1 plant".to_string()
        } else {
            format!("{n} plants")
        }
    };
    let mut out = vec![(
        String::new(),
        "All homes".into(),
        count(k.plants.len()),
        k.state.home.is_empty() || shown_home(k).is_none(),
    )];
    for h in &k.homes {
        let n = k.plants.iter().filter(|p| p.home_id == h.id).count();
        let mut line = if h.place.is_empty() {
            count(n)
        } else {
            format!("{} · {}", h.place.split(',').next().unwrap_or(""), count(n))
        };
        if !h.remote.owner.is_empty() {
            line = format!("{}'s · {line}", h.remote.owner);
        }
        out.push((h.id.clone(), h.name.clone(), line, k.state.home == h.id));
    }
    out
}

/// A care row on a plant's page: (task, title, line, off).
pub fn care_rows(
    k: &Kept,
    phone: &dyn Phone,
    lib: &Library,
    p: &Plant,
) -> Vec<(Task, String, String, bool)> {
    let u = units(k, phone);
    let z = tz(phone);
    let s = k.care_settings();
    let now = Now {
        at: phone.now(),
        tz: &z,
        lib,
        settings: &s,
        shown: Shown {
            fahrenheit: u.fahrenheit,
            imperial: !u.metric,
        },
    };
    let home = k.home(&p.home_id);
    [
        Task::Water,
        Task::Fertilise,
        Task::Mist,
        Task::Rotate,
        Task::Repot,
        Task::Progress,
    ]
    .iter()
    .map(|t| {
        let every = p.every(*t);
        if every <= 0 {
            return (*t, t.name().to_string(), "Off".to_string(), true);
        }
        let mut line = format!("Every {every} days");
        if let Some(d) = care::next_in(p, *t, home, &now) {
            let last = p.last(*t);
            let when = match d {
                d if d < 0 => late_words(-d),
                0 => "Today".into(),
                1 => "Tomorrow".into(),
                d => format!("In {d} days"),
            };
            line = if last > 0 {
                format!("{line} · {when} · last {}", day_words(last, phone))
            } else {
                format!("{line} · {when}")
            };
        }
        (*t, t.name().to_string(), line, false)
    })
    .collect()
}

/// The safety card: (title, line, toxic).
pub fn safety(p: &Plant, lib: &Library) -> (String, String, bool) {
    if p.is_toxic() {
        let note = if p.toxic_note.is_empty() {
            "Keep it out of reach of pets and children.".to_string()
        } else {
            p.toxic_note.clone()
        };
        ("Toxic to pets".into(), note, true)
    } else if p.toxicity == plants::model::toxicity::SAFE {
        (
            "Not known to be toxic to cats and dogs".into(),
            String::new(),
            false,
        )
    } else {
        let _ = lib;
        (
            "Not sure if it's safe for pets".into(),
            "Check the ASPCA list or ask your vet.".into(),
            false,
        )
    }
}

/// Its spot: (needs, the spot's light, verdict).
pub fn spot_lines(k: &Kept, p: &Plant, u: &Units) -> Vec<String> {
    let mut out = Vec::new();
    let need = Light::of(&p.light_need);
    if let Some(n) = need {
        out.push(format!("Needs {}", light_name(n).to_lowercase()));
    }
    let Some(h) = k.home(&p.home_id) else {
        out.push("No home".into());
        return out;
    };
    let Some(s) = h.spot(&p.spot_id) else {
        out.push("Not in a spot yet.".into());
        return out;
    };
    let here = Light::of(&s.light);
    if let Some(l) = here {
        let mut line = format!("{}: {}", s.name, light_name(l).to_lowercase());
        if s.lux > 0 {
            line.push_str(&format!(
                " ({})",
                plants::units::light(f64::from(s.lux), u.metric)
            ));
        }
        out.push(line);
    }
    if let (Some(n), Some(h)) = (need, here) {
        let rank = |l: Light| Light::ALL.iter().position(|x| *x == l).unwrap_or(0);
        out.push(
            match rank(h).cmp(&rank(n)) {
                std::cmp::Ordering::Equal => "The light here suits it",
                std::cmp::Ordering::Less => "It's darker here than it likes",
                std::cmp::Ordering::Greater => "It's brighter here than it likes",
            }
            .into(),
        );
    }
    if s.outdoors {
        out.push("Outdoors".into());
    }
    if !p.sensor.is_empty() {
        let reading = crate::outside::sensors(k)
            .into_iter()
            .find(|x| x.entity == p.sensor)
            .map(|x| format!("Soil {}% (dry below {}%)", x.value, p.dry_below))
            .unwrap_or_else(|| format!("Soil sensor: {}", p.sensor));
        out.push(reading);
    }
    out
}

/// A light band's name.
pub fn light_name(l: Light) -> &'static str {
    match l {
        Light::Low => "Low light",
        Light::Medium => "Medium light",
        Light::Bright => "Bright, indirect",
        Light::Sun => "Full sun",
    }
}

/// A light band's line and what suits it.
pub fn light_info(l: Light) -> (&'static str, &'static str) {
    match l {
        Light::Low => (
            "Away from windows, or a window facing away from the sun.",
            "Suits ZZ plants, snake plants, pothos and peace lilies.",
        ),
        Light::Medium => (
            "A few metres from a bright window.",
            "Suits most indoor plants: philodendrons, calatheas, ferns.",
        ),
        Light::Bright => (
            "Near a bright window, out of the sun's direct rays.",
            "Suits monsteras, fiddle-leaf figs, rubber plants and herbs.",
        ),
        Light::Sun => (
            "Direct sun for several hours: a sunny window or outside.",
            "Suits succulents, cacti, citrus, veggies and most outdoor plants.",
        ),
    }
}

/// A journal row: (id, title, line, photo, is progress).
pub fn journal(
    p: &Plant,
    phone: &dyn Phone,
    metric: bool,
) -> Vec<(String, String, String, String, bool)> {
    let mut items = plants::progress::journal(p);
    items.sort_by_key(|i| std::cmp::Reverse(i.at()));
    items
        .into_iter()
        .map(|i| match i {
            JournalItem::Entry(e) => {
                let mut line = when_words(e.at, phone);
                if !e.by.is_empty() {
                    line.push_str(&format!(" · by {}", e.by));
                }
                let title = if e.text.is_empty() {
                    kind::done_name(&e.kind).to_string()
                } else if e.kind == kind::NOTE {
                    e.text.clone()
                } else {
                    format!("{}: {}", kind::done_name(&e.kind), e.text)
                };
                (e.id.clone(), title, line, e.photo.clone(), false)
            }
            JournalItem::Update(u) => {
                let mut line = when_words(u.at, phone);
                if !u.by.is_empty() {
                    line.push_str(&format!(" · by {}", u.by));
                }
                (
                    u.id.clone(),
                    plants::progress::journal_line(u, metric),
                    line,
                    u.photos.first().cloned().unwrap_or_default(),
                    true,
                )
            }
        })
        .collect()
}

/// The family tree: (id, words) for what it was grown from and its cuttings.
pub fn family(k: &Kept, p: &Plant) -> Vec<(String, String)> {
    let mut out = Vec::new();
    if let Some(parent) = k.plant(&p.parent_id) {
        out.push((parent.id.clone(), format!("Grown from {}", parent.name)));
    }
    for c in k.plants.iter().filter(|c| c.parent_id == p.id) {
        let st = if c.status == status::PROPAGATING {
            " (on the go)"
        } else {
            ""
        };
        out.push((c.id.clone(), format!("Cutting: {}{st}", c.name)));
    }
    out
}

/// A status's word.
pub fn status_word(s: &str) -> &'static str {
    match s {
        status::WISHLIST => "Wishlist",
        status::PROPAGATING => "Propagating",
        status::GONE => "Gone",
        _ => "Growing",
    }
}

/// A recent scan row: (id, kind, title, line).
pub fn recent_scans(k: &Kept, phone: &dyn Phone) -> Vec<(String, String, String, String)> {
    k.scans
        .iter()
        .map(|s| {
            let mut line = when_words(s.at, phone);
            if !s.detail.is_empty() {
                line.push_str(&format!(" · {}", s.detail));
            }
            (s.id.clone(), s.kind.clone(), s.title.clone(), line)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::act;
    use crate::fake::Fake;

    #[test]
    fn today_from_first_time_to_all_done() {
        let t = tempfile::tempdir().unwrap();
        let f = Fake::new(t.path().to_path_buf());
        let mut k = Kept::open(&f).unwrap();
        let lib = Library::built_in();
        assert!(today_view(&k, &f, &lib, "").no_home);
        assert_eq!(title(&k, "Today"), ("Today".into(), false));
        let h = act::add_home(&mut k, &f, "Home").unwrap();
        let v = today_view(&k, &f, &lib, "");
        assert!(v.no_plants && v.no_place);
        assert_eq!(title(&k, "Today"), ("Home".into(), true));
        let p = act::add_plant(
            &mut k,
            &f,
            &lib,
            act::NewPlant {
                name: "Basil".into(),
                home: h.clone(),
                ..Default::default()
            },
            "",
        )
        .unwrap();
        act::set_every(&mut k, &f, &p, Task::Water, 2).unwrap();
        let mut pl = k.plant(&p).unwrap().clone();
        pl.created = f.now() - 4 * 86_400_000;
        k.save_plant(pl, f.now()).unwrap();
        let v = today_view(&k, &f, &lib, "");
        assert_eq!(v.cards.len(), 1);
        assert_eq!(v.cards[0].line, "Water · Home · 2 days late");
        assert!(v.cards[0].late);
        act::done(&mut k, &f, &p, Task::Water, "Emily").unwrap();
        let v = today_view(&k, &f, &lib, "");
        assert!(v.cards.is_empty());
        assert_eq!(v.done[0].1, "Watered · Basil · by Emily");
        assert_eq!(v.next, "Next: Basil, Thursday");
        assert_eq!(v.counts, "0 to do · 1 done");
        let (tiles, _) = tiles(&k, &f, &lib, 0, "bas");
        assert_eq!(tiles[0].line, "Water in 2 days");
        assert_eq!(homes_tiles(&k)[1].2, "1 plant");
        let (_, empty) = super::tiles(&k, &f, &lib, 5, "");
        assert!(empty.starts_with("Your wishlist is empty"));
    }
}
