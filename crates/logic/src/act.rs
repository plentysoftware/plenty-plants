//! The changes people make (handover §5, §6): homes and spots, plants (added from the care library or as typed,
//! moved, a new status, a cutting, a note, a photo, a follow-up), care done, skipped and snoozed (Today's tick, the
//! reminder's buttons and the widget's done all come here), progress updates, supplies and Away mode. Each change is
//! kept at once and then sent soon (Plenty Connect and your other devices), and the widget is drawn again. Deleting
//! goes to the bin with no question (family answer 36).

use plants::care;
use plants::library::{self, Library};
use plants::model::{kind, status, Home, LogEntry, Plant, Progress, Spot, Supply, Task};
use serde_json::json;

use crate::keep::{Kept, Problem};
use crate::phone::{jobs, tz, Ids, Phone};

/// After a change: sent soon, the widget drawn again.
pub fn changed(phone: &dyn Phone) {
    phone.run_job(jobs::SYNC, true);
    phone.run_job(jobs::OTHER, true);
    phone.widgets_changed();
}

/// Your name in the journal: your Plenty Connect name, else the one in Settings, else "".
pub fn my_name(k: &Kept, connect_name: Option<String>) -> String {
    connect_name
        .filter(|n| !n.trim().is_empty())
        .unwrap_or_else(|| k.words("my_name"))
}

// ------------------------------------------------------------------------------------------------ homes and spots

/// Adds a home (the first one shows on Today).
pub fn add_home(k: &mut Kept, phone: &dyn Phone, name: &str) -> Result<String, Problem> {
    let now = phone.now();
    let id = Ids::new(phone).next();
    let h = Home::new(&id, name.trim(), now);
    k.save_home(h, now)?;
    if k.homes.len() == 1 {
        k.state.home = id.clone();
        k.save_state()?;
    }
    changed(phone);
    Ok(id)
}

/// Saves a home as changed in its form.
pub fn save_home(k: &mut Kept, phone: &dyn Phone, mut h: Home) -> Result<(), Problem> {
    let now = phone.now();
    h.changed = now;
    h.remote.dirty = !h.remote.remote.is_empty() || h.remote.dirty;
    k.save_home(h, now)?;
    changed(phone);
    Ok(())
}

/// Deletes a home (to the bin with which plants were in it).
pub fn delete_home(k: &mut Kept, phone: &dyn Phone, id: &str) -> Result<(), Problem> {
    k.delete_home(id, phone.now())?;
    if k.state.home == id {
        k.state.home = String::new();
        k.save_state()?;
    }
    changed(phone);
    Ok(())
}

/// Adds a spot to a home; its id.
pub fn add_spot(
    k: &mut Kept,
    phone: &dyn Phone,
    home: &str,
    name: &str,
    light: &str,
    outdoors: bool,
) -> Result<String, Problem> {
    let Some(mut h) = k.home(home).cloned() else {
        return Err(Problem("That home isn't here any more.".into()));
    };
    let id = Ids::new(phone).next();
    let mut s = Spot::new(&id, name.trim());
    s.light = light.into();
    s.outdoors = outdoors;
    h.spots.push(s);
    save_home(k, phone, h)?;
    Ok(id)
}

/// Saves a spot as changed.
pub fn save_spot(k: &mut Kept, phone: &dyn Phone, home: &str, s: Spot) -> Result<(), Problem> {
    let Some(mut h) = k.home(home).cloned() else {
        return Ok(());
    };
    match h.spots.iter_mut().find(|x| x.id == s.id) {
        Some(x) => *x = s,
        None => h.spots.push(s),
    }
    save_home(k, phone, h)
}

/// Deletes a spot: its plants stay in the home, with no spot.
pub fn delete_spot(k: &mut Kept, phone: &dyn Phone, home: &str, spot: &str) -> Result<(), Problem> {
    let Some(mut h) = k.home(home).cloned() else {
        return Ok(());
    };
    h.spots.retain(|s| s.id != spot);
    save_home(k, phone, h)?;
    let now = phone.now();
    let moved: Vec<Plant> = k
        .plants
        .iter()
        .filter(|p| p.home_id == home && p.spot_id == spot)
        .cloned()
        .collect();
    for mut p in moved {
        p.spot_id.clear();
        care::touch(&mut p, now);
        k.save_plant(p, now)?;
    }
    Ok(())
}

/// Saves a light meter reading to a spot (its band and lux, now).
pub fn save_light(
    k: &mut Kept,
    phone: &dyn Phone,
    home: &str,
    spot: &str,
    lux: i32,
) -> Result<(), Problem> {
    let Some(h) = k.home(home) else { return Ok(()) };
    let Some(mut s) = h.spot(spot).cloned() else {
        return Ok(());
    };
    s.lux = lux;
    s.lux_at = phone.now();
    s.light = plants::model::Light::of_lux(u32::try_from(lux.max(0)).unwrap_or(0))
        .key()
        .into();
    save_spot(k, phone, home, s)
}

// ------------------------------------------------------------------------------------------------ plants

/// What a new plant starts as.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct NewPlant {
    /// Its name.
    pub name: String,
    /// Its scientific name.
    pub scientific: String,
    /// Its family.
    pub family: String,
    /// The care library entry it follows ("" none: added as typed).
    pub care_key: String,
    /// Its home and spot.
    pub home: String,
    /// Its spot.
    pub spot: String,
    /// `growing`, `wishlist` or `propagating`.
    pub status: String,
    /// The plant it was grown from.
    pub parent: String,
    /// Photos already kept for it (from Identify).
    pub photos: Vec<String>,
}

/// Adds a plant; its id. Its schedule, light and pet safety come from the care library when there's an entry.
pub fn add_plant(
    k: &mut Kept,
    phone: &dyn Phone,
    lib: &Library,
    n: NewPlant,
    by: &str,
) -> Result<String, Problem> {
    let now = phone.now();
    let ids = Ids::new(phone);
    let id = ids.next();
    let mut p = Plant::new(&id, n.name.trim(), now);
    p.scientific = n.scientific.trim().into();
    p.family = n.family;
    p.home_id = n.home;
    p.spot_id = n.spot;
    if !n.status.is_empty() {
        p.status = n.status;
    }
    p.parent_id = n.parent;
    let entry = if n.care_key.is_empty() {
        lib.find(&p.scientific, &p.name)
    } else {
        lib.get(&n.care_key)
    };
    if let Some(e) = entry {
        library::apply_to(&mut p, e);
    }
    p.photos = n.photos;
    p.log
        .push(LogEntry::new(&ids.next(), kind::ADDED, now, by, ""));
    k.save_plant(p, now)?;
    changed(phone);
    Ok(id)
}

/// Saves a plant as changed in its form (or anywhere else).
pub fn save_plant(k: &mut Kept, phone: &dyn Phone, mut p: Plant) -> Result<(), Problem> {
    let now = phone.now();
    care::touch(&mut p, now);
    k.save_plant(p, now)?;
    changed(phone);
    Ok(())
}

fn with_plant(
    k: &mut Kept,
    phone: &dyn Phone,
    id: &str,
    f: impl FnOnce(&mut Plant, i64),
) -> Result<bool, Problem> {
    let Some(mut p) = k.plant(id).cloned() else {
        return Ok(false);
    };
    if p.view_only {
        return Err(Problem("This plant is view only.".into()));
    }
    let now = phone.now();
    f(&mut p, now);
    care::touch(&mut p, now);
    k.save_plant(p, now)?;
    Ok(true)
}

/// Done: a task done now, by `by`.
pub fn done(
    k: &mut Kept,
    phone: &dyn Phone,
    plant: &str,
    t: Task,
    by: &str,
) -> Result<bool, Problem> {
    let id = Ids::new(phone).next();
    let r = with_plant(k, phone, plant, |p, now| care::done(p, t, &id, by, now))?;
    changed(phone);
    Ok(r)
}

/// Skip this time.
pub fn skip(
    k: &mut Kept,
    phone: &dyn Phone,
    plant: &str,
    t: Task,
    by: &str,
) -> Result<bool, Problem> {
    let id = Ids::new(phone).next();
    let r = with_plant(k, phone, plant, |p, now| care::skip(p, t, &id, by, now))?;
    changed(phone);
    Ok(r)
}

/// Snooze for some days.
pub fn snooze(
    k: &mut Kept,
    phone: &dyn Phone,
    plant: &str,
    t: Task,
    days: i64,
) -> Result<bool, Problem> {
    let zone = tz(phone);
    let r = with_plant(k, phone, plant, |p, now| {
        care::snooze(p, t, days, now, &zone)
    })?;
    changed(phone);
    Ok(r)
}

/// How often a task comes round (0 turns it off).
pub fn set_every(
    k: &mut Kept,
    phone: &dyn Phone,
    plant: &str,
    t: Task,
    days: i32,
) -> Result<bool, Problem> {
    let r = with_plant(k, phone, plant, |p, _| p.set_every(t, days.max(0)))?;
    changed(phone);
    Ok(r)
}

/// The water calculator's "Use for a plant": its watering every `days` (warm season), and the pot size when it had
/// none (0.20.4).
pub fn water_from_calculator(
    k: &mut Kept,
    phone: &dyn Phone,
    plant: &str,
    days: i32,
    pot_cm: i32,
) -> Result<bool, Problem> {
    let r = with_plant(k, phone, plant, |p, _| {
        p.set_every(Task::Water, days.max(0));
        if p.pot_cm == 0 {
            p.pot_cm = pot_cm;
        }
    })?;
    changed(phone);
    Ok(r)
}

/// The repot checker's "I've repotted it": repotting logged as done now by `by`, and the new pot size (0 the same
/// pot, fresh mix).
pub fn repotted(
    k: &mut Kept,
    phone: &dyn Phone,
    plant: &str,
    by: &str,
    pot_cm: i32,
) -> Result<bool, Problem> {
    let id = Ids::new(phone).next();
    let r = with_plant(k, phone, plant, |p, now| {
        care::done(p, Task::Repot, &id, by, now);
        if pot_cm > 0 {
            p.pot_cm = pot_cm;
        }
    })?;
    changed(phone);
    Ok(r)
}

/// Moves a plant to a home and spot (logged "Moved").
pub fn move_plant(
    k: &mut Kept,
    phone: &dyn Phone,
    plant: &str,
    home: &str,
    spot: &str,
    by: &str,
) -> Result<bool, Problem> {
    let id = Ids::new(phone).next();
    let place = k
        .home(home)
        .map(|h| {
            let s = h.spot(spot).map(|s| s.name.clone()).unwrap_or_default();
            if s.is_empty() {
                h.name.clone()
            } else {
                format!("{} › {s}", h.name)
            }
        })
        .unwrap_or_default();
    let r = with_plant(k, phone, plant, |p, now| {
        p.home_id = home.into();
        p.spot_id = spot.into();
        care::log_care(
            p,
            None,
            LogEntry::new(&id, kind::MOVED, now, by, &place),
            now,
        );
    })?;
    changed(phone);
    Ok(r)
}

/// Changes a plant's status. A wishlist plant that's "I've got it now" starts its schedule today.
pub fn set_status(k: &mut Kept, phone: &dyn Phone, plant: &str, s: &str) -> Result<bool, Problem> {
    let r = with_plant(k, phone, plant, |p, now| {
        if p.status == status::WISHLIST && s == status::GROWING {
            p.last.clear();
            p.created = now;
        }
        p.status = s.into();
    })?;
    changed(phone);
    Ok(r)
}

/// Adds a cutting of a plant: a new plant grown from it, propagating, in the same spot; its id.
pub fn add_cutting(
    k: &mut Kept,
    phone: &dyn Phone,
    lib: &Library,
    parent: &str,
    by: &str,
) -> Result<Option<String>, Problem> {
    let Some(p) = k.plant(parent).cloned() else {
        return Ok(None);
    };
    let n = NewPlant {
        name: format!("{} cutting", p.name),
        scientific: p.scientific.clone(),
        family: p.family.clone(),
        care_key: p.care_key.clone(),
        home: p.home_id.clone(),
        spot: p.spot_id.clone(),
        status: status::PROPAGATING.into(),
        parent: p.id.clone(),
        photos: Vec::new(),
    };
    add_plant(k, phone, lib, n, by).map(Some)
}

/// Adds a note to the journal.
pub fn add_note(
    k: &mut Kept,
    phone: &dyn Phone,
    plant: &str,
    text: &str,
    by: &str,
) -> Result<bool, Problem> {
    let id = Ids::new(phone).next();
    let r = with_plant(k, phone, plant, |p, now| {
        care::log_care(
            p,
            None,
            LogEntry::new(&id, kind::NOTE, now, by, text.trim()),
            now,
        );
    })?;
    changed(phone);
    Ok(r)
}

/// Adds a photo (already kept) to a plant and its journal.
pub fn add_photo(
    k: &mut Kept,
    phone: &dyn Phone,
    plant: &str,
    name: &str,
    by: &str,
) -> Result<bool, Problem> {
    let id = Ids::new(phone).next();
    let r = with_plant(k, phone, plant, |p, now| {
        p.photos.push(name.into());
        let mut e = LogEntry::new(&id, kind::PHOTO, now, by, "");
        e.photo = name.into();
        care::log_care(p, None, e, now);
    })?;
    changed(phone);
    Ok(r)
}

/// Sets a Diagnose follow-up: check again in `days` days, and why (logged as a diagnosis).
pub fn follow_up(
    k: &mut Kept,
    phone: &dyn Phone,
    plant: &str,
    days: i64,
    why: &str,
    by: &str,
) -> Result<bool, Problem> {
    let id = Ids::new(phone).next();
    let zone = tz(phone);
    let r = with_plant(k, phone, plant, |p, now| {
        p.check_at =
            plants::dates::start_of_day(now, &zone) + days * plants::dates::DAY + 3_600_000;
        p.check_why = why.into();
        care::log_care(
            p,
            None,
            LogEntry::new(&id, kind::DIAGNOSE, now, by, why),
            now,
        );
    })?;
    changed(phone);
    Ok(r)
}

/// A follow-up answered "It's looking better": checked off.
pub fn follow_up_better(
    k: &mut Kept,
    phone: &dyn Phone,
    plant: &str,
    by: &str,
) -> Result<bool, Problem> {
    done(k, phone, plant, Task::Check, by)
}

/// Saves a progress update (new or changed). Refused with the words when it has nothing in it.
pub fn save_progress(
    k: &mut Kept,
    phone: &dyn Phone,
    plant: &str,
    mut u: Progress,
) -> Result<(), Problem> {
    plants::progress::check(&u).map_err(|r| Problem(r.words().into()))?;
    if u.id.is_empty() {
        u.id = Ids::new(phone).next();
    }
    with_plant(k, phone, plant, |p, now| {
        plants::progress::save(p, u, now);
        p.set_last(Task::Progress, now);
        p.clear_snooze(Task::Progress);
    })?;
    changed(phone);
    Ok(())
}

/// Deletes a progress update (to the bin).
pub fn delete_progress(
    k: &mut Kept,
    phone: &dyn Phone,
    plant: &str,
    update: &str,
) -> Result<(), Problem> {
    k.delete_progress(plant, update, phone.now())?;
    changed(phone);
    Ok(())
}

/// Deletes a plant (to the bin).
pub fn delete_plant(k: &mut Kept, phone: &dyn Phone, plant: &str) -> Result<(), Problem> {
    k.delete_plant(plant, phone.now())?;
    changed(phone);
    Ok(())
}

/// Brings something back from the bin.
pub fn bring_back(
    k: &mut Kept,
    phone: &dyn Phone,
    collection: &str,
    id: &str,
) -> Result<bool, Problem> {
    let r = k.put_back(collection, id, phone.now())?;
    changed(phone);
    Ok(r)
}

// ------------------------------------------------------------------------------------------------ supplies, away

/// Saves a supply (new when its id is empty).
pub fn save_supply(k: &mut Kept, phone: &dyn Phone, mut s: Supply) -> Result<(), Problem> {
    if s.id.is_empty() {
        s.id = Ids::new(phone).next();
    }
    k.save_supply(s, phone.now())
}

/// Away mode until a time (0: I'm home).
pub fn set_away(k: &mut Kept, phone: &dyn Phone, until: i64) -> Result<(), Problem> {
    k.set("away_until", json!(until))?;
    phone.widgets_changed();
    Ok(())
}

/// The plant sitter note (sent through the share sheet): each plant in each home, with its care.
pub fn sitter_note(k: &Kept, until_words: &str) -> String {
    let mut out = format!("Plant care while I'm away (until {until_words})\n");
    for h in &k.homes {
        let mine: Vec<&Plant> = k
            .plants
            .iter()
            .filter(|p| p.home_id == h.id && p.is_growing())
            .collect();
        if mine.is_empty() {
            continue;
        }
        out.push_str(&format!("\n{}\n", h.name));
        for p in mine {
            let spot = h
                .spot(&p.spot_id)
                .map(|s| s.name.clone())
                .unwrap_or_default();
            let mut line = format!("- {}", p.name);
            if !spot.is_empty() {
                line.push_str(&format!(" ({spot})"));
            }
            let w = p.every(Task::Water);
            if w > 0 {
                line.push_str(&format!(": water every {w} days"));
            }
            if p.is_toxic() {
                line.push_str(". Toxic to pets");
            }
            out.push_str(&line);
            out.push('\n');
        }
    }
    out
}

/// Reset all settings: Plants' and the shared ones back to how they start (plants and homes are left alone; the
/// sources' choices and keys too).
pub fn reset_settings(k: &mut Kept) -> Result<(), Problem> {
    k.state.settings.retain(|key, _| {
        key.starts_with("on_") || key.starts_with("order_") || key.starts_with("ai_")
    });
    k.state.shared = plenty_ui::shared::Shared::default();
    k.save_state()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fake::Fake;

    #[test]
    fn a_home_a_plant_and_its_care() {
        let t = tempfile::tempdir().unwrap();
        let f = Fake::new(t.path().to_path_buf());
        let mut k = Kept::open(&f).unwrap();
        let lib = Library::built_in();
        let h = add_home(&mut k, &f, " Home ").unwrap();
        assert_eq!(k.state.home, h);
        let s = add_spot(&mut k, &f, &h, "Lounge", "medium", false).unwrap();
        let p = add_plant(
            &mut k,
            &f,
            &lib,
            NewPlant {
                name: "Monstera".into(),
                scientific: "Monstera deliciosa".into(),
                home: h.clone(),
                spot: s.clone(),
                ..NewPlant::default()
            },
            "",
        )
        .unwrap();
        let plant = k.plant(&p).unwrap();
        assert_eq!(plant.care_key, "monstera");
        assert!(plant.every(Task::Water) > 0);
        assert!(done(&mut k, &f, &p, Task::Water, "").unwrap());
        assert_eq!(k.plant(&p).unwrap().last(Task::Water), f.now());
        assert!(f.jobs.borrow().contains(&"sync".to_string()));
        let c = add_cutting(&mut k, &f, &lib, &p, "").unwrap().unwrap();
        assert_eq!(k.plant(&c).unwrap().parent_id, p);
        assert_eq!(k.plant(&c).unwrap().status, status::PROPAGATING);
        delete_spot(&mut k, &f, &h, &s).unwrap();
        assert_eq!(k.plant(&p).unwrap().spot_id, "");
        let mut u = Progress::from_json(&plants::json::object("{}").unwrap(), &mut String::new);
        assert!(save_progress(&mut k, &f, &p, u.clone()).is_err());
        u.height = Some(40.0);
        save_progress(&mut k, &f, &p, u).unwrap();
        assert_eq!(k.plant(&p).unwrap().progress.len(), 1);
        assert!(sitter_note(&k, "22 December").contains("- Monstera: water every"));
        set_away(&mut k, &f, f.now() + 86_400_000).unwrap();
        assert!(care::away(k.number("away_until", 0), f.now()));
    }
}
