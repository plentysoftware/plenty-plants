//! Every form as a full screen (handover §6.3): labelled boxes and pickers and one Save pinned at the bottom; leaving
//! with changes asks "Save your changes?" once; red rows at the bottom behind a dialog. Edit a plant, Add a plant, a
//! home, a spot, a supply, a progress update (§6.5), Add a source, and the two scans' questions: Identify (photos and
//! their parts) and Diagnose (which plant, photos, about it, what you noticed). Identify and Diagnose run away from
//! the screen, then their results open.

use std::cell::RefCell;
use std::collections::BTreeSet;
use std::rc::Rc;
use std::sync::Arc;

use plants::model::{status, toxicity, Climate, Light, Progress, Spot, Supply};
use plants_logic::{act, sources, views};
use slint::{ComponentHandle, ModelRc, SharedString, VecModel};

use crate::{
    confirm, go_back, lib, menu, on, pages, push, say, screens, take, AppPhone, FField, Place,
    PlantsWindow, Ui,
};

/// What the form is for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Kind {
    /// Edit a plant (its id).
    Plant(String),
    /// Add a plant.
    NewPlant,
    /// A home (its id, "" new).
    Home(String),
    /// A spot in a home (home id, spot id "" new).
    Spot(String, String),
    /// A supply (its id, "" new).
    Supply(String),
    /// A progress update (plant id, update id "" new).
    Progress(String, String),
    /// Identify.
    Identify,
    /// Diagnose.
    Diagnose,
    /// Add (or change) a source in an area (area, source id "" new).
    Source(String, String),
}

/// One field.
#[derive(Debug, Clone, Default)]
pub(crate) struct Field {
    pub(crate) id: &'static str,
    pub(crate) kind: i32,
    pub(crate) label: String,
    pub(crate) text: String,
    pub(crate) value: String,
    pub(crate) on: bool,
    pub(crate) options: Vec<String>,
    pub(crate) chosen: i32,
    pub(crate) picks: Vec<bool>,
    pub(crate) line: String,
    pub(crate) problem: String,
    pub(crate) hint: String,
}

/// A photo on a form: its bytes, its line (a part, "Whole plant") and its picture.
#[derive(Clone)]
pub(crate) struct Photo {
    pub(crate) bytes: Vec<u8>,
    pub(crate) caption: String,
    pub(crate) image: slint::Image,
}

/// An open form.
#[derive(Clone)]
pub(crate) struct Form {
    pub(crate) kind: Kind,
    pub(crate) title: String,
    pub(crate) save: String,
    pub(crate) fields: Vec<Field>,
    pub(crate) photos: Vec<Photo>,
    /// Photos already kept (a progress update being changed).
    pub(crate) kept: Vec<String>,
    /// What it held as it opened.
    pub(crate) print: String,
    /// Picked values that aren't words (a care library key, a home, a spot, a sensor, a time, a town).
    pub(crate) picked: std::collections::BTreeMap<String, String>,
}

impl Form {
    fn new(kind: Kind, title: &str, save: &str) -> Form {
        Form {
            kind,
            title: title.into(),
            save: save.into(),
            fields: Vec::new(),
            photos: Vec::new(),
            kept: Vec::new(),
            print: String::new(),
            picked: Default::default(),
        }
    }
    fn f(&self, id: &str) -> Option<&Field> {
        self.fields.iter().find(|f| f.id == id)
    }
    fn fm(&mut self, id: &str) -> Option<&mut Field> {
        self.fields.iter_mut().find(|f| f.id == id)
    }
    fn text(&self, id: &str) -> String {
        self.f(id)
            .map(|f| f.text.trim().to_string())
            .unwrap_or_default()
    }
    fn chosen(&self, id: &str) -> i32 {
        self.f(id).map_or(-1, |f| f.chosen)
    }
    fn on(&self, id: &str) -> bool {
        self.f(id).is_some_and(|f| f.on)
    }
    fn printed(&self) -> String {
        let mut s: String = self
            .fields
            .iter()
            .map(|f| {
                format!(
                    "{}|{}|{}|{}|{:?}\n",
                    f.text, f.value, f.on, f.chosen, f.picks
                )
            })
            .collect();
        s.push_str(&format!(
            "{}{:?}{:?}",
            self.photos.len(),
            self.kept,
            self.picked
        ));
        s
    }
}

fn field(id: &'static str, kind: i32, label: &str) -> Field {
    Field {
        id,
        kind,
        label: label.into(),
        chosen: -1,
        ..Field::default()
    }
}

fn words(id: &'static str, label: &str, text: &str) -> Field {
    Field {
        text: text.into(),
        ..field(id, 0, label)
    }
}

fn number(id: &'static str, label: &str, text: &str) -> Field {
    Field {
        text: text.into(),
        ..field(id, 1, label)
    }
}

fn long(id: &'static str, label: &str, text: &str) -> Field {
    Field {
        text: text.into(),
        ..field(id, 9, label)
    }
}

fn row(id: &'static str, label: &str, value: &str) -> Field {
    Field {
        value: value.into(),
        ..field(id, 2, label)
    }
}

fn switch(id: &'static str, label: &str, on: bool, line: &str) -> Field {
    Field {
        on,
        line: line.into(),
        ..field(id, 3, label)
    }
}

fn chips(id: &'static str, label: &str, options: &[&str], chosen: i32) -> Field {
    Field {
        options: options.iter().map(|s| s.to_string()).collect(),
        chosen,
        ..field(id, 4, label)
    }
}

fn many(id: &'static str, label: &str, options: Vec<String>, picks: Vec<bool>) -> Field {
    Field {
        options,
        picks,
        ..field(id, 8, label)
    }
}

fn note(text: &str) -> Field {
    field("note", 5, text)
}

fn red(id: &'static str, label: &str) -> Field {
    field(id, 6, label)
}

fn photos_field(label: &str, add: &str, line: &str) -> Field {
    Field {
        value: add.into(),
        line: line.into(),
        on: true,
        ..field("photos", 7, label)
    }
}

fn num_text(v: Option<f64>, metric: bool, length: bool) -> String {
    match v {
        None => String::new(),
        Some(cm) if length && !metric => plants::units::one_decimal(cm / 2.54),
        Some(x) => plants::units::one_decimal(x),
    }
}

fn parse_num(s: &str) -> Option<f64> {
    s.trim()
        .replace(',', ".")
        .parse::<f64>()
        .ok()
        .filter(|x| x.is_finite() && *x >= 0.0)
}

/// Shows the open form.
pub(crate) fn show(win: &PlantsWindow, st: &Ui) {
    let Some(f) = &st.form else { return };
    win.set_f_title(f.title.clone().into());
    win.set_f_save_label(f.save.clone().into());
    win.set_f_has_menu(false);
    let fields: Vec<FField> = f
        .fields
        .iter()
        .map(|x| FField {
            kind: x.kind,
            label: x.label.clone().into(),
            text: x.text.clone().into(),
            value: x.value.clone().into(),
            on: if x.kind == 7 {
                f.photos.len() + f.kept.len() < 5
            } else {
                x.on
            },
            options: crate::strings(x.options.clone()),
            chosen: x.chosen,
            picks: ModelRc::new(VecModel::from(x.picks.clone())),
            line: x.line.clone().into(),
            problem: x.problem.clone().into(),
            photos: ModelRc::new(VecModel::from(if x.kind == 7 {
                f.photos.iter().map(|p| p.image.clone()).collect::<Vec<_>>()
            } else {
                Vec::new()
            })),
            captions: crate::strings(if x.kind == 7 {
                f.photos.iter().map(|p| p.caption.clone()).collect()
            } else {
                Vec::new()
            }),
            hint: x.hint.clone().into(),
            per: chips_per(&x.options),
        })
        .collect();
    win.set_f_fields(ModelRc::new(VecModel::from(fields)));
}

/// How many chips go on a line so that every line fits a phone's width: a chip is about 7.2 dp a letter plus 34 dp
/// of padding, 6 dp apart (measured on the Pixel 9a), with room to spare for a larger text size; at least one.
fn chips_per(labels: &[String]) -> i32 {
    const ROOM: f32 = 412.0 - 40.0;
    let width = |l: &String| l.chars().count() as f32 * 8.0 + 34.0;
    let fits = |per: usize| {
        labels
            .chunks(per)
            .all(|c| c.iter().map(width).sum::<f32>() + 6.0 * (c.len() as f32 - 1.0) <= ROOM)
    };
    let most = labels.len().clamp(1, 4);
    (1..=most).rev().find(|n| fits(*n)).unwrap_or(1) as i32
}

fn open(win: &PlantsWindow, st: &mut Ui, mut f: Form) {
    f.print = f.printed();
    let here = st.here.clone();
    st.places.push(here);
    st.form = Some(f);
    show(win, st);
    win.set_message(SharedString::new());
    win.set_screen(13);
}

// ------------------------------------------------------------------------------------------------ the forms

fn safety_index(p: &plants::model::Plant) -> i32 {
    match p.toxicity.as_str() {
        toxicity::TOXIC => 0,
        toxicity::SAFE => 1,
        _ => 2,
    }
}

pub(crate) const LIGHTS: [&str; 4] = ["Low light", "Medium light", "Bright, indirect", "Full sun"];

fn light_index(key: &str) -> i32 {
    Light::of(key)
        .and_then(|l| Light::ALL.iter().position(|x| *x == l))
        .map_or(-1, |i| i as i32)
}

/// Edit a plant.
pub(crate) fn open_plant_form(win: &PlantsWindow, st: &mut Ui, phone: &dyn AppPhone, id: &str) {
    let Some(p) = st.t().plant(id).cloned() else {
        return;
    };
    let metric = views::units(&st.t(), phone).metric;
    let mut f = Form::new(Kind::Plant(id.into()), "Edit a plant", "Save");
    let care = lib()
        .get(&p.care_key)
        .map(|e| e.name.clone())
        .unwrap_or_else(|| "None".into());
    let sensor = if p.sensor.is_empty() {
        "No sensor".to_string()
    } else {
        p.sensor.clone()
    };
    f.fields = vec![
        words("name", "Name", &p.name),
        words("sci", "Scientific name", &p.scientific),
        row("care", "Care from", &care),
        chips(
            "safety",
            "Pet safety",
            &["Toxic", "Safe", "Not known"],
            safety_index(&p),
        ),
        chips(
            "light",
            "Light it needs",
            &LIGHTS,
            light_index(&p.light_need),
        ),
        number(
            "pot",
            if metric {
                "Pot size (cm across the top)"
            } else {
                "Pot size (inches across the top)"
            },
            &if p.pot_cm > 0 {
                plants::units::pot_number(p.pot_cm, metric).to_string()
            } else {
                String::new()
            },
        ),
        row("sensor", "Soil sensor", &sensor),
        long("notes", "Notes", &p.notes),
    ];
    f.picked.insert("care".into(), p.care_key.clone());
    f.picked.insert("sensor".into(), p.sensor.clone());
    open(win, st, f);
}

/// Add a plant (from the care library, or as typed).
#[allow(clippy::too_many_arguments)]
pub(crate) fn open_new_plant(
    win: &PlantsWindow,
    st: &mut Ui,
    _phone: &dyn AppPhone,
    name: &str,
    care_key: &str,
    sci: &str,
    wishlist: bool,
    photos: Vec<String>,
) {
    let home = { st.t().state.home.clone() };
    let (home_name, home) = {
        let t = st.t();
        match t.home(&home).or_else(|| t.homes.first()) {
            Some(h) => (h.name.clone(), h.id.clone()),
            None => ("No home".to_string(), String::new()),
        }
    };
    let mut f = Form::new(Kind::NewPlant, "Add a plant", "Add");
    let care = lib()
        .get(care_key)
        .map(|e| e.name.clone())
        .unwrap_or_else(|| "None".into());
    f.fields = vec![
        words("name", "Name", name),
        row("care", "Care from", &care),
        row("home", "Home", &home_name),
        row("spot", "Spot", "Not in a spot"),
        chips(
            "status",
            "It's",
            &["Growing", "On my wishlist"],
            if wishlist { 1 } else { 0 },
        ),
    ];
    f.picked.insert("care".into(), care_key.into());
    f.picked.insert("sci".into(), sci.into());
    f.picked.insert("home".into(), home);
    f.picked.insert("spot".into(), String::new());
    f.kept = photos;
    open(win, st, f);
}

pub(crate) const CLIMATES: [(&str, &str, &str); 5] = [
    (
        "tropical",
        "Tropical",
        "Wet and dry seasons (Townsville, Cairns, Darwin, Singapore): the dry season is the cool one.",
    ),
    (
        "subtropical",
        "Subtropical",
        "Hot humid summers, mild winters (Brisbane, the Gold Coast, Auckland, Florida).",
    ),
    (
        "temperate",
        "Temperate",
        "Warm summers, cool winters (Sydney, Melbourne, Adelaide, Perth, most of Europe).",
    ),
    (
        "arid",
        "Arid",
        "Hot and dry, cold nights (Alice Springs, the inland, deserts anywhere).",
    ),
    (
        "cool",
        "Cool",
        "Cold winters and frosts (Tasmania, the Tablelands, Canberra, the UK).",
    ),
];

/// Add or edit a home.
pub(crate) fn open_home(win: &PlantsWindow, st: &mut Ui, _phone: &dyn AppPhone, id: Option<&str>) {
    let h = id.and_then(|i| st.t().home(i).cloned());
    let mut f = Form::new(
        Kind::Home(h.as_ref().map(|h| h.id.clone()).unwrap_or_default()),
        if h.is_some() {
            "Edit a home"
        } else {
            "Add a home"
        },
        if h.is_some() { "Save" } else { "Add" },
    );
    let climate = h
        .as_ref()
        .map(|h| h.climate.clone())
        .unwrap_or_else(|| "temperate".into());
    let ci = CLIMATES
        .iter()
        .position(|c| c.0 == climate)
        .map_or(2, |i| i as i32);
    let mut name = words(
        "name",
        "Name",
        h.as_ref().map(|h| h.name.as_str()).unwrap_or(""),
    );
    name.hint = "e.g. Home, Mum's place, The office".into();
    let town = h
        .as_ref()
        .map(|h| h.place.clone())
        .filter(|p| !p.is_empty())
        .unwrap_or_else(|| "Skip for now".into());
    let mut climate_field = chips(
        "climate",
        "Climate",
        &CLIMATES.iter().map(|c| c.1).collect::<Vec<_>>(),
        ci,
    );
    climate_field.line = CLIMATES
        .get(usize::try_from(ci).unwrap_or(2))
        .map(|c| c.2)
        .unwrap_or("")
        .into();
    let shown = h.as_ref().is_none_or(|h| st.t().state.home == h.id);
    f.fields = vec![
        name,
        row("town", "Town", &town),
        climate_field,
        switch("shown", "Show this home on Today", shown, ""),
    ];
    if let Some(h) = &h {
        f.picked.insert("lat".into(), h.lat.to_string());
        f.picked.insert("lon".into(), h.lon.to_string());
        f.picked.insert("place".into(), h.place.clone());
        f.fields.push(red("delete", "Delete this home"));
    }
    open(win, st, f);
}

/// Add or edit a spot.
pub(crate) fn open_spot(win: &PlantsWindow, st: &mut Ui, home: &str, spot: Option<&str>) {
    let s = spot.and_then(|sp| st.t().home(home).and_then(|h| h.spot(sp).cloned()));
    let mut f = Form::new(
        Kind::Spot(
            home.into(),
            s.as_ref().map(|s| s.id.clone()).unwrap_or_default(),
        ),
        if s.is_some() {
            "Edit a spot"
        } else {
            "Add a spot"
        },
        if s.is_some() { "Save" } else { "Add" },
    );
    let mut name = words(
        "name",
        "Name",
        s.as_ref().map(|s| s.name.as_str()).unwrap_or(""),
    );
    name.hint = "e.g. Lounge, Bedroom window, Back deck".into();
    f.fields = vec![
        name,
        chips(
            "light",
            "Light",
            &LIGHTS,
            s.as_ref().map_or(1, |s| light_index(&s.light).max(0)),
        ),
        switch(
            "outdoors",
            "Outdoors",
            s.as_ref().is_some_and(|s| s.outdoors),
            "Rain can water it, and hot days dry it out",
        ),
    ];
    if s.is_some() {
        f.fields.push(row("measure", "Measure light", ""));
        f.fields.push(red("delete", "Delete this spot"));
    }
    open(win, st, f);
}

/// A supply.
pub(crate) fn open_supply(win: &PlantsWindow, st: &mut Ui, id: Option<&str>) {
    let s = id.and_then(|i| st.t().supplies.iter().find(|s| s.id == i).cloned());
    let mut f = Form::new(
        Kind::Supply(s.as_ref().map(|s| s.id.clone()).unwrap_or_default()),
        if s.is_some() {
            "A supply"
        } else {
            "Add a supply"
        },
        if s.is_some() { "Save" } else { "Add" },
    );
    f.fields = vec![
        words(
            "name",
            "Name",
            s.as_ref().map(|s| s.name.as_str()).unwrap_or(""),
        ),
        words(
            "amount",
            "Amount",
            s.as_ref().map(|s| s.amount.as_str()).unwrap_or(""),
        ),
        switch("low", "Running low", s.as_ref().is_some_and(|s| s.low), ""),
        long(
            "note",
            "Note",
            s.as_ref().map(|s| s.note.as_str()).unwrap_or(""),
        ),
    ];
    if s.is_some() {
        f.fields.push(red("delete", "Delete"));
    }
    open(win, st, f);
}

const HEALTH: [&str; 3] = ["Thriving", "Doing OK", "Struggling"];
const HEALTH_KEYS: [&str; 3] = ["thriving", "ok", "struggling"];

/// Add (or change) a progress update.
pub(crate) fn open_progress(
    win: &PlantsWindow,
    st: &mut Ui,
    phone: &dyn AppPhone,
    plant: &str,
    update: Option<&str>,
) {
    let u = update.and_then(|id| {
        st.t()
            .plant(plant)
            .and_then(|p| p.progress.iter().find(|u| u.id == id).cloned())
    });
    let metric = views::units(&st.t(), phone).metric;
    let mut f = Form::new(
        Kind::Progress(
            plant.into(),
            u.as_ref().map(|u| u.id.clone()).unwrap_or_default(),
        ),
        "Add a progress update",
        "Save",
    );
    let at = u.as_ref().map_or(phone.now(), |u| u.at);
    f.picked.insert("at".into(), at.to_string());
    let unit = if metric { "cm" } else { "in" };
    f.fields = vec![
        row("date", "Date", &views::day_words(at, phone)),
        photos_field(
            "Photos",
            "Add a photo",
            "Try the same spot and angle each time, so they line up.",
        ),
        chips(
            "health",
            "How it's doing",
            &HEALTH,
            u.as_ref()
                .and_then(|u| HEALTH_KEYS.iter().position(|k| *k == u.health))
                .map_or(-1, |i| i as i32),
        ),
        field("label", 10, "Measurements"),
        number(
            "height",
            &format!("Height ({unit})"),
            &num_text(u.as_ref().and_then(|u| u.height), metric, true),
        ),
        number(
            "spread",
            &format!("Spread ({unit})"),
            &num_text(u.as_ref().and_then(|u| u.spread), metric, true),
        ),
        number(
            "leaves",
            "Leaves",
            &num_text(u.as_ref().and_then(|u| u.leaves), metric, false),
        ),
        number(
            "flowers",
            "Flowers or fruit",
            &num_text(u.as_ref().and_then(|u| u.flowers), metric, false),
        ),
        note("Leave any blank."),
        long(
            "note_text",
            "Note",
            u.as_ref().map(|u| u.note.as_str()).unwrap_or(""),
        ),
    ];
    if let Some(u) = &u {
        f.title = "Change a progress update".into();
        f.kept = u.photos.clone();
        for n in &u.photos {
            if let Some(img) = st.thumb(n) {
                f.photos.push(Photo {
                    bytes: Vec::new(),
                    caption: String::new(),
                    image: img,
                });
            }
        }
    }
    open(win, st, f);
}

const ORGANS: [(&str, &str); 6] = plants::identify::ORGANS;

/// Identify a plant: photos (with what each shows), then Identify.
pub(crate) fn open_identify(
    win: &PlantsWindow,
    st: &mut Ui,
    phone: &dyn AppPhone,
    photos: Vec<Vec<u8>>,
) {
    let mut f = Form::new(Kind::Identify, "Identify a plant", "Identify");
    let srcs: Vec<String> = sources::active(&st.t(), phone, "identify")
        .iter()
        .map(|s| s.name.clone())
        .collect();
    f.fields = vec![
        photos_field("Photos (up to 5)", "Add a photo", "Tap a photo to say what it shows: it helps Pl@ntNet."),
        note("A leaf or a flower filling the photo, in daylight, works best. More photos of the same plant help."),
        note(&if srcs.is_empty() { "No identify sources are switched on. Turn some on in Settings › Sources and AI.".to_string() } else { format!("Sources: {}", srcs.join(", ")) }),
    ];
    let only_phone = srcs.len() <= 1 && sources::plantnet_key(phone).is_empty();
    if only_phone {
        f.fields.push(row(
            "plantnet",
            "Pl@ntNet knows over 50,000 plants",
            "Get a free key",
        ));
    }
    for b in photos.into_iter().take(5) {
        add_photo_bytes(&mut f, b, "Not sure");
    }
    open(win, st, f);
}

fn add_photo_bytes(f: &mut Form, bytes: Vec<u8>, caption: &str) {
    if f.photos.len() + f.kept.len() >= 5 {
        return;
    }
    if let Some(img) = crate::picture_image(&bytes, 320) {
        f.photos.push(Photo {
            bytes,
            caption: caption.into(),
            image: img,
        });
    }
}

const SYMPTOMS: [(&str, &str); 23] = plants::diagnose::SYMPTOMS;
const CHANGES: [(&str, &str); 6] = plants::diagnose::CHANGES;

/// Diagnose a plant: which plant, photos, about it (most filled in from the spot and journal), what's been noticed.
pub(crate) fn open_diagnose(win: &PlantsWindow, st: &mut Ui, _phone: &dyn AppPhone, plant: &str) {
    let mut f = Form::new(Kind::Diagnose, "Diagnose a plant", "Check my plant");
    let p = st.t().plant(plant).cloned();
    let (light, outdoors) = {
        let t = st.t();
        p.as_ref()
            .and_then(|p| {
                t.home(&p.home_id)
                    .and_then(|h| h.spot(&p.spot_id))
                    .map(|s| (s.light.clone(), s.outdoors))
            })
            .unwrap_or_default()
    };
    let a = p
        .as_ref()
        .map(|p| plants::diagnose::answers_for(p, &light, outdoors))
        .unwrap_or_default();
    f.picked.insert("plant".into(), plant.into());
    f.fields = vec![
        row(
            "plant",
            "Which plant?",
            p.as_ref()
                .map_or("A plant that isn't in my list", |p| p.name.as_str()),
        ),
        photos_field(
            "Photos",
            "Add a photo",
            "One of the whole plant, then up to three close-ups of the problem.",
        ),
        chips(
            "where",
            "Where it lives",
            &["Indoors", "Outdoors"],
            if a.outdoors { 1 } else { 0 },
        ),
        chips("light", "Light", &LIGHTS, light_index(&a.light)),
        number(
            "water",
            "How often it's watered (days, blank if you're not sure)",
            &if a.water_days > 0 {
                a.water_days.to_string()
            } else {
                String::new()
            },
        ),
        chips(
            "drains",
            "Does the pot drain?",
            &["Yes", "No", "Not sure"],
            2,
        ),
        many(
            "noticed",
            "What have you noticed?",
            SYMPTOMS.iter().map(|s| s.1.to_string()).collect(),
            vec![false; SYMPTOMS.len()],
        ),
        many(
            "changes",
            "Anything changed lately?",
            CHANGES.iter().map(|s| s.1.to_string()).collect(),
            vec![false; CHANGES.len()],
        ),
        long("note_text", "Anything else? (optional)", ""),
    ];
    let ai = sources::ai(
        &st.t(),
        &crate::Outside {
            zone: String::new(),
            http: None,
        },
    );
    let _ = ai;
    open(win, st, f);
}

/// Add a source to an area.
pub(crate) fn open_source(
    win: &PlantsWindow,
    st: &mut Ui,
    phone: &dyn AppPhone,
    area: &str,
    id: Option<&str>,
) {
    let s = id.and_then(|i| sources::get(phone, i));
    let mut f = Form::new(
        Kind::Source(
            area.into(),
            s.as_ref().map(|s| s.id.clone()).unwrap_or_default(),
        ),
        if s.is_some() {
            "Change a source"
        } else {
            "Add a source"
        },
        if s.is_some() { "Save" } else { "Add" },
    );
    let kinds: Vec<&str> = match area {
        "identify" => vec!["Pl@ntNet or a server like it", "Plant.id"],
        "diagnose" => vec!["Pl@ntNet or a server like it", "Plant.id"],
        "weather" => vec!["An Open-Meteo server"],
        _ => vec!["A web page"],
    };
    let ki = s.as_ref().map_or(0, |s| match s.kind.as_str() {
        sources::KIND_PLANTID => 1,
        _ => 0,
    });
    f.fields = vec![
        chips("kind", "What it is", &kinds, ki),
        words(
            "name",
            "Name",
            s.as_ref().map(|s| s.name.as_str()).unwrap_or(""),
        ),
        words(
            "url",
            "Address",
            s.as_ref().map(|s| s.url.as_str()).unwrap_or(""),
        ),
        words(
            "key",
            "Key (if it needs one)",
            s.as_ref().map(|s| s.key.as_str()).unwrap_or(""),
        ),
        note(if area == "info" || area == "safety" {
            "A web page's address can use {name} and {scientific}: Plants fills in the plant's."
        } else {
            "Kept on this phone only: never in a settings file, a transfer or on the server."
        }),
    ];
    if s.is_some() {
        f.fields.push(red("delete", "Remove it"));
    }
    open(win, st, f);
}

// ------------------------------------------------------------------------------------------------ saving

fn problem(win: &PlantsWindow, st: &mut Ui, id: &str, words: &str) {
    if let Some(f) = st.form.as_mut() {
        for x in f.fields.iter_mut() {
            x.problem.clear();
        }
        if let Some(x) = f.fm(id) {
            x.problem = words.into();
        }
    }
    show(win, st);
    if id.is_empty() {
        say(win, Some(words.into()));
    }
}

fn done(win: &PlantsWindow, st: &mut Ui, phone: &dyn AppPhone, said: Option<&str>) {
    st.form = None;
    go_back(win, st, phone);
    if let Some(s) = said {
        say(win, Some(s.into()));
    }
}

/// Save.
fn save(win: &PlantsWindow, st: &mut Ui, phone: &dyn AppPhone) {
    let Some(f) = st.form.clone() else { return };
    let by = st.me(phone);
    let metric = views::units(&st.t(), phone).metric;
    match f.kind.clone() {
        Kind::Plant(id) => {
            let name = f.text("name");
            if name.is_empty() {
                return problem(win, st, "name", "Give it a name first");
            }
            let Some(mut p) = st.t().plant(&id).cloned() else {
                return done(win, st, phone, None);
            };
            let care = f.picked.get("care").cloned().unwrap_or_default();
            if care != p.care_key {
                if let Some(e) = lib().get(&care) {
                    plants::library::apply_to(&mut p, e);
                } else {
                    p.care_key = care;
                }
            }
            p.name = name;
            p.scientific = f.text("sci");
            p.toxicity = match f.chosen("safety") {
                0 => toxicity::TOXIC.into(),
                1 => toxicity::SAFE.into(),
                _ => String::new(),
            };
            if let Some(l) = usize::try_from(f.chosen("light"))
                .ok()
                .and_then(|i| Light::ALL.get(i))
            {
                p.light_need = l.key().into();
            }
            p.pot_cm = f
                .text("pot")
                .parse::<i32>()
                .map(|n| plants::units::pot_cm(n.clamp(0, 500), metric))
                .unwrap_or(0);
            p.sensor = f.picked.get("sensor").cloned().unwrap_or_default();
            p.notes = f.text("notes");
            let r = act::save_plant(&mut st.t(), phone, p);
            match r {
                Ok(()) => done(win, st, phone, Some("Saved")),
                Err(e) => problem(win, st, "", &e.0),
            }
        }
        Kind::NewPlant => {
            let name = f.text("name");
            if name.is_empty() {
                return problem(win, st, "name", "Give it a name first");
            }
            let n = act::NewPlant {
                name,
                scientific: f.picked.get("sci").cloned().unwrap_or_default(),
                care_key: f.picked.get("care").cloned().unwrap_or_default(),
                home: f.picked.get("home").cloned().unwrap_or_default(),
                spot: f.picked.get("spot").cloned().unwrap_or_default(),
                status: if f.chosen("status") == 1 {
                    status::WISHLIST.into()
                } else {
                    status::GROWING.into()
                },
                photos: f.kept.clone(),
                ..act::NewPlant::default()
            };
            let r = {
                let mut k = st.t();
                let r = act::add_plant(&mut k, phone, lib(), n, &by);
                plants_logic::remind::plan(&k, phone, lib());
                r
            };
            match r {
                Ok(id) => {
                    st.form = None;
                    st.places.pop();
                    // the reminder matters once there's a plant: notifications are asked for then, over the plant's
                    // own page (it came before the page: the phone click-through, 18 Dec 2026)
                    let ask = !phone.notifications_allowed() && st.t().plants.len() == 1;
                    let toxic = st.t().plant(&id).is_some_and(|p| p.is_toxic());
                    let house = st
                        .t()
                        .setting("household")
                        .and_then(|v| v.as_array().map(|a| !a.is_empty()))
                        .unwrap_or(false);
                    to_plant_after_add(win, st, phone, &id);
                    if ask {
                        phone.ask("notifications");
                    }
                    if toxic && house {
                        say(win, Some("Heads up: this plant is toxic. Keep it out of reach of pets and kids.".into()));
                    } else {
                        say(win, Some("Added".into()));
                    }
                }
                Err(e) => problem(win, st, "", &e.0),
            }
        }
        Kind::Home(id) => {
            let name = f.text("name");
            if name.is_empty() {
                return problem(win, st, "name", "Give it a name first");
            }
            let climate = CLIMATES
                .get(usize::try_from(f.chosen("climate")).unwrap_or(2))
                .map(|c| c.0)
                .unwrap_or("temperate");
            let r = {
                let mut k = st.t();
                let hid = if id.is_empty() {
                    act::add_home(&mut k, phone, &name)
                } else {
                    Ok(id.clone())
                };
                match hid {
                    Ok(hid) => {
                        if let Some(mut h) = k.home(&hid).cloned() {
                            h.name = name;
                            h.climate = climate.into();
                            if let Some(place) = f.picked.get("place") {
                                h.place = place.clone();
                                h.lat = f
                                    .picked
                                    .get("lat")
                                    .and_then(|x| x.parse().ok())
                                    .unwrap_or(0.0);
                                h.lon = f
                                    .picked
                                    .get("lon")
                                    .and_then(|x| x.parse().ok())
                                    .unwrap_or(0.0);
                            }
                            let _ = act::save_home(&mut k, phone, h);
                        }
                        if f.on("shown") {
                            k.state.home = hid.clone();
                        } else if k.state.home == hid {
                            k.state.home = String::new();
                        }
                        let _ = k.save_state();
                        Ok(hid)
                    }
                    Err(e) => Err(e),
                }
            };
            match r {
                Ok(_) => {
                    crate::refresh_outside(win, st, phone);
                    done(
                        win,
                        st,
                        phone,
                        Some(if id.is_empty() { "Home added" } else { "Saved" }),
                    );
                }
                Err(e) => problem(win, st, "", &e.0),
            }
        }
        Kind::Spot(home, id) => {
            let name = f.text("name");
            if name.is_empty() {
                return problem(win, st, "name", "Give it a name first");
            }
            let light = usize::try_from(f.chosen("light"))
                .ok()
                .and_then(|i| Light::ALL.get(i))
                .map_or("medium", |l| l.key());
            let outdoors = f.on("outdoors");
            let r = {
                let mut k = st.t();
                if id.is_empty() {
                    act::add_spot(&mut k, phone, &home, &name, light, outdoors).map(|_| ())
                } else {
                    match k.home(&home).and_then(|h| h.spot(&id).cloned()) {
                        Some(mut s) => {
                            s.name = name;
                            s.light = light.into();
                            s.outdoors = outdoors;
                            act::save_spot(&mut k, phone, &home, s)
                        }
                        None => Ok(()),
                    }
                }
            };
            match r {
                Ok(()) => done(
                    win,
                    st,
                    phone,
                    Some(if id.is_empty() { "Spot added" } else { "Saved" }),
                ),
                Err(e) => problem(win, st, "", &e.0),
            }
        }
        Kind::Supply(id) => {
            let name = f.text("name");
            if name.is_empty() {
                return problem(win, st, "name", "Give it a name first");
            }
            let mut s = st
                .t()
                .supplies
                .iter()
                .find(|s| s.id == id)
                .cloned()
                .unwrap_or_else(|| Supply::from_json(&plants::json::Obj::new(), &mut String::new));
            if id.is_empty() {
                s.id = String::new();
            }
            s.name = name;
            s.amount = f.text("amount");
            s.low = f.on("low");
            s.note = f.text("note");
            let r = act::save_supply(&mut st.t(), phone, s);
            match r {
                Ok(()) => done(win, st, phone, None),
                Err(e) => problem(win, st, "", &e.0),
            }
        }
        Kind::Progress(plant, id) => {
            let mut u = st
                .t()
                .plant(&plant)
                .and_then(|p| p.progress.iter().find(|x| x.id == id).cloned())
                .unwrap_or_else(|| {
                    Progress::from_json(&plants::json::Obj::new(), &mut String::new)
                });
            u.id = id.clone();
            u.at = f
                .picked
                .get("at")
                .and_then(|x| x.parse().ok())
                .unwrap_or_else(|| phone.now());
            u.by = by.clone();
            let len = |s: &str| parse_num(s).map(|x| plants::units::typed_cm(x, metric));
            u.height = len(&f.text("height"));
            u.spread = len(&f.text("spread"));
            u.leaves = parse_num(&f.text("leaves")).map(f64::round);
            u.flowers = parse_num(&f.text("flowers")).map(f64::round);
            u.health = usize::try_from(f.chosen("health"))
                .ok()
                .and_then(|i| HEALTH_KEYS.get(i))
                .map(|s| s.to_string())
                .unwrap_or_default();
            u.note = f.text("note_text");
            // photos: kept ones stay, new ones are kept now
            let mut names = f.kept.clone();
            {
                let mut k = st.t();
                let ids = plants_logic::phone::Ids::new(phone);
                for p in f.photos.iter().filter(|p| !p.bytes.is_empty()) {
                    if let Ok(n) = k.save_photo(&p.bytes, &ids) {
                        names.push(n);
                    }
                }
                let _ = k.save_state();
            }
            u.photos = names.clone();
            let r = {
                let mut k = st.t();
                // every progress photo is also on the plant's photos, so 0.20.4 phones fetch and show it
                if let Some(mut p) = k.plant(&plant).cloned() {
                    for n in &names {
                        if !p.photos.contains(n) {
                            p.photos.push(n.clone());
                        }
                    }
                    let _ = k.save_plant(p, phone.now());
                }
                let r = act::save_progress(&mut k, phone, &plant, u);
                plants_logic::remind::plan(&k, phone, lib());
                r
            };
            match r {
                Ok(()) => done(win, st, phone, Some("Saved to its progress")),
                Err(e) => problem(win, st, "", &e.0),
            }
        }
        Kind::Source(area, id) => {
            let name = f.text("name");
            let url = f.text("url");
            if name.is_empty() {
                return problem(win, st, "name", "Give it a name first");
            }
            if !url.is_empty()
                && !plenty_sync::net::safe_to_use(
                    &url.replace("{name}", "x").replace("{scientific}", "x"),
                )
            {
                return problem(
                    win,
                    st,
                    "url",
                    "Use a secure (https) address, or one on your own network",
                );
            }
            let kind = match (area.as_str(), f.chosen("kind")) {
                ("identify" | "diagnose", 1) => sources::KIND_PLANTID,
                ("identify" | "diagnose", _) => sources::KIND_PLANTNET,
                ("weather", _) => sources::KIND_OPENMETEO,
                _ => sources::KIND_LINK,
            };
            let s = sources::Source {
                id,
                area: area.clone(),
                name,
                about: url.clone(),
                built_in: false,
                kind: kind.into(),
                url,
                key: f.text("key"),
            };
            let r = sources::add(&mut st.t(), phone, s);
            match r {
                Ok(_) => done(win, st, phone, Some("Source added")),
                Err(e) => problem(win, st, "", &e.0),
            }
        }
        Kind::Identify => {
            if f.photos.is_empty() {
                return problem(win, st, "photos", "Add a photo first");
            }
            run_identify(win, st, phone, &f);
        }
        Kind::Diagnose => {
            let picks = |id: &str, list: &[(&str, &str)]| -> BTreeSet<String> {
                f.f(id)
                    .map(|x| {
                        x.picks
                            .iter()
                            .zip(list.iter())
                            .filter(|(on, _)| **on)
                            .map(|(_, s)| s.0.to_string())
                            .collect()
                    })
                    .unwrap_or_default()
            };
            let symptoms = picks("noticed", &SYMPTOMS);
            if symptoms.is_empty() && f.photos.is_empty() {
                return problem(win, st, "noticed", plants::diagnose::NEED_SOMETHING);
            }
            let a = plants::diagnose::Answers {
                symptoms,
                changes: picks("changes", &CHANGES),
                light: usize::try_from(f.chosen("light"))
                    .ok()
                    .and_then(|i| Light::ALL.get(i))
                    .map(|l| l.key().to_string())
                    .unwrap_or_default(),
                water_days: f.text("water").parse::<i32>().unwrap_or(0).clamp(0, 365),
                outdoors: f.chosen("where") == 1,
                drains: match f.chosen("drains") {
                    0 => "yes".into(),
                    1 => "no".into(),
                    _ => String::new(),
                },
                note: f.text("note_text"),
            };
            run_diagnose(win, st, phone, &f, a);
        }
    }
}

fn to_plant_after_add(win: &PlantsWindow, st: &mut Ui, phone: &dyn AppPhone, id: &str) {
    screens::open_plant(win, st, phone, id);
}

/// A phone for Identify and Diagnose away from the screen: the network, the model and the keys they need, copied.
struct Worker {
    zone: String,
    http: Option<Arc<dyn plenty_sync::http::Http>>,
    assets: Vec<(String, Arc<Vec<u8>>)>,
    secrets: Vec<(String, String)>,
}

impl plants_logic::phone::Phone for Worker {
    fn now(&self) -> i64 {
        crate::now_ms()
    }
    fn zone(&self) -> String {
        self.zone.clone()
    }
    fn seed(&self) -> Vec<u8> {
        crate::now_ms().to_le_bytes().to_vec()
    }
    fn app_dir(&self) -> Option<std::path::PathBuf> {
        None
    }
    fn http(&self) -> Option<Arc<dyn plenty_sync::http::Http>> {
        self.http.clone()
    }
    fn asset(&self, name: &str) -> Option<Vec<u8>> {
        self.assets
            .iter()
            .find(|(n, _)| n == name)
            .map(|(_, b)| b.as_ref().clone())
    }
    fn secret(&self, name: &str) -> Option<String> {
        self.secrets
            .iter()
            .find(|(n, _)| n == name)
            .map(|(_, v)| v.clone())
    }
    fn country(&self) -> String {
        "AU".into()
    }
}

fn worker(phone: &dyn AppPhone, with_model: bool) -> Worker {
    use plants_logic::takeover::secret;
    let mut assets = Vec::new();
    if with_model {
        static MODEL: std::sync::OnceLock<Vec<(String, Arc<Vec<u8>>)>> = std::sync::OnceLock::new();
        let got = MODEL.get_or_init(|| {
            [plants::identify::IRIS9_ONNX, "labels.txt", "model.json"]
                .iter()
                .filter_map(|n| phone.asset(n).map(|b| (n.to_string(), Arc::new(b))))
                .collect()
        });
        assets = got.clone();
    }
    let secrets = [
        secret::PLANTNET_KEY,
        secret::ADDED,
        secret::AI_URL,
        secret::AI_KEY,
    ]
    .iter()
    .filter_map(|n| phone.secret(n).map(|v| (n.to_string(), v)))
    .collect();
    Worker {
        zone: phone.zone(),
        http: phone.http(),
        assets,
        secrets,
    }
}

fn run_identify(win: &PlantsWindow, st: &mut Ui, phone: &dyn AppPhone, f: &Form) {
    win.set_busy_line("Looking at your photos…".into());
    win.set_busy(true);
    let work = worker(phone, true);
    let k = st.k.clone();
    let client = phone.client().filter(|c| c.is_joined());
    let photos: Vec<Vec<u8>> = f.photos.iter().map(|p| p.bytes.clone()).collect();
    let organs: Vec<String> = f
        .photos
        .iter()
        .map(|p| {
            ORGANS
                .iter()
                .find(|o| o.1 == p.caption)
                .map_or("auto", |o| o.0)
                .to_string()
        })
        .collect();
    let weak = win.as_weak();
    std::thread::spawn(move || {
        let found = {
            // what's kept is held only to read the sources: the identifying runs without it
            let asked = plants_logic::identify::asked(&kept::lock(&k), &work, "identify", None);
            let server = client.as_ref().map(|c| crate::kept::ClientServer(c));
            plants_logic::identify::identify_with(
                &asked,
                &work,
                server
                    .as_ref()
                    .map(|s| s as &dyn plants_logic::connect::Server),
                crate::lib(),
                &photos,
                &organs,
            )
        };
        let _ = slint::invoke_from_event_loop(move || {
            if let Some(win) = weak.upgrade() {
                win.set_busy(false);
                IDENTIFIED.with(|c| *c.borrow_mut() = Some((found, photos)));
                win.invoke_file_in("identified".into());
            }
        });
    });
}

use crate::kept;

/// Diagnose's answer handed back: the report, the AI write-up, the photos and the plant.
type Diagnosed = (
    plants::diagnose::Report,
    Option<String>,
    Vec<Vec<u8>>,
    String,
);

thread_local! {
    static IDENTIFIED: RefCell<Option<(plants_logic::identify::Found, Vec<Vec<u8>>)>> = const { RefCell::new(None) };
    static DIAGNOSED: RefCell<Option<Diagnosed>> = const { RefCell::new(None) };
}

fn run_diagnose(
    win: &PlantsWindow,
    st: &mut Ui,
    phone: &dyn AppPhone,
    f: &Form,
    a: plants::diagnose::Answers,
) {
    win.set_busy_line("Checking your plant…".into());
    win.set_busy(true);
    let work = worker(phone, false);
    let k = st.k.clone();
    let client = phone.client().filter(|c| c.is_joined());
    let photos: Vec<Vec<u8>> = f.photos.iter().map(|p| p.bytes.clone()).collect();
    let plant = f.picked.get("plant").cloned().unwrap_or_default();
    let weak = win.as_weak();
    std::thread::spawn(move || {
        let (report, ai) = {
            let (p, asked) = {
                let t = kept::lock(&k);
                let p = t.plant(&plant).cloned();
                let asked = plants_logic::identify::asked(&t, &work, "diagnose", p.as_ref());
                (p, asked)
            };
            let server = client.as_ref().map(|c| crate::kept::ClientServer(c));
            // the close-ups: every photo after the first (the whole plant)
            let close: Vec<Vec<u8>> = photos.iter().skip(1).cloned().collect();
            let close = if close.is_empty() {
                photos.clone()
            } else {
                close
            };
            plants_logic::identify::diagnose_with(
                &asked,
                &work,
                server
                    .as_ref()
                    .map(|s| s as &dyn plants_logic::connect::Server),
                crate::lib(),
                p.as_ref(),
                &a,
                &close,
            )
        };
        let _ = slint::invoke_from_event_loop(move || {
            if let Some(win) = weak.upgrade() {
                win.set_busy(false);
                DIAGNOSED.with(|c| *c.borrow_mut() = Some((report, ai, photos, plant)));
                win.invoke_file_in("diagnosed".into());
            }
        });
    });
}

// ------------------------------------------------------------------------------------------------ wiring

fn changed(st: &Ui) -> bool {
    st.form.as_ref().is_some_and(|f| f.printed() != f.print)
}

pub(crate) fn wire(win: &PlantsWindow, st: &Rc<RefCell<Ui>>, phone: &Rc<dyn AppPhone>) {
    on!(win, st, phone, on_f_back, || {
        let mut s = take!(st);
        if changed(&s) {
            win.set_f_asking(true);
        } else {
            s.form = None;
            go_back(&win, &mut s, phone.as_ref());
        }
    });
    on!(win, st, phone, on_form_thrown, || {
        let mut s = take!(st);
        s.form = None;
        go_back(&win, &mut s, phone.as_ref());
    });
    on!(win, st, phone, on_f_save, || {
        let mut s = take!(st);
        save(&win, &mut s, phone.as_ref());
    });
    on!(win, st, phone, on_f_menu, || {});
    on!(win, st, phone, on_f_edited, |i, t| {
        let mut s = take!(st);
        if let Some(f) = s
            .form
            .as_mut()
            .and_then(|f| f.fields.get_mut(usize::try_from(i).unwrap_or(usize::MAX)))
        {
            f.text = t.to_string();
        }
    });
    on!(win, st, phone, on_f_toggled, |i, on| {
        let mut s = take!(st);
        if let Some(f) = s
            .form
            .as_mut()
            .and_then(|f| f.fields.get_mut(usize::try_from(i).unwrap_or(usize::MAX)))
        {
            f.on = on;
        }
    });
    on!(win, st, phone, on_f_chose, |i, c| {
        let mut s = take!(st);
        if let Some(f) = s
            .form
            .as_mut()
            .and_then(|f| f.fields.get_mut(usize::try_from(i).unwrap_or(usize::MAX)))
        {
            if f.kind == 8 {
                if let Some(p) = f.picks.get_mut(usize::try_from(c).unwrap_or(usize::MAX)) {
                    *p = !*p;
                }
            } else {
                f.chosen = c;
                if f.id == "climate" {
                    f.line = CLIMATES
                        .get(usize::try_from(c).unwrap_or(2))
                        .map(|x| x.2)
                        .unwrap_or("")
                        .into();
                }
            }
        }
        show(&win, &s);
    });
    on!(win, st, phone, on_f_red, |i| {
        let mut s = take!(st);
        let Some(f) = s.form.clone() else { return };
        let _ = i;
        match f.kind {
            Kind::Home(id) => {
                let n = s.t().plants.iter().filter(|p| p.home_id == id).count();
                let body = format!("Its spots go too. {n} {} stay, with no home. You can bring the home back from the recycle bin.", if n == 1 { "plant stays" } else { "plants stay" });
                let body = body
                    .replace("plant stays stay", "plant stays")
                    .replace("plants stay stay", "plants stay");
                confirm(
                    &win,
                    &mut s,
                    &format!("delete_home:{id}"),
                    "Delete this home?",
                    &body,
                    "Delete",
                    "Cancel",
                    true,
                );
            }
            Kind::Spot(home, id) => confirm(
                &win,
                &mut s,
                &format!("delete_spot:{home}:{id}"),
                "Delete this spot?",
                "Its plants stay in the home, with no spot.",
                "Delete",
                "Cancel",
                true,
            ),
            Kind::Supply(id) => confirm(
                &win,
                &mut s,
                &format!("delete_supply:{id}"),
                "Delete this supply?",
                "",
                "Delete",
                "Cancel",
                true,
            ),
            Kind::Source(_, id) => confirm(
                &win,
                &mut s,
                &format!("delete_source:{id}"),
                "Remove this source?",
                "",
                "Remove",
                "Cancel",
                true,
            ),
            _ => {}
        }
    });
    on!(win, st, phone, on_f_add_photo, |_i| {
        let mut s = take!(st);
        screens::photos_for(&win, &mut s, "form_photos");
    });
    on!(win, st, phone, on_f_photo, |_i, p| {
        let mut s = take!(st);
        let Some(f) = s.form.as_ref() else { return };
        let identify = f.kind == Kind::Identify;
        let key = format!("form_photo:{p}");
        let mut items: Vec<(String, String, bool)> = Vec::new();
        if identify {
            items.extend(
                ORGANS
                    .iter()
                    .map(|o| (o.1.to_string(), format!("part:{}", o.1), false)),
            );
        }
        items.push(("Remove".into(), "remove".into(), true));
        menu(&win, &mut s, &key, items);
    });
    on!(win, st, phone, on_f_row, |i| {
        let mut s = take!(st);
        let Some(id) = s
            .form
            .as_ref()
            .and_then(|f| f.fields.get(usize::try_from(i).unwrap_or(usize::MAX)))
            .map(|f| f.id)
        else {
            return;
        };
        match id {
            "care" => pages::open_library(&win, &mut s, phone.as_ref(), "care"),
            "sensor" => pages::open_sensors_pick(&win, &mut s, phone.as_ref()),
            "home" => pages::open_pick(&win, &mut s, phone.as_ref(), "form_home"),
            "spot" => pages::open_pick(&win, &mut s, phone.as_ref(), "form_spot"),
            "plant" => pages::open_pick(&win, &mut s, phone.as_ref(), "form_plant"),
            "town" => crate::ask_text(
                &win,
                &mut s,
                "town",
                "Find the town",
                "Type a town or suburb.",
                "Town",
                "",
                "Search",
                false,
            ),
            "date" => {
                let at = s
                    .form
                    .as_ref()
                    .and_then(|f| f.picked.get("at"))
                    .and_then(|x| x.parse().ok())
                    .unwrap_or_else(|| phone.now());
                crate::ask_date(&win, &mut s, phone.as_ref(), "progress_date", at, "Date");
            }
            "measure" => {
                if let Some(Kind::Spot(h, sp)) = s.form.as_ref().map(|f| f.kind.clone()) {
                    pages::open_light(&win, &mut s, phone.as_ref(), Some((h, sp)));
                }
            }
            "plantnet" => phone.open_link("https://my.plantnet.org/"),
            _ => {}
        }
    });
}

/// A menu choice that's a form's. Whether it was.
pub(crate) fn menu_picked(
    win: &PlantsWindow,
    st: &mut Ui,
    _phone: &dyn AppPhone,
    what: &str,
    v: &str,
) -> bool {
    if let Some(i) = what.strip_prefix("form_photo:") {
        let Ok(i) = i.parse::<usize>() else {
            return true;
        };
        if let Some(f) = st.form.as_mut() {
            if v == "remove" {
                if i < f.photos.len() {
                    f.photos.remove(i);
                    if i < f.kept.len() {
                        f.kept.remove(i);
                    }
                }
            } else if let Some(part) = v.strip_prefix("part:") {
                if let Some(p) = f.photos.get_mut(i) {
                    p.caption = part.into();
                }
            }
        }
        show(win, st);
        return true;
    }
    false
}

/// Words given for a form. Whether they were.
pub(crate) fn text_done(
    win: &PlantsWindow,
    st: &mut Ui,
    phone: &dyn AppPhone,
    what: &str,
    text: &str,
) -> bool {
    if what == "town" {
        if !plants_logic::sources::weather_on(&st.t(), phone) {
            crate::confirm(
                win,
                st,
                &format!("weather_on:{text}"),
                "Weather for your homes?",
                "Finding the town and its weather uses Open-Meteo (free, no account). The town you type and the home's position go to it, nothing else. You can switch it off any time in Settings › Sources and AI › Weather.",
                "Turn on weather",
                "Not now",
                false,
            );
            return true;
        }
        pages::search_towns(win, st, phone, text);
        return true;
    }
    false
}

/// A choice that's a form's. Whether it was.
pub(crate) fn chose(
    _win: &PlantsWindow,
    _st: &mut Ui,
    _phone: &dyn AppPhone,
    _what: &str,
    _v: &str,
) -> bool {
    false
}

/// A confirm that's a form's. Whether it was.
pub(crate) fn confirmed(win: &PlantsWindow, st: &mut Ui, phone: &dyn AppPhone, what: &str) -> bool {
    if let Some(town) = what.strip_prefix("weather_on:") {
        let _ = plants_logic::sources::set_on(
            &mut st.t(),
            plants::settings::source::WEATHER_OPENMETEO,
            true,
        );
        pages::search_towns(win, st, phone, town);
        return true;
    }
    if let Some(id) = what.strip_prefix("delete_home:") {
        let r = act::delete_home(&mut st.t(), phone, id);
        st.form = None;
        go_back(win, st, phone);
        match r {
            Ok(()) => crate::say_undo(
                win,
                st,
                "Home deleted",
                vec![(plants_logic::keep::coll::HOME.into(), id.into())],
            ),
            Err(e) => say(win, Some(e.0)),
        }
        return true;
    }
    if let Some(rest) = what.strip_prefix("delete_spot:") {
        if let Some((home, spot)) = rest.split_once(':') {
            let _ = act::delete_spot(&mut st.t(), phone, home, spot);
        }
        st.form = None;
        go_back(win, st, phone);
        return true;
    }
    if let Some(id) = what.strip_prefix("delete_supply:") {
        let _ = st.t().delete_supply(id);
        st.form = None;
        go_back(win, st, phone);
        return true;
    }
    if let Some(id) = what.strip_prefix("delete_source:") {
        let _ = sources::remove(&mut st.t(), phone, id);
        st.form = None;
        go_back(win, st, phone);
        return true;
    }
    false
}

/// A date picked for a form. Whether it was.
pub(crate) fn date_picked(
    win: &PlantsWindow,
    st: &mut Ui,
    phone: &dyn AppPhone,
    what: &str,
    ms: i64,
) -> bool {
    if what != "progress_date" {
        return false;
    }
    if let Some(f) = st.form.as_mut() {
        f.picked
            .insert("at".into(), ms.min(phone.now()).to_string());
        if let Some(x) = f.fm("date") {
            x.value = views::day_words(ms, phone);
        }
    }
    show(win, st);
    true
}

/// Something picked on a picker for the open form.
pub(crate) fn picked(win: &PlantsWindow, st: &mut Ui, what: &str, id: &str, words: &str) {
    // Diagnose: the plant picked fills in where it lives, its light and how often it's watered, as opening Diagnose
    // from the plant does
    let about = if what == "form_plant" {
        let t = st.t();
        let a = t.plant(id).map(|p| {
            let (light, outdoors) = t
                .home(&p.home_id)
                .and_then(|h| h.spot(&p.spot_id))
                .map(|s| (s.light.clone(), s.outdoors))
                .unwrap_or_default();
            plants::diagnose::answers_for(p, &light, outdoors)
        });
        drop(t);
        a
    } else {
        None
    };
    if let Some(f) = st.form.as_mut() {
        if let Some(a) = about.filter(|_| f.kind == Kind::Diagnose) {
            if let Some(x) = f.fm("where") {
                x.chosen = i32::from(a.outdoors);
            }
            if let Some(x) = f.fm("light") {
                x.chosen = light_index(&a.light);
            }
            if let Some(x) = f.fm("water") {
                x.text = if a.water_days > 0 {
                    a.water_days.to_string()
                } else {
                    String::new()
                };
            }
        }
        match what {
            "care" => {
                f.picked.insert("care".into(), id.into());
                if let Some(x) = f.fm("care") {
                    x.value = words.into();
                }
            }
            "sensor" => {
                f.picked.insert("sensor".into(), id.into());
                if let Some(x) = f.fm("sensor") {
                    x.value = if id.is_empty() {
                        "No sensor".into()
                    } else {
                        words.into()
                    };
                }
            }
            "form_home" => {
                f.picked.insert("home".into(), id.into());
                f.picked.insert("spot".into(), String::new());
                if let Some(x) = f.fm("home") {
                    x.value = words.into();
                }
                if let Some(x) = f.fm("spot") {
                    x.value = "Not in a spot".into();
                }
            }
            "form_spot" => {
                f.picked.insert("spot".into(), id.into());
                if let Some(x) = f.fm("spot") {
                    x.value = words.into();
                }
            }
            "form_plant" => {
                f.picked.insert("plant".into(), id.into());
                if let Some(x) = f.fm("plant") {
                    x.value = words.into();
                }
            }
            "town" => {
                let parts: Vec<&str> = id.split('|').collect();
                if let [lat, lon] = parts.as_slice() {
                    f.picked.insert("lat".into(), (*lat).into());
                    f.picked.insert("lon".into(), (*lon).into());
                    f.picked.insert("place".into(), words.into());
                    if let Some(x) = f.fm("town") {
                        x.value = words.into();
                    }
                    if let Ok(la) = lat.parse::<f64>() {
                        let c = Climate::guess(la).key();
                        if let Some(i) = CLIMATES.iter().position(|x| x.0 == c) {
                            if let Some(x) = f.fm("climate") {
                                x.chosen = i as i32;
                                x.line = CLIMATES.get(i).map(|x| x.2).unwrap_or("").into();
                            }
                        }
                    }
                }
            }
            _ => {}
        }
    }
    show(win, st);
    win.set_screen(13);
}

/// Photos handed back for a form, or Identify's and Diagnose's answers. Whether they were.
pub(crate) fn file_in(win: &PlantsWindow, st: &mut Ui, phone: &dyn AppPhone, tag: &str) -> bool {
    match tag {
        "form_photos" => {
            let got = crate::taken_in();
            if let Some(f) = st.form.as_mut() {
                let caption = match f.kind {
                    Kind::Identify => "Not sure",
                    Kind::Diagnose => {
                        if f.photos.is_empty() {
                            "Whole plant"
                        } else {
                            "Close-up"
                        }
                    }
                    _ => "",
                };
                for p in got {
                    let c = if matches!(f.kind, Kind::Diagnose) && !f.photos.is_empty() {
                        "Close-up"
                    } else {
                        caption
                    };
                    add_photo_bytes(f, p.bytes, c);
                }
            }
            show(win, st);
            true
        }
        "identified" => {
            let Some((found, photos)) = IDENTIFIED.with(|c| c.borrow_mut().take()) else {
                return true;
            };
            // the first photo kept with the scan (and for a plant added from it)
            let mut names = Vec::new();
            {
                let mut k = st.t();
                let ids = plants_logic::phone::Ids::new(phone);
                if let Some(first) = photos.first() {
                    if let Ok(n) = k.save_photo(first, &ids) {
                        names.push(n);
                    }
                }
                let _ = plants_logic::identify::keep_identify(
                    &mut k,
                    phone,
                    &found,
                    names.first().map(String::as_str).unwrap_or(""),
                );
                let _ = k.save_state();
            }
            st.found = Some(found);
            st.found_photos = names;
            st.form = None;
            st.here = st.places.pop().unwrap_or(Place::Tabs);
            pages::open(win, st, phone, "found");
            true
        }
        "diagnosed" => {
            let Some((report, ai, photos, plant)) = DIAGNOSED.with(|c| c.borrow_mut().take())
            else {
                return true;
            };
            let photo = {
                let mut k = st.t();
                let ids = plants_logic::phone::Ids::new(phone);
                let name = photos
                    .first()
                    .and_then(|b| k.save_photo(b, &ids).ok())
                    .unwrap_or_default();
                let p = k.plant(&plant).cloned();
                let _ = plants_logic::identify::keep_diagnose(
                    &mut k,
                    phone,
                    p.as_ref(),
                    &report,
                    ai.as_deref(),
                    &name,
                );
                let _ = k.save_state();
                name
            };
            st.diagnosed = Some((report, ai, plant));
            st.found_photos = vec![photo].into_iter().filter(|n| !n.is_empty()).collect();
            st.form = None;
            st.here = st.places.pop().unwrap_or(Place::Tabs);
            pages::open(win, st, phone, "diagnosed");
            true
        }
        _ => false,
    }
}

#[allow(dead_code)]
fn unused(_: Spot) {
    let _ = push;
}
