//! The daily care reminder (0.20.4's `Reminders`, handover §6.2): one notification a day at Settings ›
//! Notifications' time (7 am to start), on channel `plants_care` ("Plant care"), titled "3 plants need care today"
//! with a line per task, and two buttons: **All done** (every task in it logged as you, each schedule moved on,
//! synced soon; the notification goes) and **Snooze till tomorrow** (those tasks put off a day). A tap opens Today.
//! It's planned with Plenty Core's reminders (set again after a restart by the shell) from what's due when it's
//! planned, and planned again after every change and after the morning's weather and sensors come in. Away mode
//! pauses it (not the schedule); nothing due, nothing shown.

use plants::care::{self, Due};
use plants::library::Library;
use plenty_shell::remind::{Button, Reminder};

use crate::keep::{Kept, Problem};
use crate::phone::{minutes, today, Phone};
use crate::views;

/// The channel (0.20.4's).
pub const CHANNEL: &str = "plants_care";
/// Its name.
pub const CHANNEL_NAME: &str = "Plant care";
/// What it's for.
pub const CHANNEL_LINE: &str = "What needs watering and care today";
/// The reminder's id in the plan.
pub const ID: &str = "daily";
/// Its notification number.
pub const NOTE: i32 = 4210;
/// Where a tap opens.
pub const OPEN_TODAY: &str = "today";
/// The All done button.
pub const ALL_DONE: &str = "all_done";
/// The Snooze till tomorrow button.
pub const SNOOZE: &str = "snooze_tomorrow";

/// A notification shown now (Show today's reminder now).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Notice {
    /// Its number.
    pub id: i32,
    /// Its channel.
    pub channel: String,
    /// Its title.
    pub title: String,
    /// Its words.
    pub text: String,
    /// Buttons: (id, words).
    pub actions: Vec<(String, String)>,
    /// Where a tap opens.
    pub tap: String,
}

/// What's due and counted right now, across every home.
pub fn due_now(k: &Kept, phone: &dyn Phone, lib: &Library) -> Vec<Due> {
    views::due_all(k, phone, lib)
        .into_iter()
        .filter(|d| !d.skipped)
        .collect()
}

/// The reminder's words now, or None when nothing's due (or Away mode is on).
pub fn words(k: &Kept, phone: &dyn Phone, lib: &Library) -> Option<(String, String)> {
    if care::away(k.number("away_until", 0), phone.now()) {
        return None;
    }
    let due = due_now(k, phone, lib);
    let (title, lines) = care::reminder(&due)?;
    Some((title, lines.join("\n")))
}

fn buttons() -> Vec<Button> {
    vec![
        Button::new(ALL_DONE, "All done"),
        Button::new(SNOOZE, "Snooze till tomorrow"),
    ]
}

/// The next time the reminder is due (ms): today at its time if that's still to come, else tomorrow's.
pub fn next_at(k: &Kept, phone: &dyn Phone) -> i64 {
    let at = k.number("remind_at", 7 * 60);
    let start = plants::dates::start_of_day(phone.now(), &crate::phone::tz(phone));
    let today_at = start + at * 60_000;
    let shown_today = k.state.reminded == today(phone).to_string();
    if minutes(phone) < at && !shown_today {
        today_at
    } else {
        // the next day's start, then the time (a day isn't always 24 hours)
        plants::dates::start_of_day(
            start + plants::dates::DAY + 7_200_000,
            &crate::phone::tz(phone),
        ) + at * 60_000
    }
}

/// The phone as it will be at a later moment (what's due when the reminder shows).
struct At<'a> {
    phone: &'a dyn Phone,
    at: i64,
}

impl Phone for At<'_> {
    fn now(&self) -> i64 {
        self.at
    }
    fn zone(&self) -> String {
        self.phone.zone()
    }
    fn seed(&self) -> Vec<u8> {
        self.phone.seed()
    }
    fn app_dir(&self) -> Option<std::path::PathBuf> {
        self.phone.app_dir()
    }
    fn country(&self) -> String {
        self.phone.country()
    }
}

/// Plans the reminder again (or none when it's off). Its words are tomorrow's as known now; planned again as things
/// change.
pub fn plan(k: &Kept, phone: &dyn Phone, lib: &Library) {
    if !k.flag("remind") {
        phone.plan_reminders(&[]);
        return;
    }
    let at = next_at(k, phone);
    // what will be due when it shows
    let (title, text) = words(k, &At { phone, at }, lib).unwrap_or_default();
    if title.is_empty() {
        phone.plan_reminders(&[]);
        return;
    }
    let mut r = Reminder::new(ID, at, NOTE);
    r.title = title;
    r.text = text;
    r.channel = CHANNEL.into();
    r.open = OPEN_TODAY.into();
    r.buttons = buttons();
    phone.plan_reminders(&[r]);
}

/// The reminder came (the shell showed it): noted for today, and the next one planned.
pub fn shown(k: &mut Kept, phone: &dyn Phone, lib: &Library) -> Result<(), Problem> {
    k.state.reminded = today(phone).to_string();
    k.save_state()?;
    plan(k, phone, lib);
    Ok(())
}

/// Show today's reminder now (Settings › Notifications): the reminder, or why there's none.
pub fn show_now(k: &Kept, phone: &dyn Phone, lib: &Library) -> String {
    if !phone.notifications_allowed() {
        return "Notifications are off for Plants. Allow them first.".into();
    }
    if care::away(k.number("away_until", 0), phone.now()) {
        return "Away mode is on, so reminders are paused.".into();
    }
    match words(k, phone, lib) {
        Some((title, text)) => {
            phone.show(&Notice {
                id: NOTE,
                channel: CHANNEL.into(),
                title,
                text,
                actions: buttons().into_iter().map(|b| (b.id, b.label)).collect(),
                tap: OPEN_TODAY.into(),
            });
            "Today's reminder is showing".into()
        }
        None if k.plants.iter().any(|p| p.is_growing()) => "Nothing needs care today.".into(),
        None => "Add a plant first.".into(),
    }
}

/// A button on the reminder: All done or Snooze till tomorrow. The words to say, if any.
pub fn button(
    k: &mut Kept,
    phone: &dyn Phone,
    lib: &Library,
    action: &str,
    by: &str,
) -> Result<Option<String>, Problem> {
    let due = due_now(k, phone, lib);
    let said = match action {
        ALL_DONE => {
            for d in &due {
                crate::act::done(k, phone, &d.plant_id, d.task, by)?;
            }
            Some(format!(
                "Logged {} {}",
                due.len(),
                if due.len() == 1 { "task" } else { "tasks" }
            ))
        }
        SNOOZE => {
            for d in &due {
                crate::act::snooze(k, phone, &d.plant_id, d.task, 1)?;
            }
            Some("Snoozed till tomorrow".into())
        }
        _ => None,
    };
    if said.is_some() {
        phone.hide(NOTE);
        plan(k, phone, lib);
    }
    Ok(said)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::act;
    use crate::fake::Fake;
    use plants::model::Task;

    #[test]
    fn all_done_and_snooze() {
        let t = tempfile::tempdir().unwrap();
        let f = Fake::new(t.path().to_path_buf());
        let mut k = Kept::open(&f).unwrap();
        let lib = Library::built_in();
        assert!(words(&k, &f, &lib).is_none());
        let h = act::add_home(&mut k, &f, "Home").unwrap();
        let p = act::add_plant(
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
        act::set_every(&mut k, &f, &p, Task::Water, 2).unwrap();
        // made two days ago, never watered: due
        let mut pl = k.plant(&p).unwrap().clone();
        pl.created = f.now() - 3 * 86_400_000;
        k.save_plant(pl, f.now()).unwrap();
        let (title, text) = words(&k, &f, &lib).unwrap();
        assert_eq!(title, "1 plant needs care today");
        assert!(text.contains("Basil"));
        assert_eq!(show_now(&k, &f, &lib), "Today's reminder is showing");
        let said = button(&mut k, &f, &lib, ALL_DONE, "").unwrap();
        assert_eq!(said.as_deref(), Some("Logged 1 task"));
        assert!(words(&k, &f, &lib).is_none());
        // 7 am tomorrow (it's noon now)
        let at = next_at(&k, &f);
        assert!(at > f.now() && at - f.now() < 86_400_000);
    }
}
