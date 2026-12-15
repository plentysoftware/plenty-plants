//! Progress (new in 0.21.0, handover §6.5 and §8): progress updates with photos and measurements, what changed over a
//! time, the chart's readings, the journal's line for an update, and the report's numbers (care counts and "on
//! time"). Measurements are kept in cm with one decimal and counts; Format only changes what's shown.

use jiff::tz::TimeZone;

use crate::dates;
use crate::model::{kind, Health, LogEntry, Plant, Progress, Task};
use crate::units;

/// The most photos in one update.
pub const MAX_PHOTOS: usize = 5;

/// "every 30 days" when the progress update reminder is turned on.
pub const REMINDER_DAYS: i32 = 30;

/// Why an update can't be saved.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Refused {
    /// Nothing in it.
    Empty,
    /// More than five photos.
    TooManyPhotos,
    /// A measurement below 0.
    Negative,
}

impl Refused {
    /// What to tell the person.
    pub fn words(self) -> &'static str {
        match self {
            Refused::Empty => "Add a photo, a measurement or a note first",
            Refused::TooManyPhotos => "Up to 5 photos in one update",
            Refused::Negative => "Measurements can't be less than 0",
        }
    }
}

/// Whether an update can be saved (at least one photo, measurement, health or note; up to five photos).
pub fn check(u: &Progress) -> Result<(), Refused> {
    if u.photos.len() > MAX_PHOTOS {
        return Err(Refused::TooManyPhotos);
    }
    let nums = [u.height, u.spread, u.leaves, u.flowers];
    if nums.iter().flatten().any(|v| *v < 0.0) {
        return Err(Refused::Negative);
    }
    let health = Health::of(&u.health).is_some();
    if u.photos.is_empty()
        && nums.iter().all(Option::is_none)
        && !health
        && u.note.trim().is_empty()
    {
        return Err(Refused::Empty);
    }
    Ok(())
}

/// The journal's line for an update ("Progress update: 82 cm, 14 leaves, Thriving"): height, then spread, leaves,
/// flowers or fruit and health; just "Progress update" when it holds only photos or a note.
pub fn journal_line(u: &Progress, metric: bool) -> String {
    let mut bits = Vec::new();
    if let Some(h) = u.height {
        bits.push(units::length(h, metric));
    }
    if let Some(s) = u.spread {
        bits.push(format!("{} across", units::length(s, metric)));
    }
    if let Some(l) = u.leaves {
        bits.push(count(l, "leaf", "leaves"));
    }
    if let Some(f) = u.flowers {
        bits.push(count(f, "flower or fruit", "flowers or fruit"));
    }
    if let Some(h) = Health::of(&u.health) {
        bits.push(h.word().into());
    }
    if bits.is_empty() {
        "Progress update".into()
    } else {
        format!("Progress update: {}", bits.join(", "))
    }
}

fn count(n: f64, one: &str, many: &str) -> String {
    let n = n.round() as i64;
    format!("{n} {}", if n == 1 { one } else { many })
}

/// Saves an update on its plant: added or changed (by id), kept in date order; each photo also goes on the plant's
/// photo list so 0.20.4 phones show it (handover §9.3); the progress reminder moves on when it's the newest. The
/// plant is touched.
pub fn save(p: &mut Plant, u: Progress, now: i64) {
    for ph in &u.photos {
        if !p.photos.contains(ph) {
            p.photos.push(ph.clone());
        }
    }
    let at = u.at;
    match p.progress.iter_mut().find(|x| x.id == u.id) {
        Some(x) => *x = u,
        None => p.progress.push(u),
    }
    p.progress.sort_by_key(|x| x.at);
    if at > p.last(Task::Progress) {
        p.set_last(Task::Progress, at);
        p.clear_snooze(Task::Progress);
    }
    crate::care::touch(p, now);
}

/// Takes an update off its plant (for the bin); its photos stay on the plant's photo list.
pub fn remove(p: &mut Plant, id: &str, now: i64) -> Option<Progress> {
    let i = p.progress.iter().position(|x| x.id == id)?;
    let u = p.progress.remove(i);
    crate::care::touch(p, now);
    Some(u)
}

/// One entry in the plant's journal view: a journal entry or a progress update.
#[derive(Debug, Clone, PartialEq)]
pub enum JournalItem<'a> {
    /// A journal entry.
    Entry(&'a LogEntry),
    /// A progress update.
    Update(&'a Progress),
}

impl JournalItem<'_> {
    /// When.
    pub fn at(&self) -> i64 {
        match self {
            JournalItem::Entry(e) => e.at,
            JournalItem::Update(u) => u.at,
        }
    }
}

/// The journal as the plant's page shows it: entries and progress updates together, newest first.
pub fn journal(p: &Plant) -> Vec<JournalItem<'_>> {
    let mut v: Vec<JournalItem> = p
        .log
        .iter()
        .map(JournalItem::Entry)
        .chain(p.progress.iter().map(JournalItem::Update))
        .collect();
    v.sort_by_key(|i| std::cmp::Reverse(i.at()));
    v
}

/// The measurements a chart or a report can show.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Measure {
    /// Height (cm).
    Height,
    /// Spread (cm).
    Spread,
    /// Leaves (a count).
    Leaves,
    /// Flowers or fruit (a count).
    Flowers,
}

impl Measure {
    /// Every measurement, in the screen's order.
    pub const ALL: [Measure; 4] = [
        Measure::Height,
        Measure::Spread,
        Measure::Leaves,
        Measure::Flowers,
    ];

    /// Its name.
    pub fn name(self) -> &'static str {
        match self {
            Measure::Height => "Height",
            Measure::Spread => "Spread",
            Measure::Leaves => "Leaves",
            Measure::Flowers => "Flowers or fruit",
        }
    }

    /// Its reading in an update.
    pub fn of(self, u: &Progress) -> Option<f64> {
        match self {
            Measure::Height => u.height,
            Measure::Spread => u.spread,
            Measure::Leaves => u.leaves,
            Measure::Flowers => u.flowers,
        }
    }

    /// A length (cm) rather than a count.
    pub fn is_length(self) -> bool {
        matches!(self, Measure::Height | Measure::Spread)
    }

    /// A reading in words ("82 cm", "14").
    pub fn shown(self, v: f64, metric: bool) -> String {
        if self.is_length() {
            units::length(v, metric)
        } else {
            format!("{}", v.round() as i64)
        }
    }

    /// A change in words ("+24 cm", "+3").
    pub fn change(self, d: f64, metric: bool) -> String {
        if self.is_length() {
            units::change(d, metric)
        } else {
            let n = d.round() as i64;
            if n < 0 {
                format!("−{}", -n)
            } else {
                format!("+{n}")
            }
        }
    }
}

/// The updates inside a time (`from` to `to`, both counted).
pub fn within(p: &Plant, from: i64, to: i64) -> Vec<&Progress> {
    p.progress
        .iter()
        .filter(|u| u.at >= from && u.at <= to)
        .collect()
}

/// A measurement's readings inside a time, oldest first, as (when, value).
pub fn readings(p: &Plant, m: Measure, from: i64, to: i64) -> Vec<(i64, f64)> {
    within(p, from, to)
        .into_iter()
        .filter_map(|u| m.of(u).map(|v| (u.at, v)))
        .collect()
}

/// What changed in a measurement inside a time: (first, latest, latest − first). None with no reading.
pub fn change(p: &Plant, m: Measure, from: i64, to: i64) -> Option<(f64, f64, f64)> {
    let r = readings(p, m, from, to);
    let (first, last) = (r.first()?.1, r.last()?.1);
    Some((first, last, ((last - first) * 10.0).round() / 10.0))
}

/// The chart's chips: measurements with two readings or more in the time.
pub fn chartable(p: &Plant, from: i64, to: i64) -> Vec<Measure> {
    Measure::ALL
        .into_iter()
        .filter(|m| readings(p, *m, from, to).len() >= 2)
        .collect()
}

/// A chart spoken as its readings ("Height: 58 cm on 1 June, 82 cm on 2 December").
pub fn spoken(
    m: Measure,
    readings: &[(i64, f64)],
    metric: bool,
    date: impl Fn(i64) -> String,
) -> String {
    let parts: Vec<String> = readings
        .iter()
        .map(|(at, v)| format!("{} on {}", m.shown(*v, metric), date(*at)))
        .collect();
    format!("{}: {}", m.name(), parts.join(", "))
}

/// The latest health and how many updates there are ("Last update 2 December · 6 updates" on the screen).
pub fn summary(p: &Plant) -> (Option<Health>, Option<i64>, usize) {
    let health = p.progress.iter().rev().find_map(|u| Health::of(&u.health));
    (health, p.progress.last().map(|u| u.at), p.progress.len())
}

/// A report's "Over" choices, as days back from today (None: everything).
pub const OVER: [(&str, Option<i64>); 5] = [
    ("A month", Some(30)),
    ("3 months", Some(91)),
    ("6 months", Some(182)),
    ("A year", Some(365)),
    ("Everything", None),
];

/// The care counts a report shows for a time.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CareCounts {
    /// Watered.
    pub watered: usize,
    /// Of those, done on or before the day it was due.
    pub on_time: usize,
    /// Fed.
    pub fed: usize,
    /// Turned.
    pub turned: usize,
    /// Misted.
    pub misted: usize,
    /// Skipped for rain (or skipped by hand).
    pub skipped: usize,
}

impl CareCounts {
    /// The share on time, a whole percentage (None when never watered).
    pub fn on_time_percent(&self) -> Option<i64> {
        (self.watered > 0)
            .then(|| ((self.on_time * 100) as f64 / self.watered as f64).round() as i64)
    }
}

/// Counts a plant's care inside a time from its journal. A watering is on time when it comes no more than `every`
/// days after the one before (snoozes count as moved days; a skip counts as done, so the next is measured from it).
pub fn care_counts(p: &Plant, from: i64, to: i64, tz: &TimeZone) -> CareCounts {
    let mut c = CareCounts::default();
    let every = i64::from(p.every(Task::Water));
    let mut prev: Option<i64> = None;
    let mut log: Vec<&LogEntry> = p.log.iter().collect();
    log.sort_by_key(|e| e.at);
    for e in log {
        let inside = e.at >= from && e.at <= to;
        match e.kind.as_str() {
            kind::WATER => {
                if inside {
                    c.watered += 1;
                    let ok = match prev {
                        Some(t) if every > 0 => dates::days(t, e.at, tz) <= every,
                        _ => true,
                    };
                    c.on_time += usize::from(ok);
                }
                prev = Some(e.at);
            }
            kind::SKIPPED => {
                if e.text == Task::Water.name() {
                    prev = Some(e.at);
                }
                c.skipped += usize::from(inside);
            }
            kind::FERTILISE => c.fed += usize::from(inside),
            kind::ROTATE => c.turned += usize::from(inside),
            kind::MIST => c.misted += usize::from(inside),
            _ => {}
        }
    }
    c
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dates::DAY;
    use crate::json;

    fn update(id: &str, at: i64, h: Option<f64>, leaves: Option<f64>, health: &str) -> Progress {
        let mut u = Progress::from_json(
            &json::object(&format!(r#"{{"id":"{id}","at":{at}}}"#)).unwrap(),
            &mut || "x".into(),
        );
        u.height = h;
        u.leaves = leaves;
        u.health = health.into();
        u
    }

    #[test]
    fn an_update_needs_something_in_it() {
        let mut u = update("u", 1, None, None, "");
        assert_eq!(check(&u), Err(Refused::Empty));
        u.note = "  ".into();
        assert_eq!(
            check(&u).unwrap_err().words(),
            "Add a photo, a measurement or a note first"
        );
        u.health = "ok".into();
        assert!(check(&u).is_ok());
        u.photos = (0..6).map(|i| format!("{i}.jpg")).collect();
        assert_eq!(check(&u), Err(Refused::TooManyPhotos));
        let neg = update("n", 1, Some(-1.0), None, "");
        assert_eq!(check(&neg), Err(Refused::Negative));
    }

    #[test]
    fn the_journal_line() {
        let u = update("u", 1, Some(82.0), Some(14.0), "thriving");
        assert_eq!(
            journal_line(&u, true),
            "Progress update: 82 cm, 14 leaves, Thriving"
        );
        assert_eq!(
            journal_line(&u, false),
            "Progress update: 32.3 in, 14 leaves, Thriving"
        );
        assert_eq!(
            journal_line(&update("e", 1, None, Some(1.0), ""), true),
            "Progress update: 1 leaf"
        );
        assert_eq!(
            journal_line(&update("e", 1, None, None, ""), true),
            "Progress update"
        );
    }

    #[test]
    fn saving_puts_photos_on_the_plant_and_moves_the_reminder() {
        let mut p = Plant::new("p", "Monstera", 0);
        p.set_every(Task::Progress, 30);
        let mut u = update("u2", 200, Some(70.0), None, "");
        u.photos = vec!["b.jpg".into()];
        save(&mut p, u, 500);
        save(&mut p, update("u1", 100, Some(58.0), None, ""), 600);
        assert_eq!(
            p.progress.iter().map(|u| u.id.as_str()).collect::<Vec<_>>(),
            vec!["u1", "u2"]
        );
        assert_eq!(p.photos, vec!["b.jpg"]);
        assert_eq!(p.last(Task::Progress), 200);
        // changing one keeps its place
        save(&mut p, update("u2", 200, Some(72.0), None, ""), 700);
        assert_eq!(p.progress.len(), 2);
        assert_eq!(
            change(&p, Measure::Height, 0, 1000),
            Some((58.0, 72.0, 14.0))
        );
        assert!(remove(&mut p, "u1", 800).is_some());
        assert!(remove(&mut p, "u1", 800).is_none());
        assert_eq!(p.photos, vec!["b.jpg"]);
    }

    #[test]
    fn changes_charts_and_words() {
        let mut p = Plant::new("p", "Monstera", 0);
        p.progress = vec![
            update("a", 10 * DAY, Some(58.0), Some(9.0), "ok"),
            update("b", 100 * DAY, Some(70.5), None, ""),
            update("c", 180 * DAY, Some(82.0), Some(14.0), "thriving"),
        ];
        assert_eq!(
            change(&p, Measure::Height, 0, 200 * DAY),
            Some((58.0, 82.0, 24.0))
        );
        assert_eq!(
            change(&p, Measure::Height, 50 * DAY, 200 * DAY).map(|c| c.2),
            Some(11.5)
        );
        assert_eq!(change(&p, Measure::Spread, 0, 200 * DAY), None);
        assert_eq!(
            chartable(&p, 0, 200 * DAY),
            vec![Measure::Height, Measure::Leaves]
        );
        assert_eq!(chartable(&p, 50 * DAY, 200 * DAY), vec![Measure::Height]);
        assert_eq!(Measure::Height.change(24.0, true), "+24 cm");
        assert_eq!(Measure::Leaves.change(5.0, true), "+5");
        let r = readings(&p, Measure::Height, 0, 120 * DAY);
        assert_eq!(
            spoken(Measure::Height, &r, true, |at| format!("day {}", at / DAY)),
            "Height: 58 cm on day 10, 70.5 cm on day 100"
        );
        let (h, last, n) = summary(&p);
        assert_eq!((h, last, n), (Some(Health::Thriving), Some(180 * DAY), 3));
    }

    #[test]
    fn on_time_counts() {
        let tz = TimeZone::get("Australia/Brisbane").unwrap();
        let mut p = Plant::new("p", "Basil", 0);
        p.set_every(Task::Water, 3);
        let e = |k: &str, day: i64, text: &str| {
            LogEntry::new(&format!("{k}{day}"), k, day * DAY + 3_600_000, "", text)
        };
        p.log = vec![
            e(kind::WATER, 0, ""),
            e(kind::WATER, 3, ""), // on time
            e(kind::WATER, 8, ""), // late
            e(kind::SKIPPED, 11, "Water"),
            e(kind::WATER, 14, ""), // on time (the skip counts as done)
            e(kind::FERTILISE, 14, ""),
            e(kind::ROTATE, 15, ""),
        ];
        let c = care_counts(&p, 0, 20 * DAY, &tz);
        assert_eq!(
            (c.watered, c.on_time, c.fed, c.turned, c.skipped),
            (4, 3, 1, 1, 1)
        );
        assert_eq!(c.on_time_percent(), Some(75));
        assert_eq!(CareCounts::default().on_time_percent(), None);
    }

    #[test]
    fn the_journal_view_mixes_both_newest_first() {
        let mut p = Plant::new("p", "P", 0);
        p.log = vec![
            LogEntry::new("l1", kind::WATER, 5, "", ""),
            LogEntry::new("l2", kind::NOTE, 20, "", ""),
        ];
        p.progress = vec![update("u", 10, None, None, "ok")];
        let j = journal(&p);
        assert_eq!(
            j.iter().map(JournalItem::at).collect::<Vec<_>>(),
            vec![20, 10, 5]
        );
    }
}
