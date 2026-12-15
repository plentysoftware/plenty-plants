//! The recycle bin's entries (0.20.4's kinds, kept for Plenty Core's bin and its takeover of 0.20.4's bin): a plant
//! (`plant`, its whole JSON), a home (`plant_home`: the home and which plants were in it, so putting it back brings
//! them back into it), and, new, a progress update (`plant_progress`). Things stay 30 days (Plenty Core's bin).
//! Something put back is this phone's own again: if it was on Plenty Connect, it goes up as new.

use serde_json::{json, Value};

use crate::care::touch;
use crate::json::{self, Obj};
use crate::model::{Home, Plant, Progress, Remote};

/// A plant's kind in the bin.
pub const PLANT: &str = "plant";
/// A home's kind in the bin.
pub const HOME: &str = "plant_home";
/// A progress update's kind in the bin (new).
pub const PROGRESS: &str = "plant_progress";

/// What goes in the bin: its kind, title, line and data.
#[derive(Debug, Clone, PartialEq)]
pub struct Binned {
    /// [`PLANT`], [`HOME`] or [`PROGRESS`].
    pub kind: &'static str,
    /// The bin's title.
    pub title: String,
    /// The line under it.
    pub detail: String,
    /// What's needed to put it back.
    pub data: String,
}

/// A plant going to the bin: titled by its name, with its scientific name (or status) under it.
pub fn plant(p: &Plant) -> Binned {
    Binned {
        kind: PLANT,
        title: p.name.clone(),
        detail: if p.scientific.is_empty() {
            p.status.clone()
        } else {
            p.scientific.clone()
        },
        data: Value::Object(p.to_json()).to_string(),
    }
}

fn own_again(r: &Remote) -> Remote {
    Remote {
        share: r.share.clone(),
        ..Remote::default()
    }
}

/// A plant put back: this phone's own again.
pub fn restore_plant(data: &str, now: i64) -> Option<Plant> {
    let o = json::object(data)?;
    let mut p = Plant::from_json(&o, now, &mut || format!("back-{now}"));
    p.remote = own_again(&p.remote);
    p.view_only = false;
    Some(p)
}

/// A home going to the bin, with the plants that were in it (they stay, with no home, touched). Returns the bin
/// entry; `plants` are changed in place.
pub fn home(h: &Home, plants: &mut [Plant], now: i64) -> Binned {
    let mut inside = Vec::new();
    for p in plants.iter_mut().filter(|p| p.home_id == h.id) {
        inside.push(json!({"id": p.id, "spot": p.spot_id}));
        p.home_id.clear();
        p.spot_id.clear();
        touch(p, now);
    }
    Binned {
        kind: HOME,
        title: h.name.clone(),
        detail: h.place.clone(),
        data: json!({"home": Value::Object(h.to_json()), "plants": inside}).to_string(),
    }
}

/// A home put back (this phone's own again, changed now), and its plants that are still without a home moved back
/// into it (with their spot when it's still there; touched).
pub fn restore_home(data: &str, plants: &mut [Plant], now: i64) -> Option<Home> {
    let o = json::object(data)?;
    let mut h = Home::from_json(json::obj(&o, "home")?, now, &mut || format!("back-{now}"));
    h.remote = own_again(&h.remote);
    h.changed = now;
    for e in json::objects(&o, "plants") {
        let id = json::text(e, "id");
        let spot = json::text(e, "spot");
        if let Some(p) = plants
            .iter_mut()
            .find(|p| p.id == id && p.home_id.is_empty())
        {
            p.home_id = h.id.clone();
            p.spot_id = if h.spot(&spot).is_some() {
                spot
            } else {
                String::new()
            };
            touch(p, now);
        }
    }
    Some(h)
}

/// A progress update going to the bin: "Progress update" with the plant's name under it.
pub fn progress(p: &Plant, u: &Progress) -> Binned {
    Binned {
        kind: PROGRESS,
        title: "Progress update".into(),
        detail: p.name.clone(),
        data: json!({"plant": p.id, "update": Value::Object(u.to_json())}).to_string(),
    }
}

/// A progress update put back on its plant (None when the plant isn't here any more).
pub fn restore_progress(data: &str, plants: &mut [Plant], now: i64) -> Option<()> {
    let o: Obj = json::object(data)?;
    let id = json::text(&o, "plant");
    let u = Progress::from_json(json::obj(&o, "update")?, &mut || format!("back-{now}"));
    let p = plants.iter_mut().find(|p| p.id == id)?;
    crate::progress::save(p, u, now);
    Some(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Spot;

    #[test]
    fn a_plant_comes_back_as_this_phones_own() {
        let mut p = Plant::new("p", "Fern", 0);
        p.remote = Remote {
            remote: "x.p".into(),
            rev: 4,
            dirty: true,
            owner: "Sarah".into(),
            share: "household".into(),
        };
        p.view_only = true;
        let b = plant(&p);
        assert_eq!(
            (b.kind, b.title.as_str(), b.detail.as_str()),
            (PLANT, "Fern", "growing")
        );
        let back = restore_plant(&b.data, 9).unwrap();
        assert_eq!(
            back.remote,
            Remote {
                share: "household".into(),
                ..Remote::default()
            }
        );
        assert!(!back.view_only);
        assert!(restore_plant("nope", 9).is_none());
    }

    #[test]
    fn a_home_brings_its_plants_back() {
        let mut h = Home::new("h", "Home", 0);
        h.place = "Bohle Plains".into();
        h.spots = vec![Spot::new("s1", "Lounge")];
        let mut a = Plant::new("a", "A", 0);
        a.home_id = "h".into();
        a.spot_id = "s1".into();
        let mut b = Plant::new("b", "B", 0);
        b.home_id = "h".into();
        b.spot_id = "gone".into();
        let mut c = Plant::new("c", "C", 0);
        c.home_id = "other".into();
        let mut plants = vec![a, b, c];
        let binned = home(&h, &mut plants, 50);
        assert_eq!(binned.detail, "Bohle Plains");
        assert!(plants[0].home_id.is_empty() && plants[1].home_id.is_empty());
        assert_eq!(plants[2].home_id, "other");
        // b was moved elsewhere meanwhile: it stays there
        plants[1].home_id = "other".into();
        let back = restore_home(&binned.data, &mut plants, 60).unwrap();
        assert_eq!(back.id, "h");
        assert_eq!(back.changed, 60);
        assert_eq!(
            (plants[0].home_id.as_str(), plants[0].spot_id.as_str()),
            ("h", "s1")
        );
        assert_eq!(plants[1].home_id, "other");
    }

    #[test]
    fn a_progress_update_goes_back_on_its_plant() {
        let mut p = Plant::new("p", "Monstera", 0);
        let u = Progress::from_json(
            &json::object(r#"{"id":"u","at":5,"height":10}"#).unwrap(),
            &mut || "x".into(),
        );
        let b = progress(&p, &u);
        assert_eq!((b.kind, b.detail.as_str()), (PROGRESS, "Monstera"));
        p.id = "p".into();
        let mut plants = vec![p];
        assert!(restore_progress(&b.data, &mut plants, 9).is_some());
        assert_eq!(plants[0].progress[0].height, Some(10.0));
        let mut none: Vec<Plant> = Vec::new();
        assert!(restore_progress(&b.data, &mut none, 9).is_none());
    }
}
