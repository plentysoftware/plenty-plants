//! Plants' own pages, drawn from rows (handover §5.3, §5.4, §6.5): Identify's and Diagnose's results, a recent scan,
//! the tools (pet and kid safety, Queensland weeds, the pest guide, soil sensors, Away mode, pot labels, propagation,
//! the veggie calendar, supplies, care guides, Homes and spots), the Progress report's choices; the pickers (the care
//! library, homes, spots, plants, sensors, towns), Switch to, the light meter, Compare and the photo viewer; and the
//! Settings actions that open Plants' own dialogs (sources, keys, AI, Away mode, Your data's own formats).

use std::cell::RefCell;
use std::collections::BTreeSet;
use std::rc::Rc;

use plants::library::{self, GUIDES_JSON, PESTS_JSON, VEGGIES_JSON, WEEDS_JSON};
use plants::model::{kind, status, Light, Task};
use plants::{tools, units};
use plants_logic::{act, sources, views};
use plenty_ui::settings::{make, Row, Section};
use slint::{ComponentHandle, ModelRc, SharedString, VecModel};

use crate::{
    ask_date, ask_text, choose, confirm, forms, go_back, icon, lib, menu, on, push, say, screens,
    settings_sections, show_settings, take, AppPhone, ListPickItem, Place, PlantsWindow, Ui,
};

/// A page open: its key, what each row does, what each button does, and its own state.
#[derive(Debug, Clone, Default)]
pub(crate) struct Open {
    pub(crate) key: String,
    pub(crate) actions: Vec<Vec<String>>,
    pub(crate) buttons: Vec<String>,
    pub(crate) more: Vec<(String, String, bool)>,
    pub(crate) state: PageState,
}

/// What a page remembers while it's open.
#[derive(Debug, Clone, Default)]
pub(crate) struct PageState {
    /// Pot labels: the plants picked.
    pub(crate) picked: BTreeSet<String>,
    /// The veggie calendar's month (1–12, 0 this month).
    pub(crate) month: i8,
    /// The report: days back (0 everything, -1 picked dates), and the dates picked.
    pub(crate) over: i64,
    pub(crate) from: i64,
    pub(crate) to: i64,
    pub(crate) parts: [bool; 5],
    /// The water calculator: the pot (cm), the kind of plant and its light.
    pub(crate) pot: i32,
    pub(crate) thirst: String,
    pub(crate) light: String,
    /// The repot checker: the plant ("" any plant) and the signs seen.
    pub(crate) plant: String,
    pub(crate) signs: BTreeSet<String>,
}

/// A picker open: what for, and its items (id, name, line).
#[derive(Debug, Clone, Default)]
pub(crate) struct Picking {
    pub(crate) what: String,
    pub(crate) items: Vec<(String, String, String)>,
}

/// The light meter: on, its readings, the spot it's for.
#[derive(Debug, Clone, Default)]
pub(crate) struct Meter {
    pub(crate) on: bool,
    pub(crate) readings: Vec<(i64, f32)>,
    pub(crate) target: Option<(String, String)>,
}

/// What a page shows.
#[derive(Default)]
struct View {
    title: String,
    header: String,
    line: String,
    icon: String,
    picture: Option<slint::Image>,
    sections: Vec<Section>,
    actions: Vec<Vec<String>>,
    buttons: Vec<(String, String)>,
    note: String,
    more: Vec<(String, String, bool)>,
}

impl View {
    fn section(&mut self, label: Option<&str>, rows: Vec<(Row, String)>) {
        if rows.is_empty() {
            return;
        }
        self.actions
            .push(rows.iter().map(|r| r.1.clone()).collect());
        self.sections.push(make::section(
            label,
            rows.into_iter().map(|r| r.0).collect(),
        ));
    }
}

/// A row with a title, a line under it, a value, opening something.
fn line_row(title: &str, line: &str, value: Option<&str>, act: &str) -> (Row, String) {
    let r = make::action(title, None, "x", value, false);
    (
        if line.is_empty() { r } else { r.lined(line) },
        act.to_string(),
    )
}

fn note_row(text: &str) -> (Row, String) {
    (make::note(text), String::new())
}

fn toggle_row(title: &str, line: &str, on: bool, act: &str) -> (Row, String) {
    let r = make::toggle(title, None, "x", on, None);
    (
        if line.is_empty() { r } else { r.lined(line) },
        act.to_string(),
    )
}

/// Opens a page from where we are.
pub(crate) fn open(win: &PlantsWindow, st: &mut Ui, phone: &dyn AppPhone, key: &str) {
    push(st, Place::Page(key.to_string()));
    st.page = Some(Open {
        key: key.into(),
        state: fresh_state(key),
        ..Open::default()
    });
    show_key(win, st, phone, key);
}

fn fresh_state(key: &str) -> PageState {
    let mut s = PageState {
        parts: [true, true, true, true, false],
        over: 182,
        pot: 18,
        thirst: "average".into(),
        light: "medium".into(),
        ..PageState::default()
    };
    if key == "labels" {
        s.picked.clear();
    }
    s
}

/// Shows a page by its key (keeping its own state when it's the one open).
pub(crate) fn show_key(win: &PlantsWindow, st: &mut Ui, phone: &dyn AppPhone, key: &str) {
    let state = match &st.page {
        Some(o) if o.key == key => o.state.clone(),
        _ => fresh_state(key),
    };
    st.here = Place::Page(key.to_string());
    let v = build(st, phone, key, &state);
    let page = make::page(key, &v.title, &v.line, v.sections);
    win.set_pg_title(v.title.into());
    win.set_pg_header(v.header.into());
    win.set_pg_line(v.line.into());
    win.set_pg_has_icon(!v.icon.is_empty());
    win.set_pg_icon(icon(&v.icon));
    win.set_pg_has_picture(v.picture.is_some());
    win.set_pg_picture(v.picture.unwrap_or_default());
    win.set_pg_sections(settings_sections(&page));
    win.set_pg_buttons(crate::strings(
        v.buttons.iter().map(|b| b.0.clone()).collect(),
    ));
    win.set_pg_note(v.note.into());
    win.set_pg_has_more(!v.more.is_empty());
    st.page = Some(Open {
        key: key.into(),
        actions: v.actions,
        buttons: v.buttons.into_iter().map(|b| b.1).collect(),
        more: v.more,
        state,
    });
    win.set_screen(11);
}

fn pests() -> Vec<plants::json::Obj> {
    plants::json::object(PESTS_JSON)
        .map(|o| plants::json::objects(&o, "pests").cloned().collect())
        .unwrap_or_default()
}

fn weeds_full() -> (Vec<plants::json::Obj>, String) {
    plants::json::object(WEEDS_JSON)
        .map(|o| {
            (
                plants::json::objects(&o, "weeds").cloned().collect(),
                plants::json::text(&o, "more"),
            )
        })
        .unwrap_or_default()
}

fn guides() -> Vec<plants::json::Obj> {
    plants::json::object(GUIDES_JSON)
        .map(|o| plants::json::objects(&o, "guides").cloned().collect())
        .unwrap_or_default()
}

fn veggies() -> Vec<plants::json::Obj> {
    plants::json::object(VEGGIES_JSON)
        .map(|o| plants::json::objects(&o, "veggies").cloned().collect())
        .unwrap_or_default()
}

fn months_of(o: &plants::json::Obj, climate: &str) -> Vec<i64> {
    plants::json::obj(o, "sow")
        .map(|s| {
            plants::json::list(s, climate)
                .iter()
                .filter_map(|v| v.as_i64())
                .collect()
        })
        .unwrap_or_default()
}

/// "Every 8 days".
fn every_words(days: i32) -> String {
    if days == 1 {
        "Every day".into()
    } else {
        format!("Every {days} days")
    }
}

/// Whether it's the warm season at the home on show (the water calculator, as 0.20.4).
fn water_warm(t: &plants_logic::keep::Kept, phone: &dyn AppPhone) -> bool {
    let home = views::shown_home(t).or_else(|| t.homes.first());
    let month = plants::dates::month(phone.now(), &plants_logic::phone::tz(phone));
    plants::care::is_warm_season(home, month)
}

fn month_name(m: i64) -> &'static str {
    views::MONTHS
        .get(usize::try_from(m - 1).unwrap_or(0))
        .copied()
        .unwrap_or("")
}

fn build(st: &mut Ui, phone: &dyn AppPhone, key: &str, state: &PageState) -> View {
    let mut v = View::default();
    let t = st.t();
    let u = views::units(&t, phone);
    match key {
        "found" => {
            drop(t);
            let found = st.found.clone().unwrap_or_default();
            let photo = st.found_photos.first().cloned().unwrap_or_default();
            v.picture = st.picture(&photo);
            let t = st.t();
            v.title = "Best matches".into();
            if found.candidates.is_empty() {
                v.header = "No match found".into();
                v.line = "Try a closer photo of a leaf or flower, in daylight, or switch on more sources in Settings.".into();
            }
            let weeds = library::weeds();
            let rows: Vec<(Row, String)> = found
                .candidates
                .iter()
                .enumerate()
                .map(|(i, c)| {
                    let f = plants::identify::flags(c, lib(), &weeds);
                    let mut line = format!("{}%", c.percent());
                    if !c.common.is_empty() {
                        line.push_str(&format!(" · {}", c.scientific));
                    }
                    if f.toxic {
                        line.push_str(" · Toxic to pets");
                    }
                    match f.weed {
                        Some(true) => line.push_str(" · Restricted weed in Queensland"),
                        Some(false) => line.push_str(" · A weed in Queensland"),
                        None => {}
                    }
                    let title = if c.common.is_empty() {
                        c.scientific.clone()
                    } else {
                        c.common.clone()
                    };
                    line_row(&title, &line, None, &format!("candidate:{i}"))
                })
                .collect();
            v.section(Some("Best matches"), rows);
            let mut notes = Vec::new();
            if !found.used.is_empty() {
                notes.push(format!("Checked with {}.", found.used.join(", ")));
            }
            notes.extend(found.problems.iter().cloned());
            v.note = notes.join("\n");
            v.buttons
                .push(("Ask the iNaturalist community".into(), "inat".into()));
            v.buttons
                .push(("Identify another".into(), "identify".into()));
            drop(t);
        }
        "diagnosed" => {
            drop(t);
            let Some((report, ai, plant)) = st.diagnosed.clone() else {
                return v;
            };
            let t = st.t();
            v.title = "Diagnose".into();
            v.header = report.headline.clone();
            v.icon = "pl-diagnose".into();
            v.line = t
                .plant(&plant)
                .map(|p| p.name.clone())
                .unwrap_or_else(|| "A plant".into());
            if report.causes.is_empty() {
                v.section(None, vec![note_row(plants::diagnose::NOTHING_FOUND)]);
            }
            let rows: Vec<(Row, String)> = report
                .causes
                .iter()
                .enumerate()
                .map(|(i, c)| {
                    line_row(
                        &c.title,
                        &c.why,
                        Some(c.verdict.word()),
                        &format!("cause:{i}"),
                    )
                })
                .collect();
            v.section(Some("What it could be"), rows);
            if let Some(a) = ai {
                v.section(Some("AI summary"), vec![note_row(&a)]);
            }
            if !plant.is_empty() {
                v.buttons.push(("Check in a week".into(), "week".into()));
                v.buttons.push(("Save to journal".into(), "journal".into()));
                v.buttons.push(("Open plant".into(), "open_plant".into()));
            }
            v.buttons.push(("Start again".into(), "diagnose".into()));
            let mut notes = Vec::new();
            if !report.sources.is_empty() {
                notes.push(format!("Checked with {}", report.sources.join(", ")));
            }
            notes.extend(report.problems.iter().cloned());
            v.note = notes.join("\n");
        }
        k if k.starts_with("cause:") => {
            let i: usize = k.trim_start_matches("cause:").parse().unwrap_or(0);
            drop(t);
            let Some((report, _, _)) = st.diagnosed.clone() else {
                return v;
            };
            let Some(c) = report.causes.get(i) else {
                return v;
            };
            v.title = c.title.clone();
            v.header = c.title.clone();
            v.line = format!("{}: {}", c.verdict.word(), c.why);
            v.section(
                Some("Natural fixes first"),
                c.steps
                    .iter()
                    .map(|s| note_row(&format!("• {s}")))
                    .collect(),
            );
            if !c.if_needed.is_empty() {
                v.section(Some("If that's not enough"), vec![note_row(&c.if_needed)]);
            }
        }
        "safety" => {
            v.title = "Pet and kid safety".into();
            v.header = "Pet and kid safety".into();
            v.icon = "pl-shield".into();
            v.line = "A guide from the care library and the ASPCA's list, not medical or veterinary advice.".into();
            let house: Vec<String> = t
                .setting("household")
                .and_then(|x| x.as_array().cloned())
                .unwrap_or_default()
                .iter()
                .filter_map(|x| x.as_str().map(|s| s.to_string()))
                .collect();
            let who = if house.is_empty() {
                "Set who lives here to get warnings when you add a toxic plant.".to_string()
            } else {
                house
                    .iter()
                    .map(|h| match h.as_str() {
                        "dog" => "Dogs",
                        "cat" => "Cats",
                        _ => "Young kids",
                    })
                    .collect::<Vec<_>>()
                    .join(", ")
            };
            v.section(
                Some("Who lives here"),
                vec![line_row("Who lives here", &who, None, "who")],
            );
            let toxic: Vec<(Row, String)> = t
                .plants
                .iter()
                .filter(|p| p.is_toxic() && p.is_growing())
                .map(|p| {
                    line_row(
                        &p.name,
                        &if p.toxic_note.is_empty() {
                            "Toxic if eaten".into()
                        } else {
                            p.toxic_note.clone()
                        },
                        None,
                        &format!("plant:{}", p.id),
                    )
                })
                .collect();
            if toxic.is_empty() {
                v.section(
                    Some("Toxic plants"),
                    vec![note_row("None of your plants are known to be toxic")],
                );
            } else {
                v.section(Some("Toxic plants"), toxic);
            }
            let unsure: Vec<(Row, String)> = t
                .plants
                .iter()
                .filter(|p| p.toxicity.is_empty() && p.is_growing())
                .map(|p| {
                    line_row(
                        &p.name,
                        "Check it on the ASPCA list or ask your vet",
                        None,
                        "aspca",
                    )
                })
                .collect();
            v.section(Some("Not sure yet"), unsure);
            let safe: Vec<(Row, String)> = lib()
                .entries
                .iter()
                .filter(|e| e.toxic == "safe" && e.kind == "indoor")
                .take(8)
                .map(|e| line_row(&e.name, &e.sci, None, &format!("entry:{}", e.key)))
                .collect();
            v.section(Some("Pet-safe plants to try"), safe);
            v.section(
                Some("If something's been eaten"),
                vec![
                    line_row(
                        "Poisons Information Centre",
                        "13 11 26, any time, anywhere in Australia",
                        None,
                        "tel:131126",
                    ),
                    line_row("An emergency", "Call 000", None, "tel:000"),
                    note_row("For a pet, call your vet or an after-hours animal hospital."),
                ],
            );
            v.buttons
                .push(("Check the ASPCA list".into(), "aspca".into()));
        }
        "weeds" => {
            v.title = "Queensland weeds".into();
            v.header = "Queensland weeds".into();
            v.icon = "pl-weed".into();
            v.line = "Restricted invasive plants must not be kept, given away or sold. Others are weeds worth keeping in check.".into();
            let (all, _) = weeds_full();
            let list = library::weeds();
            let yours: Vec<(Row, String)> = t
                .plants
                .iter()
                .filter_map(|p| {
                    library::weed_for(&list, &p.scientific).map(|w| {
                        line_row(
                            &p.name,
                            &format!(
                                "{} · {}",
                                w.name,
                                if w.status == "restricted" {
                                    "Restricted"
                                } else {
                                    "A weed"
                                }
                            ),
                            None,
                            &format!("weed:{}", w.key),
                        )
                    })
                })
                .collect();
            v.section(Some("Yours"), yours);
            let row_of = |o: &plants::json::Obj| {
                line_row(
                    &plants::json::text(o, "name"),
                    &plants::json::text(o, "sci"),
                    None,
                    &format!("weed:{}", plants::json::text(o, "key")),
                )
            };
            v.section(
                Some("Restricted"),
                all.iter()
                    .filter(|o| plants::json::text(o, "status") == "restricted")
                    .map(row_of)
                    .collect(),
            );
            v.section(
                Some("Other weeds"),
                all.iter()
                    .filter(|o| plants::json::text(o, "status") != "restricted")
                    .map(row_of)
                    .collect(),
            );
            v.buttons.push((
                "Biosecurity Queensland: 13 25 23".into(),
                "tel:132523".into(),
            ));
            v.buttons.push(("Read more".into(), "weeds_more".into()));
        }
        k if k.starts_with("weed:") => {
            let key = k.trim_start_matches("weed:");
            let (all, _) = weeds_full();
            if let Some(o) = all.iter().find(|o| plants::json::text(o, "key") == key) {
                v.title = plants::json::text(o, "name");
                v.header = plants::json::text(o, "name");
                v.line = format!(
                    "{} · {}",
                    plants::json::text(o, "sci"),
                    if plants::json::text(o, "status") == "restricted" {
                        "Restricted invasive plant"
                    } else {
                        "A weed"
                    }
                );
                for (label, field) in [
                    ("What it looks like", "look"),
                    ("Why it's a problem", "why"),
                    ("How to remove it", "remove"),
                    ("Instead, try", "instead"),
                ] {
                    let text = plants::json::text(o, field);
                    if !text.is_empty() {
                        v.section(Some(label), vec![note_row(&text)]);
                    }
                }
            }
        }
        "pests" => {
            v.title = "Pest guide".into();
            v.header = "Pest guide".into();
            v.icon = "pl-bug".into();
            v.line = "The common ones, and how to deal with them: natural fixes first.".into();
            v.section(
                None,
                pests()
                    .iter()
                    .map(|p| {
                        line_row(
                            &plants::json::text(p, "name"),
                            &plants::json::text(p, "signs"),
                            None,
                            &format!("pest:{}", plants::json::text(p, "key")),
                        )
                    })
                    .collect(),
            );
        }
        k if k.starts_with("pest:") => {
            let key = k.trim_start_matches("pest:");
            if let Some(p) = pests().iter().find(|p| plants::json::text(p, "key") == key) {
                v.title = plants::json::text(p, "name");
                v.header = plants::json::text(p, "name");
                v.line = plants::json::text(p, "what");
                v.section(
                    Some("Signs"),
                    vec![note_row(&plants::json::text(p, "signs"))],
                );
                v.section(
                    Some("Natural fixes first"),
                    plants::json::words(p, "steps")
                        .iter()
                        .map(|s| note_row(&format!("• {s}")))
                        .collect(),
                );
                let more = plants::json::text(p, "ifNeeded");
                if !more.is_empty() {
                    v.section(Some("If that's not enough"), vec![note_row(&more)]);
                }
            }
        }
        "water" => {
            v.title = "Water calculator".into();
            v.header = "Water calculator".into();
            v.icon = "pl-water".into();
            v.line =
                "A starting point. Always check the mix with your finger before watering.".into();
            let warm = water_warm(&t, phone);
            let light = Light::of(&state.light);
            let thirst = tools::THIRSTS
                .iter()
                .find(|x| x.0 == state.thirst)
                .map_or("", |x| x.1);
            let light_words = light
                .and_then(|l| Light::ALL.iter().position(|x| *x == l))
                .and_then(|i| forms::LIGHTS.get(i).copied())
                .unwrap_or("");
            v.section(
                None,
                vec![
                    line_row(
                        "Pot size (across the top)",
                        "",
                        Some(&units::pot(state.pot, u.metric)),
                        "water_pot",
                    ),
                    line_row("Kind of plant", "", Some(thirst), "water_thirst"),
                    line_row("Light", "", Some(light_words), "water_light"),
                ],
            );
            let (ml, every) = tools::water(state.pot, &state.thirst, light, warm);
            v.section(
                Some("About right"),
                vec![
                    note_row(&units::water(ml, u.metric)),
                    note_row(&format!(
                        "{} · {}",
                        every_words(every),
                        if warm {
                            "warm season"
                        } else {
                            "cool or dry season"
                        }
                    )),
                    note_row(if u.metric {
                        "Water until it just runs out the bottom. Water when the top 2–3 cm of mix is dry, even if it's sooner or later than this."
                    } else {
                        "Water until it just runs out the bottom. Water when the top inch of mix is dry, even if it's sooner or later than this."
                    }),
                ],
            );
            if t.plants.iter().any(|p| p.is_growing() && !p.view_only) {
                v.buttons
                    .push(("Use for a plant".into(), "water_use".into()));
            }
        }
        "repot" => {
            v.title = "Repot checker".into();
            v.header = "Repot checker".into();
            v.icon = "pl-pot".into();
            v.line = "Whether it's time for a bigger pot, from what you can see.".into();
            let p = t.plant(&state.plant).cloned();
            let now = phone.now();
            let (title, line) = match &p {
                Some(p) => {
                    let repotted = p
                        .log
                        .iter()
                        .rev()
                        .find(|e| e.kind == kind::REPOT)
                        .map(|e| e.at);
                    let mut line = match repotted {
                        Some(at) => format!("Repotted {}", views::day_words(at, phone)),
                        None => format!("Added {}", views::day_words(p.created, phone)),
                    };
                    if p.pot_cm > 0 {
                        line.push_str(&format!(" · {}", units::pot(p.pot_cm, u.metric)));
                    }
                    (p.name.clone(), line)
                }
                None => ("Any plant".to_string(), String::new()),
            };
            v.section(
                Some("Which plant?"),
                vec![line_row(&title, &line, Some("Change"), "repot_plant")],
            );
            let signs: Vec<(Row, String)> = tools::REPOT_SIGNS
                .iter()
                .map(|(k, words)| {
                    toggle_row(words, "", state.signs.contains(*k), &format!("sign:{k}"))
                })
                .collect();
            v.section(Some("What do you see?"), signs);
            let years = p.as_ref().map_or(0.0, |p| {
                let since = p
                    .log
                    .iter()
                    .rev()
                    .find(|e| e.kind == kind::REPOT)
                    .map_or(p.created, |e| e.at);
                (now - since) as f64 / (365.25 * 86_400_000.0)
            });
            let seen: Vec<&str> = state.signs.iter().map(String::as_str).collect();
            let verdict = tools::repot(&seen, years);
            let mut rows = vec![note_row(verdict.words())];
            if years >= 2.0 {
                rows.push(note_row(&format!(
                    "It's been {} years in the same mix.",
                    years as i64
                )));
            }
            if verdict != tools::Repot::NotYet {
                let home = p
                    .as_ref()
                    .and_then(|p| t.home(&p.home_id))
                    .or_else(|| views::shown_home(&t))
                    .or_else(|| t.homes.first());
                let month = plants::dates::month(now, &plants_logic::phone::tz(phone));
                rows.push(note_row(if plants::care::is_warm_season(home, month) {
                    "Now's a good time: it's the growing season."
                } else {
                    "If you can, wait for spring or the start of the growing season."
                }));
                if let Some(cm) = p.as_ref().map(|p| p.pot_cm).filter(|cm| *cm > 0) {
                    rows.push(note_row(&format!(
                        "Next pot: about {} across.",
                        units::pot(tools::next_pot(cm), u.metric)
                    )));
                }
                for tip in [
                    "• Go up just one size; a much bigger pot stays wet.",
                    "• Use fresh mix made for the plant, in a pot with drainage holes.",
                    "• Water well, keep it out of strong sun for a week, and don't feed for a month.",
                ] {
                    rows.push(note_row(tip));
                }
                if p.as_ref().is_some_and(|p| !p.view_only) {
                    v.buttons
                        .push(("I've repotted it".into(), "repotted".into()));
                }
            }
            v.section(Some("Verdict"), rows);
        }
        "sensors" => {
            v.title = "Soil sensors".into();
            v.header = "Soil sensors".into();
            v.icon = "pl-sensor".into();
            v.line = "Soil moisture sensors from Home Assistant, through your Plenty Connect server. A plant with a sensor is watered when its soil is drier than its \"dry below\".".into();
            let list = plants_logic::outside::sensors(&t);
            if list.is_empty() {
                v.section(None, vec![note_row(if Ui::joined(phone) { "No soil sensors yet. Pull to check again, or add them in Home Assistant." } else { "Join Plenty Connect first: your server keeps Home Assistant's address for the household." })]);
            }
            let rows: Vec<(Row, String)> = list
                .iter()
                .map(|s| {
                    let plant = t.plants.iter().find(|p| p.sensor == s.entity);
                    let line = match plant {
                        Some(p) => format!("{} · dry below {}%", p.name, p.dry_below),
                        None => "Not set to a plant".into(),
                    };
                    line_row(
                        &s.name,
                        &line,
                        Some(&format!("{}%", s.value)),
                        &format!("sensor:{}", s.entity),
                    )
                })
                .collect();
            v.section(Some("Sensors"), rows);
            v.buttons
                .push(("Check again".into(), "sensors_refresh".into()));
        }
        "away" => {
            v.title = "Away mode".into();
            v.header = "Away mode".into();
            v.icon = "pl-away".into();
            v.line = "Away mode pauses your reminders until you're back, and makes a note for whoever's watering.".into();
            let until = t.number("away_until", 0);
            let away = plants::care::away(until, phone.now());
            let mut rows = vec![line_row(
                if away { "Away until" } else { "Away until…" },
                "",
                Some(&if away {
                    views::day_words(until, phone)
                } else {
                    "Pick a date".into()
                }),
                "away_date",
            )];
            if away {
                rows.push(line_row(
                    "I'm home",
                    "Reminders start again",
                    None,
                    "away_off",
                ));
            }
            v.section(None, rows);
            v.buttons
                .push(("Share a note for your plant sitter".into(), "sitter".into()));
        }
        "labels" => {
            v.title = "Pot labels".into();
            v.header = "Pot labels".into();
            v.icon = "pl-qr".into();
            v.line = "Pick plants for a sheet of labels (15 to an A4). Scan a label's code with Scan a pot label to open its plant.".into();
            let rows: Vec<(Row, String)> = t
                .plants
                .iter()
                .filter(|p| p.status != status::GONE)
                .map(|p| {
                    toggle_row(
                        &p.name,
                        &views::place(&t, p, true),
                        state.picked.contains(&p.id),
                        &format!("pick:{}", p.id),
                    )
                })
                .collect();
            v.section(Some(&format!("{} picked", state.picked.len())), rows);
            v.buttons
                .push(("Make the labels".into(), "labels_make".into()));
            v.buttons
                .push(("Scan a pot label".into(), "label_scan".into()));
        }
        "propagation" => {
            v.title = "Propagation".into();
            v.header = "Propagation".into();
            v.icon = "pl-cutting".into();
            v.line =
                "Cuttings and pups on the go. Mark one Rooted when it's ready to grow on.".into();
            let rows: Vec<(Row, String)> = t
                .plants
                .iter()
                .filter(|p| p.status == status::PROPAGATING)
                .map(|p| {
                    let from = t
                        .plant(&p.parent_id)
                        .map(|x| format!("From {}", x.name))
                        .unwrap_or_default();
                    line_row(
                        &p.name,
                        &format!(
                            "{from}{}Started {}",
                            if from.is_empty() { "" } else { " · " },
                            views::day_words(p.created, phone)
                        ),
                        Some("Rooted"),
                        &format!("rooted:{}", p.id),
                    )
                })
                .collect();
            if rows.is_empty() {
                v.section(None, vec![note_row("No cuttings on the go.")]);
            }
            v.section(Some("On the go"), rows);
            v.buttons.push(("Add a cutting".into(), "cutting".into()));
        }
        "veggies" => {
            let home = views::shown_home(&t).or_else(|| t.homes.first());
            let climate = home
                .map(|h| h.climate.clone())
                .unwrap_or_else(|| "temperate".into());
            let now_m = i64::from(plants::dates::month(
                phone.now(),
                &plants_logic::phone::tz(phone),
            ));
            let m = if state.month == 0 {
                now_m
            } else {
                i64::from(state.month)
            };
            v.title = "Veggie calendar".into();
            v.header = format!("Sow in {}", month_name(m));
            v.icon = "pl-calendar".into();
            v.line = format!(
                "For a {} climate{}. Change it in the home's climate.",
                plants::model::Climate::of(&climate).key(),
                home.map(|h| format!(" ({})", h.name)).unwrap_or_default()
            );
            let all = veggies();
            let now: Vec<(Row, String)> = all
                .iter()
                .filter(|o| months_of(o, &climate).contains(&m))
                .map(|o| line_row(&plants::json::text(o, "name"), "", None, ""))
                .collect();
            if now.is_empty() {
                v.section(
                    Some("This month"),
                    vec![note_row(
                        "Nothing to sow this month: a good time to feed the soil.",
                    )],
                );
            } else {
                v.section(Some("This month"), now);
            }
            let year: Vec<(Row, String)> = all
                .iter()
                .map(|o| {
                    let ms = months_of(o, &climate);
                    let words = ms
                        .iter()
                        .map(|x| month_name(*x).chars().take(3).collect::<String>())
                        .collect::<Vec<_>>()
                        .join(", ");
                    line_row(&plants::json::text(o, "name"), &words, None, "")
                })
                .collect();
            v.section(Some("The year"), year);
            v.buttons.push(("Another month".into(), "veg_month".into()));
        }
        "supplies" => {
            v.title = "Supplies".into();
            v.header = "Supplies".into();
            v.icon = "pl-box".into();
            v.line =
                "Potting mix, fertiliser, sprays and pots: what you have, and what's running low."
                    .into();
            let rows: Vec<(Row, String)> = t
                .supplies
                .iter()
                .map(|s| {
                    let mut line = s.amount.clone();
                    if s.low {
                        line = if line.is_empty() {
                            "Running low".into()
                        } else {
                            format!("{line} · Running low")
                        };
                    }
                    line_row(&s.name, &line, None, &format!("supply:{}", s.id))
                })
                .collect();
            if rows.is_empty() {
                v.section(None, vec![note_row("Nothing here yet.")]);
            }
            v.section(None, rows);
            v.buttons.push(("Add a supply".into(), "supply_add".into()));
        }
        "guides" => {
            v.title = "Care guides".into();
            v.header = "Care guides".into();
            v.icon = "pl-note".into();
            v.line = "The basics, and every plant in the care library.".into();
            let rows: Vec<(Row, String)> = guides()
                .iter()
                .enumerate()
                .map(|(i, g)| {
                    line_row(
                        &plants::json::text(g, "title"),
                        "",
                        None,
                        &format!("guide:{i}"),
                    )
                })
                .collect();
            v.section(Some("Guides"), rows);
            v.section(
                Some("The care library"),
                vec![line_row(
                    "Search the care library",
                    &format!("{} plants", lib().entries.len()),
                    None,
                    "library",
                )],
            );
        }
        k if k.starts_with("guide:") => {
            let i: usize = k.trim_start_matches("guide:").parse().unwrap_or(0);
            if let Some(g) = guides().get(i) {
                v.title = plants::json::text(g, "title");
                v.header = plants::json::text(g, "title");
                v.section(
                    None,
                    plants::json::words(g, "points")
                        .iter()
                        .map(|p| note_row(&format!("• {p}")))
                        .collect(),
                );
            }
        }
        k if k.starts_with("entry:") => {
            if let Some(e) = lib().get(k.trim_start_matches("entry:")) {
                v.title = e.name.clone();
                v.header = e.name.clone();
                v.line = e.sci.clone();
                let mut facts = vec![note_row(&format!(
                    "Water every {} days in the warm season{}",
                    e.water_warm,
                    if e.water_cool > 0 {
                        format!(", {} in the cool", e.water_cool)
                    } else {
                        ", resting dry in the cool".into()
                    }
                ))];
                if let Some(l) = Light::of(&e.light) {
                    facts.push(note_row(&format!(
                        "Needs {}",
                        views::light_name(l).to_lowercase()
                    )));
                }
                facts.push(note_row(if e.is_toxic() {
                    "Toxic to pets"
                } else if e.toxic == "safe" {
                    "Not known to be toxic to cats and dogs"
                } else {
                    "Not sure if it's safe for pets"
                }));
                v.section(Some("Care"), facts);
                if !e.about.is_empty() {
                    v.section(Some("About it"), vec![note_row(&e.about)]);
                }
                v.section(
                    Some("Tips"),
                    e.tips.iter().map(|x| note_row(&format!("• {x}"))).collect(),
                );
                v.buttons
                    .push(("Add to my plants".into(), format!("add_entry:{}", e.key)));
            }
        }
        "homes" => {
            v.title = "Homes and spots".into();
            v.header = "Homes and spots".into();
            v.icon = "pl-home".into();
            v.line = "Each home has its town, its weather and climate, and spots with their light."
                .into();
            let rows: Vec<(Row, String)> = t
                .homes
                .iter()
                .map(|h| {
                    let n = t.plants.iter().filter(|p| p.home_id == h.id).count();
                    let place = if h.place.is_empty() {
                        "No town set".to_string()
                    } else {
                        h.place.clone()
                    };
                    line_row(
                        &h.name,
                        &format!(
                            "{place} · {n} {} · {} {}",
                            if n == 1 { "plant" } else { "plants" },
                            h.spots.len(),
                            if h.spots.len() == 1 { "spot" } else { "spots" }
                        ),
                        None,
                        &format!("home:{}", h.id),
                    )
                })
                .collect();
            v.section(None, rows);
            v.buttons.push(("Add a home".into(), "home_add".into()));
        }
        k if k.starts_with("home:") => {
            let id = k.trim_start_matches("home:");
            if let Some(h) = t.home(id) {
                v.title = h.name.clone();
                v.header = h.name.clone();
                v.line = format!(
                    "{} · {}",
                    if h.place.is_empty() {
                        "No town set"
                    } else {
                        &h.place
                    },
                    {
                        let key = plants::model::Climate::of(&h.climate).key();
                        crate::forms::CLIMATES
                            .iter()
                            .find(|c| c.0 == key)
                            .map_or(key, |c| c.1)
                    }
                );
                v.section(
                    None,
                    vec![
                        line_row(
                            "Edit this home",
                            "Name, town, climate",
                            None,
                            &format!("home_edit:{id}"),
                        ),
                        // 0.20.4's Share with someone on a home: the household, a phone nearby, or as words
                        line_row(
                            "Share this home",
                            "With its plants",
                            None,
                            &format!("home_share:{id}"),
                        ),
                    ],
                );
                let spots: Vec<(Row, String)> = h
                    .spots
                    .iter()
                    .map(|s| {
                        let light = Light::of(&s.light).map(views::light_name).unwrap_or("");
                        let mut line = light.to_string();
                        if s.lux > 0 {
                            line.push_str(&format!(
                                " · {}",
                                plants::units::light(f64::from(s.lux), u.metric)
                            ));
                        }
                        if s.outdoors {
                            line.push_str(" · Outdoors");
                        }
                        line_row(&s.name, &line, None, &format!("spot:{id}:{}", s.id))
                    })
                    .collect();
                v.section(Some("Spots"), spots);
                v.buttons
                    .push(("Add a spot".into(), format!("spot_add:{id}")));
            }
        }
        k if k.starts_with("report:") => {
            let id = k.trim_start_matches("report:");
            if let Some(p) = t.plant(id) {
                v.title = "Progress report".into();
                v.header = p.name.clone();
                v.line = "A PDF of how it has grown and been looked after, to keep, print or send"
                    .into();
                let (from, to) = report_span(state, phone);
                let over: Vec<(Row, String)> = plants::progress::OVER
                    .iter()
                    .map(|(name, days)| {
                        let d = days.unwrap_or(0);
                        let chosen = state.over == d;
                        line_row(
                            name,
                            "",
                            if chosen { Some("Chosen") } else { None },
                            &format!("over:{d}"),
                        )
                    })
                    .chain(std::iter::once(line_row(
                        "Pick dates",
                        "",
                        if state.over < 0 { Some("Chosen") } else { None },
                        "over_pick",
                    )))
                    .collect();
                v.section(Some("Over"), over);
                v.section(
                    None,
                    vec![note_row(&plants_logic::pdf::report_line(
                        p, phone, from, to,
                    ))],
                );
                let parts = [
                    "Photos, first and latest",
                    "Measurements and the chart",
                    "Care: watering, feeding, on time",
                    "Health checks and Diagnose",
                    "Notes",
                ];
                v.section(
                    Some("What's in it"),
                    parts
                        .iter()
                        .enumerate()
                        .map(|(i, n)| {
                            toggle_row(
                                n,
                                "",
                                state.parts.get(i).copied().unwrap_or(false),
                                &format!("part:{i}"),
                            )
                        })
                        .collect(),
                );
                v.buttons
                    .push(("Make the report".into(), "report_make".into()));
            }
        }
        _ => {}
    }
    v
}

fn report_span(state: &PageState, phone: &dyn AppPhone) -> (i64, i64) {
    let now = phone.now();
    match state.over {
        0 => (0, now),
        d if d > 0 => (now - d * plants::dates::DAY, now),
        _ => (state.from, if state.to > 0 { state.to } else { now }),
    }
}

/// Something on a page done.
fn act_on(win: &PlantsWindow, st: &mut Ui, phone: &dyn AppPhone, what: &str) {
    let by = st.me(phone);
    let key = st.page.as_ref().map(|o| o.key.clone()).unwrap_or_default();
    if what.is_empty() {
        return;
    }
    if let Some(tel) = what.strip_prefix("tel:") {
        phone.open_link(&format!("tel:{tel}"));
        return;
    }
    if let Some(id) = what.strip_prefix("plant:") {
        screens::open_plant(win, st, phone, id);
        return;
    }
    for prefix in ["weed:", "pest:", "guide:", "entry:", "home:", "cause:"] {
        if what.starts_with(prefix) {
            open(win, st, phone, what);
            return;
        }
    }
    if let Some(i) = what.strip_prefix("candidate:") {
        let key = format!("candidate:{i}");
        let mut items: Vec<(String, String, bool)> = vec![
            ("Add to my plants".into(), "add".into(), false),
            ("Add to wishlist".into(), "wish".into(), false),
            ("Ask the iNaturalist community".into(), "inat".into(), false),
        ];
        // your own web pages about a plant (Sources and AI › About a plant): "Read on …" (0.20.4's chips)
        let links: Vec<(String, String)> = {
            let t = st.t();
            plants_logic::sources::active(&t, phone, "info")
                .into_iter()
                .filter(|x| x.kind == plants_logic::sources::KIND_LINK && !x.url.is_empty())
                .map(|x| (format!("Read on {}", x.name), x.id))
                .collect()
        };
        for (label, id) in links {
            items.push((label, format!("link:{id}"), false));
        }
        menu(win, st, &key, items);
        return;
    }
    if let Some(e) = what.strip_prefix("sensor:") {
        let key = format!("sensor:{e}");
        menu(
            win,
            st,
            &key,
            vec![
                ("Set its plant".into(), "plant".into(), false),
                ("Dry below".into(), "dry".into(), false),
            ],
        );
        return;
    }
    if let Some(id) = what.strip_prefix("rooted:") {
        let _ = act::set_status(&mut st.t(), phone, id, status::GROWING);
        say(win, Some("Rooted: it's one of your plants now".into()));
        show_key(win, st, phone, &key);
        return;
    }
    if let Some(id) = what.strip_prefix("supply:") {
        forms::open_supply(win, st, Some(id));
        return;
    }
    if let Some(id) = what.strip_prefix("home_edit:") {
        forms::open_home(win, st, phone, Some(id));
        return;
    }
    if let Some(id) = what.strip_prefix("home_share:") {
        let mine = st.t().home(id).is_some_and(|h| h.remote.is_mine());
        let mut items: Vec<(String, String, bool)> = Vec::new();
        if crate::Ui::joined(phone) && mine {
            items.push((
                "Everyone in the household can edit".into(),
                "household".into(),
                false,
            ));
            items.push((
                "The household can view".into(),
                "household:view".into(),
                false,
            ));
            items.push(("Only you".into(), "private".into(), false));
        }
        items.push(("Send to a phone nearby".into(), "nearby".into(), false));
        items.push(("Send as words".into(), "words".into(), false));
        menu(win, st, &format!("home_share:{id}"), items);
        return;
    }
    if let Some(rest) = what.strip_prefix("spot:") {
        if let Some((h, s)) = rest.split_once(':') {
            forms::open_spot(win, st, h, Some(s));
        }
        return;
    }
    if let Some(h) = what.strip_prefix("spot_add:") {
        forms::open_spot(win, st, h, None);
        return;
    }
    if let Some(k) = what.strip_prefix("add_entry:") {
        let name = lib().get(k).map(|e| e.name.clone()).unwrap_or_default();
        let sci = lib().get(k).map(|e| e.sci.clone()).unwrap_or_default();
        forms::open_new_plant(win, st, phone, &name, k, &sci, false, Vec::new());
        return;
    }
    if let Some(d) = what.strip_prefix("over:") {
        if let Some(o) = st.page.as_mut() {
            o.state.over = d.parse().unwrap_or(182);
        }
        show_key(win, st, phone, &key);
        return;
    }
    match what {
        "inat" => {
            let best = st
                .found
                .as_ref()
                .and_then(|f| f.candidates.first())
                .map(|c| c.scientific.clone())
                .unwrap_or_default();
            phone.open_link(&plants_logic::identify::inaturalist(&best));
        }
        "identify" => {
            go_back(win, st, phone);
            forms::open_identify(win, st, phone, Vec::new());
        }
        "diagnose" => {
            let plant = st
                .diagnosed
                .as_ref()
                .map(|d| d.2.clone())
                .unwrap_or_default();
            go_back(win, st, phone);
            forms::open_diagnose(win, st, phone, &plant);
        }
        "week" | "journal" | "open_plant" => {
            let Some((report, _, plant)) = st.diagnosed.clone() else {
                return;
            };
            let why = report
                .top()
                .map(|c| c.title.to_lowercase())
                .unwrap_or_else(|| report.headline.to_lowercase());
            match what {
                "week" => {
                    let _ = act::follow_up(&mut st.t(), phone, &plant, 7, &why, &by);
                    say(win, Some("It'll remind you in a week".into()));
                }
                "journal" => {
                    let _ = act::add_note(
                        &mut st.t(),
                        phone,
                        &plant,
                        &format!("Diagnosed: {}", report.headline),
                        &by,
                    );
                    say(win, Some("Saved to its journal".into()));
                }
                _ => screens::open_plant(win, st, phone, &plant),
            }
        }
        "who" => {
            st.nav = plenty_ui::shared::Nav::default();
            st.nav.open(plants_logic::pages::CARE);
            push(st, Place::Settings);
            show_settings(win, st, phone);
            win.set_screen(1);
        }
        "aspca" => phone.open_link(
            "https://www.aspca.org/pet-care/animal-poison-control/toxic-and-non-toxic-plants",
        ),
        "weeds_more" => {
            let (_, more) = weeds_full();
            phone.open_link(&more);
        }
        "sensors_refresh" => {
            if let Some(c) = phone.client().filter(|c| c.is_joined()) {
                let problem = plants_logic::outside::fetch_sensors(
                    &mut st.t(),
                    phone,
                    &crate::kept::ClientServer(&c),
                    true,
                );
                say(win, problem);
            } else {
                say(win, Some("Join Plenty Connect first.".into()));
            }
            show_key(win, st, phone, &key);
        }
        "away_date" => {
            let until = st
                .t()
                .number("away_until", 0)
                .max(phone.now() + 7 * plants::dates::DAY);
            ask_date(win, st, phone, "away", until, "Away until");
        }
        "away_off" => {
            let _ = act::set_away(&mut st.t(), phone, 0);
            plants_logic::remind::plan(&st.t(), phone, lib());
            show_key(win, st, phone, &key);
        }
        "sitter" => {
            let until = st.t().number("away_until", 0);
            let words = if until > phone.now() {
                views::day_words(until, phone)
            } else {
                "I'm back".into()
            };
            let note = plants_logic::act::sitter_note(&st.t(), &words);
            phone.share_text("Plant care while I'm away", &note);
        }
        "labels_make" => {
            let picked = st
                .page
                .as_ref()
                .map(|o| o.state.picked.clone())
                .unwrap_or_default();
            if picked.is_empty() {
                say(win, Some("Pick a plant first.".into()));
                return;
            }
            let prefix = phone.client().and_then(|c| c.prefix());
            let pdf = {
                let t = st.t();
                let list: Vec<&plants::model::Plant> =
                    t.plants.iter().filter(|p| picked.contains(&p.id)).collect();
                plants_logic::pdf::labels(&t, &list, prefix.as_deref())
            };
            match pdf {
                Ok(b) => {
                    if let Err(e) = phone.print_pdf("Pot labels.pdf", &b) {
                        say(win, Some(e));
                    }
                }
                Err(e) => say(win, Some(e)),
            }
        }
        "label_scan" => screens::scan_label(win, phone),
        "cutting" => open_pick(win, st, phone, "cutting_of"),
        "veg_month" => {
            let options: Vec<(String, String)> = (1..=12)
                .map(|m| (m.to_string(), month_name(m).to_string()))
                .collect();
            choose(win, st, "veg_month", "Month", options, "");
        }
        "water_pot" => {
            let metric = views::units(&st.t(), phone).metric;
            let now = st.page.as_ref().map(|o| o.state.pot).unwrap_or(18);
            let options = tools::POT_SIZES
                .iter()
                .map(|cm| (cm.to_string(), units::pot(*cm, metric)))
                .collect();
            choose(
                win,
                st,
                "water_pot",
                "Pot size (across the top)",
                options,
                &now.to_string(),
            );
        }
        "water_thirst" => {
            let now = st
                .page
                .as_ref()
                .map(|o| o.state.thirst.clone())
                .unwrap_or_default();
            let options = tools::THIRSTS
                .iter()
                .map(|(k, w)| ((*k).to_string(), (*w).to_string()))
                .collect();
            choose(win, st, "water_thirst", "Kind of plant", options, &now);
        }
        "water_light" => {
            let now = st
                .page
                .as_ref()
                .map(|o| o.state.light.clone())
                .unwrap_or_default();
            let options = Light::ALL
                .iter()
                .zip(forms::LIGHTS)
                .map(|(l, w)| (l.key().to_string(), w.to_string()))
                .collect();
            choose(win, st, "water_light", "Light", options, &now);
        }
        "water_use" => {
            let options: Vec<(String, String)> = {
                let t = st.t();
                let mut list: Vec<_> = t
                    .plants
                    .iter()
                    .filter(|p| p.is_growing() && !p.view_only)
                    .map(|p| (p.id.clone(), p.name.clone()))
                    .collect();
                list.sort_by_key(|x| x.1.to_lowercase());
                list
            };
            choose(win, st, "water_use", "Use for a plant", options, "");
        }
        "repot_plant" => {
            let mut options: Vec<(String, String)> = {
                let t = st.t();
                let mut list: Vec<_> = t
                    .plants
                    .iter()
                    .filter(|p| p.is_growing())
                    .map(|p| (p.id.clone(), p.name.clone()))
                    .collect();
                list.sort_by_key(|x| x.1.to_lowercase());
                list
            };
            options.push((String::new(), "Any plant".into()));
            let now = st
                .page
                .as_ref()
                .map(|o| o.state.plant.clone())
                .unwrap_or_default();
            choose(win, st, "repot_plant", "Which plant?", options, &now);
        }
        "repotted" => {
            let metric = views::units(&st.t(), phone).metric;
            let options = tools::NEW_POT_SIZES
                .iter()
                .map(|cm| {
                    (
                        cm.to_string(),
                        if *cm == 0 {
                            "Same pot, fresh mix".to_string()
                        } else {
                            units::pot(*cm, metric)
                        },
                    )
                })
                .collect();
            choose(win, st, "repotted", "New pot size", options, "");
        }
        "supply_add" => forms::open_supply(win, st, None),
        "library" => open_library(win, st, phone, "read"),
        "home_add" => forms::open_home(win, st, phone, None),
        "over_pick" => {
            let from = st
                .page
                .as_ref()
                .map(|o| o.state.from)
                .filter(|f| *f > 0)
                .unwrap_or(phone.now() - 182 * plants::dates::DAY);
            ask_date(win, st, phone, "report_from", from, "From");
        }
        "report_make" => {
            let id = key.trim_start_matches("report:").to_string();
            let state = st
                .page
                .as_ref()
                .map(|o| o.state.clone())
                .unwrap_or_default();
            let (from, to) = report_span(&state, phone);
            let parts = plants_logic::pdf::Parts {
                photos: state.parts[0],
                growth: state.parts[1],
                care: state.parts[2],
                health: state.parts[3],
                notes: state.parts[4],
            };
            let made = {
                let t = st.t();
                t.plant(&id).cloned().map(|p| {
                    (
                        plants_logic::pdf::report(&t, phone, &p, from, to, parts),
                        plants_logic::pdf::report_name(&p, phone),
                    )
                })
            };
            if let Some((r, name)) = made {
                match r {
                    Ok(b) => {
                        if let Err(e) = phone.print_pdf(&name, &b) {
                            say(win, Some(e));
                        }
                    }
                    Err(e) => say(win, Some(e)),
                }
            }
        }
        _ => {}
    }
}

/// Switch to: homes.
pub(crate) fn open_switch(win: &PlantsWindow, st: &mut Ui, phone: &dyn AppPhone) {
    let _ = phone;
    show_switch(win, st, "");
    win.set_sw_search(SharedString::new());
    win.set_screen(14);
}

fn show_switch(win: &PlantsWindow, st: &Ui, q: &str) {
    let q = q.trim().to_lowercase();
    let tiles: Vec<crate::PickerTile> = views::homes_tiles(&st.t())
        .into_iter()
        .filter(|(_, n, line, _)| {
            q.is_empty() || n.to_lowercase().contains(&q) || line.to_lowercase().contains(&q)
        })
        .map(|(id, name, line, on)| crate::PickerTile {
            id: id.clone().into(),
            name: name.into(),
            icon: icon(if id.is_empty() {
                "pl-plants"
            } else {
                "pl-home"
            }),
            on,
            detail: line.into(),
        })
        .collect();
    let lines: Vec<crate::PickerLine> = tiles
        .chunks(2)
        .map(|c| crate::PickerLine {
            label: SharedString::new(),
            left: c.first().cloned().unwrap_or_default(),
            right: c.get(1).cloned().unwrap_or_default(),
            two: c.len() == 2,
        })
        .collect();
    win.set_sw_lines(ModelRc::new(VecModel::from(lines)));
}

/// The care library search: to add a plant (`add`), for a plant's Care from (`care`), or to read (`read`).
pub(crate) fn open_library(win: &PlantsWindow, st: &mut Ui, _phone: &dyn AppPhone, what: &str) {
    st.picking = Some(Picking {
        what: format!("library:{what}"),
        items: Vec::new(),
    });
    win.set_pk_title(
        if what == "add" {
            "Add by name"
        } else {
            "The care library"
        }
        .into(),
    );
    win.set_pk_hint("Search the care library".into());
    win.set_pk_search(SharedString::new());
    win.set_pk_note(
        if what == "add" {
            "Not there? Type its name and pick Add as typed."
        } else {
            ""
        }
        .into(),
    );
    show_library(win, st, "");
    win.set_screen(18);
}

fn show_library(win: &PlantsWindow, st: &mut Ui, q: &str) {
    let Some(p) = st.picking.as_mut() else { return };
    let adding = p.what == "library:add";
    let care = p.what == "library:care";
    let mut items: Vec<(String, String, String)> = Vec::new();
    if adding && !q.trim().is_empty() {
        items.push((
            format!("typed:{}", q.trim()),
            format!("Add as typed: {}", q.trim()),
            "Not from the care library".into(),
        ));
    }
    if care {
        items.push((String::new(), "None".into(), "Set its care by hand".into()));
    }
    let list: Vec<&plants::library::Entry> = if q.trim().is_empty() {
        lib().entries.iter().collect()
    } else {
        lib().search(q)
    };
    items.extend(
        list.into_iter()
            .take(200)
            .map(|e| (e.key.clone(), e.name.clone(), e.sci.clone())),
    );
    win.set_pk_label(
        if q.trim().is_empty() {
            "Plants"
        } else {
            "Matches"
        }
        .into(),
    );
    win.set_pk_items(ModelRc::new(VecModel::from(pick_items(&items))));
    p.items = items;
}

fn pick_items(items: &[(String, String, String)]) -> Vec<ListPickItem> {
    items
        .iter()
        .map(|(id, name, line)| ListPickItem {
            id: id.clone().into(),
            icon: slint::Image::default(),
            has_icon: false,
            name: name.clone().into(),
            line: line.clone().into(),
            value: SharedString::new(),
            picture: slint::Image::default(),
            has_picture: false,
            chosen: false,
            spoken: format!("{name}, {line}").into(),
        })
        .collect()
}

/// A picker of homes, spots or plants for `what` (`form_home`, `form_spot`, `form_plant`, `move_home`, `move_spot`,
/// `cutting_of`, `sensor_plant`).
pub(crate) fn open_pick(win: &PlantsWindow, st: &mut Ui, _phone: &dyn AppPhone, what: &str) {
    let items: Vec<(String, String, String)> = {
        let t = st.t();
        match what {
            "form_home" | "move_home" => t
                .homes
                .iter()
                .map(|h| (h.id.clone(), h.name.clone(), h.place.clone()))
                .chain(std::iter::once((
                    String::new(),
                    "No home".into(),
                    String::new(),
                )))
                .collect(),
            "form_spot" | "move_spot" => {
                let home = if what == "form_spot" {
                    st.form
                        .as_ref()
                        .and_then(|f| f.picked.get("home").cloned())
                        .unwrap_or_default()
                } else {
                    st.picking
                        .as_ref()
                        .map(|p| p.what.clone())
                        .unwrap_or_default();
                    MOVE_HOME.with(|m| m.borrow().clone())
                };
                t.home(&home)
                    .map(|h| {
                        h.spots
                            .iter()
                            .map(|s| {
                                (
                                    s.id.clone(),
                                    s.name.clone(),
                                    Light::of(&s.light)
                                        .map(views::light_name)
                                        .unwrap_or("")
                                        .to_string(),
                                )
                            })
                            .collect::<Vec<_>>()
                    })
                    .unwrap_or_default()
                    .into_iter()
                    .chain(std::iter::once((
                        String::new(),
                        "Not in a spot".into(),
                        String::new(),
                    )))
                    .collect()
            }
            "form_plant" => std::iter::once((
                String::new(),
                "A plant that isn't in my list".to_string(),
                "A friend's plant, or one in the garden".to_string(),
            ))
            .chain(
                t.plants
                    .iter()
                    .filter(|p| p.is_growing() || p.status == status::PROPAGATING)
                    .map(|p| (p.id.clone(), p.name.clone(), views::place(&t, p, true))),
            )
            .collect(),
            _ => t
                .plants
                .iter()
                .filter(|p| p.is_growing())
                .map(|p| (p.id.clone(), p.name.clone(), views::place(&t, p, true)))
                .collect(),
        }
    };
    let title = match what {
        "form_home" | "move_home" => "Which home?",
        "form_spot" | "move_spot" => "Which spot?",
        "cutting_of" => "A cutting of which plant?",
        _ => "Which plant?",
    };
    win.set_pk_title(title.into());
    win.set_pk_hint("Search".into());
    win.set_pk_label(SharedString::new());
    win.set_pk_note(SharedString::new());
    win.set_pk_search(SharedString::new());
    win.set_pk_items(ModelRc::new(VecModel::from(pick_items(&items))));
    st.picking = Some(Picking {
        what: what.into(),
        items,
    });
    win.set_screen(18);
}

thread_local! {
    static MOVE_HOME: RefCell<String> = const { RefCell::new(String::new()) };
    static BACK_SCREEN: RefCell<i32> = const { RefCell::new(0) };
}

/// Move the plant on screen: its home, then its spot.
pub(crate) fn open_move(win: &PlantsWindow, st: &mut Ui, phone: &dyn AppPhone) {
    BACK_SCREEN.with(|b| *b.borrow_mut() = win.get_screen());
    open_pick(win, st, phone, "move_home");
}

/// Picks a soil sensor for the plant form.
pub(crate) fn open_sensors_pick(win: &PlantsWindow, st: &mut Ui, _phone: &dyn AppPhone) {
    let items: Vec<(String, String, String)> =
        std::iter::once((String::new(), "No sensor".to_string(), String::new()))
            .chain(
                plants_logic::outside::sensors(&st.t())
                    .into_iter()
                    .map(|s| (s.entity.clone(), s.name.clone(), format!("{}%", s.value))),
            )
            .collect();
    win.set_pk_title("Soil sensor".into());
    win.set_pk_hint("Search".into());
    win.set_pk_label(SharedString::new());
    win.set_pk_note(
        if items.len() == 1 {
            "Sensors come from Home Assistant through your Plenty Connect server."
        } else {
            ""
        }
        .into(),
    );
    win.set_pk_items(ModelRc::new(VecModel::from(pick_items(&items))));
    st.picking = Some(Picking {
        what: "sensor".into(),
        items,
    });
    win.set_screen(18);
}

/// The town search (away from the screen), then its results to pick from.
pub(crate) fn search_towns(win: &PlantsWindow, st: &mut Ui, phone: &dyn AppPhone, q: &str) {
    let ph = crate::Outside {
        zone: phone.zone(),
        http: phone.http(),
    };
    let q = q.to_string();
    let weak = win.as_weak();
    win.set_busy_line("Finding the town…".into());
    win.set_busy(true);
    let _ = st;
    std::thread::spawn(move || {
        let r = plants_logic::outside::search_towns(&ph, &q);
        let _ = slint::invoke_from_event_loop(move || {
            if let Some(win) = weak.upgrade() {
                win.set_busy(false);
                TOWNS.with(|t| *t.borrow_mut() = Some(r));
                win.invoke_file_in("towns".into());
            }
        });
    });
}

thread_local! {
    static TOWNS: RefCell<Option<Result<Vec<plants::weather::Place>, String>>> = const { RefCell::new(None) };
}

/// The light meter, for a spot (or none).
pub(crate) fn open_light(
    win: &PlantsWindow,
    st: &mut Ui,
    phone: &dyn AppPhone,
    target: Option<(String, String)>,
) {
    BACK_SCREEN.with(|b| *b.borrow_mut() = win.get_screen());
    st.light = Meter {
        on: true,
        readings: Vec::new(),
        target,
    };
    let has = phone.light(true).is_some();
    win.set_lm_has_sensor(has);
    win.set_lm_no_sensor("This phone has no light sensor".into());
    win.set_lm_no_sensor_line("The light meter needs the sensor most phones have by the front camera. You can still set each spot's light by hand in Homes and spots, using the guide below.".into());
    win.set_lm_how("Hold the phone where the plant's leaves are, screen facing the window, at the time of day it gets the most light.".into());
    let guide: Vec<(Row, String)> = Light::ALL
        .iter()
        .map(|l| {
            let (a, b) = l.lux();
            let (line, suits) = views::light_info(*l);
            let u = views::units(&st.t(), phone);
            line_row(
                views::light_name(*l),
                &format!("{line} {suits}"),
                Some(&format!(
                    "{}–{}",
                    plants::units::light(f64::from(a), u.metric),
                    plants::units::light(f64::from(b), u.metric)
                )),
                "",
            )
        })
        .collect();
    let mut v = View::default();
    v.section(None, guide);
    win.set_lm_guide(settings_sections(&make::page("guide", "", "", v.sections)));
    show_light(win, st, phone);
    win.set_screen(16);
}

/// Shares a home with its plants (0.20.4's): with the household (the home and each of your plants in it), to a phone
/// nearby (every plant, with the home), or as words.
fn share_home(win: &PlantsWindow, st: &mut Ui, phone: &dyn AppPhone, id: &str, how: &str) {
    let (home, plants): (Option<plants::model::Home>, Vec<plants::model::Plant>) = {
        let t = st.t();
        (
            t.home(id).cloned(),
            t.plants
                .iter()
                .filter(|p| p.home_id == id)
                .cloned()
                .collect(),
        )
    };
    let Some(home) = home else { return };
    match how {
        "nearby" => match plants_logic::data::send_once(&st.t(), &plants) {
            Ok((text, all)) => {
                crate::send_once(win, phone, "Send to a phone nearby", &text);
                if !all {
                    say(
                        win,
                        Some("Some photos were left out: only 30 MB of photos go at once.".into()),
                    );
                }
            }
            Err(e) => say(win, Some(e)),
        },
        "words" => {
            let mut text = home.name.clone();
            if !home.place.is_empty() {
                text.push_str(&format!(" ({})", home.place));
            }
            for p in &plants {
                text.push_str(&format!("\n• {}", p.name));
                if !p.scientific.is_empty() {
                    text.push_str(&format!(" ({})", p.scientific));
                }
            }
            text.push_str("\n\nFrom Plenty Plants");
            phone.share_text(&home.name, &text);
        }
        share => {
            {
                let mut k = st.t();
                let mut h = home;
                h.remote.share = share.to_string();
                let _ = act::save_home(&mut k, phone, h);
                for mut p in plants.into_iter().filter(|p| p.remote.is_mine()) {
                    p.remote.share = share.to_string();
                    let sid_end = format!(".{}", p.id);
                    k.state.own.sent.retain(|key, _| !key.ends_with(&sid_end));
                    let _ = act::save_plant(&mut k, phone, p);
                }
            }
            say(win, Some(plenty_ui::share::label(Some(share), |_| None)));
        }
    }
}

/// How long the light meter measures before it saves (0.20.4's Measure).
const MEASURE_MS: i64 = 20_000;

/// The average of the middle 60% of readings (the lowest and highest fifth left out).
fn middle_average(mut v: Vec<f32>) -> f32 {
    if v.is_empty() {
        return 0.0;
    }
    v.sort_by(f32::total_cmp);
    let cut = v.len() / 5;
    let mid = v.get(cut..v.len() - cut).unwrap_or(&v);
    mid.iter().sum::<f32>() / mid.len().max(1) as f32
}

fn show_light(win: &PlantsWindow, st: &mut Ui, phone: &dyn AppPhone) {
    let u = views::units(&st.t(), phone);
    let now = phone.now();
    st.light.readings.retain(|(at, _)| now - at < 60_000);
    let latest = st.light.readings.last().map(|r| r.1);
    match latest {
        Some(lux) => {
            let l = Light::of_lux(lux.max(0.0) as u32);
            win.set_lm_lux(plants::units::light(f64::from(lux), u.metric).into());
            win.set_lm_band(views::light_name(l).into());
            win.set_lm_band_line(views::light_info(l).0.into());
            let names: Vec<String> = st
                .t()
                .plants
                .iter()
                .filter(|p| p.is_growing() && Light::of(&p.light_need) == Some(l))
                .map(|p| p.name.clone())
                .collect();
            win.set_lm_suits(crate::strings(names));
        }
        None => {
            win.set_lm_lux("…".into());
            win.set_lm_band("Measuring".into());
            win.set_lm_band_line(SharedString::new());
        }
    }
    let max = st.light.readings.iter().map(|r| r.1).fold(1.0f32, f32::max);
    let heights: Vec<f32> = st.light.readings.iter().map(|r| r.1 / max).collect();
    win.set_lm_graph(ModelRc::new(VecModel::from(heights)));
    win.set_lm_graph_spoken(
        latest
            .map(|l| {
                format!(
                    "Light over the last minute, now {}",
                    plants::units::light(f64::from(l), u.metric)
                )
            })
            .unwrap_or_default()
            .into(),
    );
}

/// The light meter stops (leaving it, or the app).
pub(crate) fn light_off(st: &mut Ui, phone: &dyn AppPhone) {
    if st.light.on {
        st.light.on = false;
        let _ = phone.light(false);
    }
}

/// Compare: the first and latest progress photos side by side.
pub(crate) fn open_compare(win: &PlantsWindow, st: &mut Ui, phone: &dyn AppPhone) {
    let n = st.strip.len();
    if n < 2 {
        return;
    }
    st.compare = (n - 1, 0);
    show_compare(win, st, phone);
    win.set_screen(17);
}

fn strip_dates(st: &Ui) -> Vec<(String, i64)> {
    let t = st.t();
    let Some(p) = t.plant(&st.plant) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for up in p.progress.iter().rev() {
        for ph in &up.photos {
            out.push((ph.clone(), up.at));
        }
    }
    out
}

fn show_compare(win: &PlantsWindow, st: &Ui, phone: &dyn AppPhone) {
    let dated = strip_dates(st);
    let (a, b) = st.compare;
    let side = |i: usize| {
        dated
            .get(i)
            .map(|(n, at)| {
                (
                    st.picture(n).unwrap_or_default(),
                    views::day_words(*at, phone),
                )
            })
            .unwrap_or_default()
    };
    let (li, ld) = side(a);
    let (ri, rd) = side(b);
    win.set_cm_left(li);
    win.set_cm_left_date(ld.into());
    win.set_cm_right(ri);
    win.set_cm_right_date(rd.into());
}

/// The photo viewer.
pub(crate) fn open_viewer(
    win: &PlantsWindow,
    st: &mut Ui,
    _phone: &dyn AppPhone,
    photos: Vec<String>,
    at: usize,
) {
    if photos.is_empty() {
        return;
    }
    BACK_SCREEN.with(|b| *b.borrow_mut() = win.get_screen());
    st.viewer = photos;
    st.viewer_at = at.min(st.viewer.len() - 1);
    show_viewer(win, st);
    win.set_screen(10);
}

fn show_viewer(win: &PlantsWindow, st: &Ui) {
    let name = st.viewer.get(st.viewer_at).cloned().unwrap_or_default();
    let img = st.picture(&name);
    win.set_pv_has_photo(img.is_some());
    win.set_pv_photo(img.unwrap_or_default());
    win.set_pv_title(format!("{} of {}", st.viewer_at + 1, st.viewer.len()).into());
    win.set_pv_many(st.viewer.len() > 1);
}

fn back_to_before(win: &PlantsWindow) {
    let s = BACK_SCREEN.with(|b| *b.borrow());
    win.set_screen(s);
}

fn picked_in_picker(win: &PlantsWindow, st: &mut Ui, phone: &dyn AppPhone, id: &str) {
    let Some(p) = st.picking.clone() else { return };
    let name = p
        .items
        .iter()
        .find(|x| x.0 == id)
        .map(|x| x.1.clone())
        .unwrap_or_default();
    let by = st.me(phone);
    match p.what.as_str() {
        "library:add" => {
            if let Some(typed) = id.strip_prefix("typed:") {
                forms::open_new_plant(win, st, phone, typed, "", "", false, Vec::new());
            } else {
                let sci = lib().get(id).map(|e| e.sci.clone()).unwrap_or_default();
                forms::open_new_plant(win, st, phone, &name, id, &sci, false, Vec::new());
            }
        }
        "library:care" => forms::picked(win, st, "care", id, &name),
        "library:read" => {
            if !id.is_empty() {
                open(win, st, phone, &format!("entry:{id}"));
            }
        }
        "sensor" => forms::picked(win, st, "sensor", id, &name),
        "town" => forms::picked(win, st, "town", id, &name),
        "form_home" | "form_spot" | "form_plant" => forms::picked(win, st, &p.what, id, &name),
        "move_home" => {
            MOVE_HOME.with(|m| *m.borrow_mut() = id.to_string());
            let spots = st.t().home(id).is_some_and(|h| !h.spots.is_empty());
            if spots {
                open_pick(win, st, phone, "move_spot");
            } else {
                let plant = st.plant.clone();
                let _ = act::move_plant(&mut st.t(), phone, &plant, id, "", &by);
                back_to_before(win);
                crate::refresh(win, st, phone);
            }
        }
        "move_spot" => {
            let home = MOVE_HOME.with(|m| m.borrow().clone());
            let plant = st.plant.clone();
            let _ = act::move_plant(&mut st.t(), phone, &plant, &home, id, &by);
            back_to_before(win);
            crate::refresh(win, st, phone);
        }
        "cutting_of" => {
            let r = act::add_cutting(&mut st.t(), phone, lib(), id, &by);
            if let Ok(Some(c)) = r {
                win.set_screen(11);
                screens::open_plant(win, st, phone, &c);
                say(win, Some("Cutting added".into()));
            }
        }
        "sensor_plant" => {
            let entity = SENSOR.with(|s| s.borrow().clone());
            {
                let mut t = st.t();
                let olds: Vec<plants::model::Plant> = t
                    .plants
                    .iter()
                    .filter(|x| x.sensor == entity)
                    .cloned()
                    .collect();
                for mut o in olds {
                    o.sensor.clear();
                    let _ = act::save_plant(&mut t, phone, o);
                }
                if let Some(mut pl) = t.plant(id).cloned() {
                    pl.sensor = entity;
                    let _ = act::save_plant(&mut t, phone, pl);
                }
            }
            show_key(win, st, phone, "sensors");
        }
        _ => {}
    }
}

thread_local! {
    static SENSOR: RefCell<String> = const { RefCell::new(String::new()) };
}

pub(crate) fn wire(win: &PlantsWindow, st: &Rc<RefCell<Ui>>, phone: &Rc<dyn AppPhone>) {
    on!(win, st, phone, on_pg_back, || {
        let mut s = take!(st);
        go_back(&win, &mut s, phone.as_ref());
    });
    on!(win, st, phone, on_pg_tapped, |sec, r| {
        let mut s = take!(st);
        let what = s
            .page
            .as_ref()
            .and_then(|o| o.actions.get(usize::try_from(sec).unwrap_or(usize::MAX)))
            .and_then(|a| a.get(usize::try_from(r).unwrap_or(usize::MAX)))
            .cloned()
            .unwrap_or_default();
        act_on(&win, &mut s, phone.as_ref(), &what);
    });
    on!(win, st, phone, on_pg_toggled, |sec, r, on| {
        let mut s = take!(st);
        let what = s
            .page
            .as_ref()
            .and_then(|o| o.actions.get(usize::try_from(sec).unwrap_or(usize::MAX)))
            .and_then(|a| a.get(usize::try_from(r).unwrap_or(usize::MAX)))
            .cloned()
            .unwrap_or_default();
        let key = s.page.as_ref().map(|o| o.key.clone()).unwrap_or_default();
        if let Some(o) = s.page.as_mut() {
            if let Some(id) = what.strip_prefix("pick:") {
                if on {
                    o.state.picked.insert(id.into());
                } else {
                    o.state.picked.remove(id);
                }
            } else if let Some(sign) = what.strip_prefix("sign:") {
                if on {
                    o.state.signs.insert(sign.into());
                } else {
                    o.state.signs.remove(sign);
                }
            } else if let Some(i) = what
                .strip_prefix("part:")
                .and_then(|i| i.parse::<usize>().ok())
            {
                if let Some(p) = o.state.parts.get_mut(i) {
                    *p = on;
                }
            }
        }
        show_key(&win, &mut s, phone.as_ref(), &key);
    });
    on!(win, st, phone, on_pg_button, |i| {
        let mut s = take!(st);
        let what = s
            .page
            .as_ref()
            .and_then(|o| o.buttons.get(usize::try_from(i).unwrap_or(usize::MAX)))
            .cloned()
            .unwrap_or_default();
        act_on(&win, &mut s, phone.as_ref(), &what);
    });
    on!(win, st, phone, on_pg_more, || {
        let mut s = take!(st);
        let items = s.page.as_ref().map(|o| o.more.clone()).unwrap_or_default();
        menu(&win, &mut s, "page_more", items);
    });
    // Switch to
    on!(win, st, phone, on_sw_back, || {
        win.set_screen(0);
    });
    on!(win, st, phone, on_sw_searched, |q| {
        let s = take!(st);
        show_switch(&win, &s, &q);
    });
    on!(win, st, phone, on_sw_picked, |id| {
        let mut s = take!(st);
        {
            let mut t = s.t();
            t.state.home = id.to_string();
            let _ = t.save_state();
        }
        s.spot_chip = 0;
        phone.widgets_changed();
        crate::to_tabs(&win, &mut s, phone.as_ref(), win.get_tab());
    });
    on!(win, st, phone, on_sw_footer, || {
        let mut s = take!(st);
        s.places.clear();
        s.here = Place::Tabs;
        open(&win, &mut s, phone.as_ref(), "homes");
    });
    // a picker
    on!(win, st, phone, on_pk_back, || {
        let mut s = take!(st);
        let what = s
            .picking
            .as_ref()
            .map(|p| p.what.clone())
            .unwrap_or_default();
        s.picking = None;
        if s.form.is_some()
            && (what.starts_with("form_")
                || what == "library:care"
                || what == "sensor"
                || what == "town")
        {
            win.set_screen(13);
        } else if what.starts_with("move_") || what == "cutting_of" {
            back_to_before(&win);
        } else if what == "sensor_plant" {
            win.set_screen(11);
        } else {
            crate::refresh(&win, &mut s, phone.as_ref());
            let back = match s.here {
                Place::Tabs => 0,
                Place::Plant(_) => 12,
                Place::Page(_) => 11,
                Place::Settings => 1,
            };
            win.set_screen(back);
        }
    });
    on!(win, st, phone, on_pk_searched, |q| {
        let mut s = take!(st);
        if s.picking
            .as_ref()
            .is_some_and(|p| p.what.starts_with("library:"))
        {
            show_library(&win, &mut s, &q);
        } else if let Some(p) = &s.picking {
            let ql = q.to_lowercase();
            let items: Vec<(String, String, String)> = p
                .items
                .iter()
                .filter(|x| x.1.to_lowercase().contains(&ql))
                .cloned()
                .collect();
            win.set_pk_items(ModelRc::new(VecModel::from(pick_items(&items))));
        }
    });
    on!(win, st, phone, on_pk_picked, |id| {
        let mut s = take!(st);
        picked_in_picker(&win, &mut s, phone.as_ref(), &id);
    });
    // the light meter
    on!(win, st, phone, on_lm_back, || {
        let mut s = take!(st);
        light_off(&mut s, phone.as_ref());
        back_to_before(&win);
        crate::refresh(&win, &mut s, phone.as_ref());
    });
    on!(win, st, phone, on_lm_tick, || {
        let mut s = take!(st);
        if !s.light.on {
            return;
        }
        if let Some(Some(lux)) = phone.light(true) {
            let now = phone.now();
            s.light.readings.push((now, lux));
        }
        show_light(&win, &mut s, phone.as_ref());
    });
    on!(win, st, phone, on_lm_save_tapped, || {
        let mut s = take!(st);
        // 0.20.4's measure: 20 seconds held still, the middle 60% of the readings averaged (a hand or a shadow
        // passing doesn't count)
        let now = phone.now();
        let first = s.light.readings.first().map(|r| r.0);
        let held = first.map_or(0, |f| now - f);
        if s.light.readings.is_empty() || held < MEASURE_MS {
            let left = (MEASURE_MS - held).max(0) / 1000 + 1;
            say(
                &win,
                Some(format!("Measuring: hold it there for {left} more seconds")),
            );
            return;
        }
        let avg = middle_average(
            s.light
                .readings
                .iter()
                .filter(|r| now - r.0 <= MEASURE_MS)
                .map(|r| r.1)
                .collect(),
        );
        match s.light.target.clone() {
            Some((h, sp)) if !sp.is_empty() => {
                let _ = act::save_light(&mut s.t(), phone.as_ref(), &h, &sp, avg.round() as i32);
                // the plants in that spot whose light doesn't suit it (0.20.4 warned)
                let here = Light::of_lux(avg.max(0.0) as u32);
                let unhappy: Vec<String> = s
                    .t()
                    .plants
                    .iter()
                    .filter(|p| p.is_growing() && p.home_id == h && p.spot_id == sp)
                    .filter(|p| Light::of(&p.light_need).is_some_and(|need| need != here))
                    .map(|p| p.name.clone())
                    .collect();
                say(
                    &win,
                    Some(if unhappy.is_empty() {
                        "Saved to the spot".into()
                    } else {
                        format!(
                            "Saved to the spot. The light here doesn't suit {}",
                            unhappy.join(", ")
                        )
                    }),
                );
            }
            _ => {
                LUX.with(|l| *l.borrow_mut() = avg.round() as i32);
                let items: Vec<(String, String, String)> = {
                    let t = s.t();
                    t.homes
                        .iter()
                        .flat_map(|h| {
                            h.spots.iter().map(move |sp| {
                                (
                                    format!("{}|{}", h.id, sp.id),
                                    sp.name.clone(),
                                    h.name.clone(),
                                )
                            })
                        })
                        .collect()
                };
                if items.is_empty() {
                    say(
                        &win,
                        Some("Add a spot to a home first (Tools › Homes and spots).".into()),
                    );
                    return;
                }
                let options: Vec<(String, String)> = items
                    .iter()
                    .map(|(id, n, h)| (id.clone(), format!("{n} · {h}")))
                    .collect();
                choose(
                    &win,
                    &mut s,
                    "light_spot",
                    "Save to which spot?",
                    options,
                    "",
                );
            }
        }
    });
    // Compare and the viewer
    on!(win, st, phone, on_cm_back, || {
        win.set_screen(12);
    });
    on!(win, st, phone, on_cm_tapped, |side| {
        let mut s = take!(st);
        let dated = strip_dates(&s);
        let options: Vec<(String, String)> = dated
            .iter()
            .enumerate()
            .map(|(i, (_, at))| (i.to_string(), views::day_words(*at, phone.as_ref())))
            .collect();
        choose(
            &win,
            &mut s,
            &format!("compare:{side}"),
            "Pick a date",
            options,
            "",
        );
    });
    on!(win, st, phone, on_pv_back, || {
        back_to_before(&win);
    });
    on!(win, st, phone, on_pv_step, |by| {
        let mut s = take!(st);
        let n = s.viewer.len();
        if n == 0 {
            return;
        }
        s.viewer_at = (s.viewer_at as i64 + i64::from(by)).rem_euclid(n as i64) as usize;
        show_viewer(&win, &s);
    });
}

thread_local! {
    static LUX: RefCell<i32> = const { RefCell::new(0) };
}

/// A menu choice that's a page's. Whether it was.
pub(crate) fn menu_picked(
    win: &PlantsWindow,
    st: &mut Ui,
    phone: &dyn AppPhone,
    what: &str,
    v: &str,
) -> bool {
    if order_moved(win, st, phone, what, v) {
        return true;
    }
    if let Some(id) = what.strip_prefix("home_share:") {
        share_home(win, st, phone, id, v);
        return true;
    }
    if let Some(i) = what.strip_prefix("candidate:") {
        let i: usize = i.parse().unwrap_or(0);
        let Some(c) = st.found.as_ref().and_then(|f| f.candidates.get(i)).cloned() else {
            return true;
        };
        if let Some(id) = v.strip_prefix("link:") {
            if let Some(src) = plants_logic::sources::get(phone, id) {
                let url = src
                    .url
                    .replace("{name}", &plants::labels::uri_encode(&c.common))
                    .replace("{scientific}", &plants::labels::uri_encode(&c.scientific));
                phone.open_link(&url);
            }
            return true;
        }
        match v {
            "inat" => phone.open_link(&plants_logic::identify::inaturalist(&c.scientific)),
            _ => {
                let entry = lib().find(&c.scientific, &c.common);
                let name = if !c.common.is_empty() {
                    c.common.clone()
                } else {
                    entry
                        .map(|e| e.name.clone())
                        .unwrap_or_else(|| c.scientific.clone())
                };
                let photos = st.found_photos.clone();
                forms::open_new_plant(
                    win,
                    st,
                    phone,
                    &name,
                    entry.map(|e| e.key.as_str()).unwrap_or(""),
                    &c.scientific,
                    v == "wish",
                    photos,
                );
            }
        }
        return true;
    }
    if let Some(e) = what.strip_prefix("sensor:") {
        SENSOR.with(|s| *s.borrow_mut() = e.to_string());
        if v == "plant" {
            open_pick(win, st, phone, "sensor_plant");
        } else {
            let now = st
                .t()
                .plants
                .iter()
                .find(|p| p.sensor == e)
                .map(|p| p.dry_below)
                .unwrap_or(plants::model::DRY_BELOW);
            ask_text(
                win,
                st,
                "dry_below",
                "Dry below",
                "Water when the soil is drier than this (%).",
                "Percent",
                &now.to_string(),
                "Use",
                true,
            );
        }
        return true;
    }
    false
}

/// A choice that's a page's.
pub(crate) fn chose(win: &PlantsWindow, st: &mut Ui, phone: &dyn AppPhone, what: &str, v: &str) {
    if let Some(field) = what
        .strip_prefix("water_")
        .filter(|f| matches!(*f, "pot" | "thirst" | "light"))
    {
        if let Some(o) = st.page.as_mut() {
            match field {
                "pot" => o.state.pot = v.parse().unwrap_or(18),
                "thirst" => o.state.thirst = v.into(),
                _ => o.state.light = v.into(),
            }
        }
        show_key(win, st, phone, "water");
    } else if what == "water_use" {
        let (pot, thirst, light) = st
            .page
            .as_ref()
            .map(|o| (o.state.pot, o.state.thirst.clone(), o.state.light.clone()))
            .unwrap_or((18, "average".into(), "medium".into()));
        let warm = water_warm(&st.t(), phone);
        let (_, every) = tools::water(pot, &thirst, Light::of(&light), warm);
        let base = tools::water_base(every, &thirst, warm);
        let done = act::water_from_calculator(&mut st.t(), phone, v, base, pot);
        let name = st.t().plant(v).map(|p| p.name.clone()).unwrap_or_default();
        match done {
            Ok(true) => say(win, Some(format!("Set for {name}"))),
            Ok(false) => {}
            Err(e) => say(win, Some(e.0)),
        }
    } else if what == "repot_plant" {
        if let Some(o) = st.page.as_mut() {
            o.state.plant = v.into();
        }
        show_key(win, st, phone, "repot");
    } else if what == "repotted" {
        let plant = st
            .page
            .as_ref()
            .map(|o| o.state.plant.clone())
            .unwrap_or_default();
        let by = st.me(phone);
        let done = act::repotted(&mut st.t(), phone, &plant, &by, v.parse().unwrap_or(0));
        if let Some(o) = st.page.as_mut() {
            o.state.signs.clear();
        }
        match done {
            Ok(_) => say(win, Some("Logged".into())),
            Err(e) => say(win, Some(e.0)),
        }
        show_key(win, st, phone, "repot");
    } else if what == "veg_month" {
        if let Some(o) = st.page.as_mut() {
            o.state.month = v.parse().unwrap_or(0);
        }
        show_key(win, st, phone, "veggies");
    } else if what == "light_spot" {
        if let Some((h, sp)) = v.split_once('|') {
            let lux = LUX.with(|l| *l.borrow());
            let _ = act::save_light(&mut st.t(), phone, h, sp, lux);
            say(win, Some("Saved to the spot".into()));
        }
    } else if let Some(side) = what.strip_prefix("compare:") {
        let i: usize = v.parse().unwrap_or(0);
        if side == "0" {
            st.compare.0 = i;
        } else {
            st.compare.1 = i;
        }
        show_compare(win, st, phone);
    } else if what == "ai_kind" {
        let mut a = sources::ai(&st.t(), phone);
        a.kind = if v == "local" {
            "openai".into()
        } else {
            v.into()
        };
        if v == "local" && a.url.is_empty() {
            a.url = "http://192.168.1.10:11434/v1".into();
        }
        let _ = sources::set_ai(&mut st.t(), phone, &a);
        show_settings(win, st, phone);
    } else if let Some(rest) = what.strip_prefix("order:") {
        // order:<area> then the source picked: what to do with it
        let area = rest.to_string();
        let key = format!("order_move:{area}:{v}");
        menu(
            win,
            st,
            &key,
            vec![
                ("Move up".into(), "up".into(), false),
                ("Move down".into(), "down".into(), false),
                ("Move to the top".into(), "top".into(), false),
                ("Move to the bottom".into(), "bottom".into(), false),
            ],
        );
    }
}

/// A confirm that's a page's. Whether it was.
pub(crate) fn confirmed(win: &PlantsWindow, st: &mut Ui, phone: &dyn AppPhone, what: &str) -> bool {
    match what {
        "ai_forget" => {
            let _ = sources::forget_ai(&mut st.t(), phone);
            show_settings(win, st, phone);
            true
        }
        _ => false,
    }
}

/// Words given for a page or Plants' own settings.
pub(crate) fn text_done(
    win: &PlantsWindow,
    st: &mut Ui,
    phone: &dyn AppPhone,
    what: &str,
    text: &str,
) {
    match what {
        "dry_below" => {
            let e = SENSOR.with(|s| s.borrow().clone());
            if let Ok(n) = text.trim().parse::<i32>() {
                let mut t = st.t();
                if let Some(mut p) = t.plants.iter().find(|p| p.sensor == e).cloned() {
                    p.dry_below = n.clamp(1, 99);
                    let _ = act::save_plant(&mut t, phone, p);
                }
            }
            show_key(win, st, phone, "sensors");
        }
        "plantnet_key" => {
            let _ = sources::set_plantnet_key(&mut st.t(), phone, text);
            show_settings(win, st, phone);
        }
        "ai_url" | "ai_key" | "ai_model" => {
            let mut a = sources::ai(&st.t(), phone);
            match what {
                "ai_url" => a.url = text.trim().into(),
                "ai_key" => a.key = text.trim().into(),
                _ => a.model = text.trim().into(),
            }
            if what == "ai_url" && !a.url.is_empty() && !plenty_sync::net::safe_to_use(&a.url) {
                say(
                    win,
                    Some("Use a secure (https) address, or one on your own network".into()),
                );
                return;
            }
            let _ = sources::set_ai(&mut st.t(), phone, &a);
            show_settings(win, st, phone);
        }
        _ => {}
    }
}

/// A date picked for a page.
pub(crate) fn date_picked(
    win: &PlantsWindow,
    st: &mut Ui,
    phone: &dyn AppPhone,
    what: &str,
    ms: i64,
) {
    match what {
        "away" => {
            let end = plants::dates::end_of_day(ms, &plants_logic::phone::tz(phone));
            let _ = act::set_away(&mut st.t(), phone, end);
            plants_logic::remind::plan(&st.t(), phone, lib());
            show_key(win, st, phone, "away");
            say(
                win,
                Some(format!("Away until {}", views::day_words(end, phone))),
            );
        }
        "report_from" => {
            if let Some(o) = st.page.as_mut() {
                o.state.from = ms;
                o.state.over = -1;
            }
            let to = st
                .page
                .as_ref()
                .map(|o| o.state.to)
                .filter(|t| *t > 0)
                .unwrap_or_else(|| phone.now());
            ask_date(win, st, phone, "report_to", to, "To");
        }
        "report_to" => {
            if let Some(o) = st.page.as_mut() {
                o.state.to = plants::dates::end_of_day(ms, &plants_logic::phone::tz(phone));
            }
            let key = st.page.as_ref().map(|o| o.key.clone()).unwrap_or_default();
            show_key(win, st, phone, &key);
        }
        _ => {}
    }
}

/// Files handed back for a page (the town search's answers). Whether they were.
pub(crate) fn file_in(win: &PlantsWindow, st: &mut Ui, phone: &dyn AppPhone, tag: &str) -> bool {
    match tag {
        "import_zip" => {
            imported(win, st, phone);
            true
        }
        "towns" => {
            let Some(r) = TOWNS.with(|t| t.borrow_mut().take()) else {
                return true;
            };
            match r {
                Ok(list) if !list.is_empty() => {
                    let items: Vec<(String, String, String)> = list
                        .iter()
                        .map(|p| (format!("{}|{}", p.lat, p.lon), p.label(), p.country.clone()))
                        .collect();
                    win.set_pk_title("Which town?".into());
                    win.set_pk_hint("Search".into());
                    win.set_pk_label(SharedString::new());
                    win.set_pk_note("From Open-Meteo's town search.".into());
                    win.set_pk_items(ModelRc::new(VecModel::from(pick_items(&items))));
                    st.picking = Some(Picking {
                        what: "town".into(),
                        items,
                    });
                    win.set_screen(18);
                }
                Ok(_) => say(
                    win,
                    Some("No town by that name. Try another spelling.".into()),
                ),
                Err(e) => say(win, Some(e)),
            }
            let _ = phone;
            true
        }
        _ => false,
    }
}

/// Plants' own Settings actions. Whether it was one.
pub(crate) fn settings_action(
    win: &PlantsWindow,
    st: &mut Ui,
    phone: &dyn AppPhone,
    id: &str,
) -> bool {
    let area = st
        .nav
        .stack
        .last()
        .and_then(|p| p.strip_prefix(plants_logic::pages::AREA))
        .unwrap_or("")
        .to_string();
    if let Some(i) = id
        .strip_prefix("src_mine_")
        .and_then(|i| i.parse::<usize>().ok())
    {
        let mine: Vec<sources::Source> = sources::in_area(&st.t(), phone, &area)
            .into_iter()
            .filter(|s| !s.built_in)
            .collect();
        if let Some(s) = mine.get(i) {
            push(st, Place::Settings);
            forms::open_source(win, st, phone, &area, Some(&s.id));
            st.places.pop();
        }
        return true;
    }
    match id {
        "my_name" => {
            let now = st.t().words("my_name");
            ask_text(
                win,
                st,
                "my_name",
                "Your name in the journal",
                "",
                "Name",
                &now,
                "Use",
                false,
            );
        }
        "src_add" => forms::open_source(win, st, phone, &area, None),
        "src_order" => {
            let options: Vec<(String, String)> = sources::in_area(&st.t(), phone, &area)
                .iter()
                .map(|s| (s.id.clone(), s.name.clone()))
                .collect();
            choose(
                win,
                st,
                &format!("order:{area}"),
                "Which source?",
                options,
                "",
            );
        }
        "plantnet_key" => ask_text(
            win,
            st,
            "plantnet_key",
            "Pl@ntNet key",
            "Free for up to 500 identifications a day. The key stays on this phone.",
            "Key",
            &sources::plantnet_key(phone),
            "Use",
            false,
        ),
        "plantnet_get" => phone.open_link("https://my.plantnet.org/"),
        "ai_kind" => {
            let now = sources::ai(&st.t(), phone).kind;
            choose(
                win,
                st,
                "ai_kind",
                "Which AI",
                vec![
                    ("openai".into(), "OpenAI-style API".into()),
                    ("anthropic".into(), "Anthropic (Claude)".into()),
                    ("local".into(), "A model on your computer or server".into()),
                    ("server".into(), "My Plenty Connect server".into()),
                ],
                &now,
            );
        }
        "ai_url" => {
            let now = sources::ai(&st.t(), phone).url;
            ask_text(
                win,
                st,
                "ai_url",
                "Address",
                "Leave it blank for the service's usual one.",
                "Address",
                &now,
                "Use",
                false,
            );
        }
        "ai_key" => ask_text(
            win,
            st,
            "ai_key",
            "API key",
            "Kept on this phone only.",
            "Key",
            "",
            "Use",
            false,
        ),
        "ai_model" => {
            let now = sources::ai(&st.t(), phone).model;
            ask_text(
                win, st, "ai_model", "Model", "", "Model", &now, "Use", false,
            );
        }
        "ai_test" => {
            let a = sources::ai(&st.t(), phone);
            let client = phone.client().filter(|c| c.is_joined());
            let server = client.as_ref().map(|c| crate::kept::ClientServer(c));
            let mut on = a.clone();
            on.on = true;
            let r = plants_logic::identify::ask_ai(
                phone,
                server
                    .as_ref()
                    .map(|s| s as &dyn plants_logic::connect::Server),
                &on,
                "Reply with the single word: ready",
                None,
            );
            say(
                win,
                Some(match r {
                    Ok(_) => "It works".into(),
                    Err(e) => e,
                }),
            );
        }
        "ai_forget" => confirm(
            win,
            st,
            "ai_forget",
            "Forget this set-up?",
            "Its address, key and model are forgotten, and AI write-ups go off.",
            "Forget",
            "Cancel",
            true,
        ),
        "away" => {
            st.nav.back();
            open(win, st, phone, "away");
        }
        "remind_now" => {
            let said = plants_logic::remind::show_now(&st.t(), phone, lib());
            say(win, Some(said));
        }
        "export_zip" => {
            let r = plants_logic::data::export_zip(&mut st.t(), phone);
            match r {
                Ok((name, bytes)) => {
                    crate::save_then_say(win, phone, &name, "application/zip", bytes, "Saved")
                }
                Err(e) => say(win, Some(e)),
            }
        }
        "import_zip" => {
            let w3 = win.as_weak();
            phone.pick_file(
                "*/*",
                Box::new(move |got| {
                    if let Some(got) = got {
                        crate::hand_in(&w3, "import_zip", vec![got]);
                    }
                }),
            );
        }
        "export_plants_csv" => {
            let (name, bytes) = plants_logic::data::plants_csv(&st.t(), phone);
            crate::save_then_say(win, phone, &name, "text/csv", bytes, "Saved");
        }
        "export_journal_csv" => {
            let me = st.me(phone);
            let (name, bytes) = plants_logic::data::journal_csv(&st.t(), phone, &me);
            crate::save_then_say(win, phone, &name, "text/csv", bytes, "Saved");
        }
        _ => return false,
    }
    true
}

/// The order menu's choice: a source moved.
pub(crate) fn order_moved(
    win: &PlantsWindow,
    st: &mut Ui,
    phone: &dyn AppPhone,
    what: &str,
    v: &str,
) -> bool {
    let Some(rest) = what.strip_prefix("order_move:") else {
        return false;
    };
    let Some((area, id)) = rest.split_once(':') else {
        return true;
    };
    let how = match v {
        "up" => sources::Move::Up,
        "down" => sources::Move::Down,
        "top" => sources::Move::Top,
        _ => sources::Move::Bottom,
    };
    let _ = sources::move_source(&mut st.t(), phone, area, id, how);
    show_settings(win, st, phone);
    true
}

/// Imports handed back from Your data.
pub(crate) fn imported(win: &PlantsWindow, st: &mut Ui, phone: &dyn AppPhone) {
    let got = crate::taken_in();
    let Some(p) = got.into_iter().next() else {
        return;
    };
    let r = plants_logic::data::bring_in(&mut st.t(), phone, &p.bytes);
    say(win, Some(r.unwrap_or_else(|e| e)));
}

#[allow(dead_code)]
fn unused(_: Task) {}
