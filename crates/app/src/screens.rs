//! Today, Plants, Scan and Tools under the bottom bar (handover §5.1–5.4), Switch to (§5.6), and a plant's screen
//! with its Progress section (§5.5, §6.5).

use std::cell::RefCell;
use std::rc::Rc;

use plants::model::{status, Task};
use plants::progress::{self, Measure};
use plants_logic::{act, views};
use slint::{ComponentHandle, ModelRc, SharedString, VecModel};

use crate::{
    ask_text, confirm, forms, go_back, icon, lib, menu, on, pages, push, say, say_undo, strings,
    take, to_tabs, with_camera, AppPhone, Place, PlantsWindow, Ui,
};

/// The tools, in their groups (handover §5.4): (label, [(key, name, icon)]).
/// A tool: its key, its name and its icon.
type Tool = (&'static str, &'static str, &'static str);

pub(crate) const TOOLS: [(&str, &[Tool]); 4] = [
    (
        "Measure",
        &[
            ("light", "Light meter", "pl-sun"),
            ("water", "Water calculator", "pl-water"),
            ("repot", "Repot checker", "pl-pot"),
        ],
    ),
    (
        "Safety",
        &[
            ("safety", "Pet and kid safety", "pl-shield"),
            ("weeds", "Queensland weeds", "pl-weed"),
            ("pests", "Pest guide", "pl-bug"),
        ],
    ),
    (
        "Around the home",
        &[
            ("sensors", "Soil sensors", "pl-sensor"),
            ("away", "Away mode", "pl-away"),
            ("labels", "Pot labels", "pl-qr"),
            ("propagation", "Propagation", "pl-cutting"),
            ("veggies", "Veggie calendar", "pl-calendar"),
            ("supplies", "Supplies", "pl-box"),
        ],
    ),
    (
        "Learn and plan",
        &[
            ("guides", "Care guides", "pl-note"),
            ("homes", "Homes and spots", "pl-home"),
            ("wishlist", "Wishlist", "pl-wishlist"),
        ],
    ),
];

fn task_icon(t: Task) -> &'static str {
    match t {
        Task::Water => "pl-water",
        Task::Fertilise => "pl-feed",
        Task::Mist => "pl-mist",
        Task::Rotate => "pl-rotate",
        Task::Repot => "pl-pot",
        Task::Check => "pl-diagnose",
        Task::Progress => "pl-ruler",
    }
}

pub(crate) fn words(win: &PlantsWindow) {
    win.set_w_snooze("Snooze".into());
    win.set_w_done("Done".into());
    win.set_w_edit("Edit".into());
    win.set_w_share("Share with someone".into());
    win.set_w_sort("Sort plants".into());
    win.set_w_add_plant("Add a plant".into());
    win.set_t_first_title("Add your home".into());
    win.set_t_first_line(
        "Plants keeps each home's plants, spots and weather apart. Start with the one you're in."
            .into(),
    );
    win.set_t_first_button("Add a home".into());
    win.set_t_empty_title("No plants yet".into());
    win.set_t_empty_line(
        "Add your first plant: take a photo to find out what it is, or type its name.".into(),
    );
    win.set_t_identify("Identify a plant".into());
    win.set_t_by_name("Add by name".into());
    win.set_t_care_label("Today's care".into());
    win.set_t_skipped_label("Skipped for rain".into());
    win.set_t_done_label("Done today".into());
    win.set_s_identify("Identify a plant".into());
    win.set_s_identify_line("Take a photo and find out what it is".into());
    win.set_s_diagnose("Diagnose a plant".into());
    win.set_s_diagnose_line("Work out what's wrong and how to fix it".into());
    win.set_s_photo("Use a photo".into());
    win.set_s_label("Scan a pot label".into());
    win.set_s_recent_label("Recent scans".into());
    win.set_s_none("Your identifications and diagnoses show up here.".into());
    let groups: Vec<PToolGroup> = TOOLS
        .iter()
        .map(|(label, tools)| PToolGroup {
            label: (*label).into(),
            rows: ModelRc::new(VecModel::from(
                tools
                    .chunks(3)
                    .map(|c| PToolRow {
                        tools: ModelRc::new(VecModel::from(
                            c.iter()
                                .map(|(_, n, i)| PTool {
                                    name: (*n).into(),
                                    icon: icon(i),
                                })
                                .collect::<Vec<_>>(),
                        )),
                    })
                    .collect::<Vec<_>>(),
            )),
        })
        .collect();
    win.set_tool_groups(ModelRc::new(VecModel::from(groups)));
}

use crate::{
    PCard, PCare, PEntry, PMeasure, PScan, PTask, PTile, PTileRow, PTool, PToolGroup, PToolRow,
};

/// Fills the tab on show.
pub(crate) fn show_main(win: &PlantsWindow, st: &mut Ui, phone: &dyn AppPhone) {
    let tab = win.get_tab();
    let tab_name = ["Today", "Plants", "Scan", "Tools"]
        .get(usize::try_from(tab).unwrap_or(0))
        .copied()
        .unwrap_or("Today");
    let (title, switcher) = if tab <= 1 {
        views::title(&st.t(), tab_name)
    } else {
        (tab_name.to_string(), false)
    };
    win.set_main_title(title.into());
    win.set_switcher(switcher);
    win.set_searchable(tab <= 1 && !st.t().homes.is_empty());
    win.set_search_hint("Search your plants".into());
    win.set_has_sort(tab == 1);
    win.set_has_add(tab == 1);
    match tab {
        0 => show_today(win, st, phone),
        1 => show_plants(win, st, phone),
        2 => show_scan(win, st, phone),
        _ => {
            win.set_chips(strings(Vec::new()));
        }
    }
}

fn show_today(win: &PlantsWindow, st: &mut Ui, phone: &dyn AppPhone) {
    // the spot chips: only when one home is shown
    let (chips, spot_ids) = {
        let t = st.t();
        match views::shown_home(&t) {
            Some(h) if !h.spots.is_empty() => {
                let mut c = vec!["All spots".to_string()];
                c.extend(h.spots.iter().map(|s| s.name.clone()));
                (c, h.spots.iter().map(|s| s.id.clone()).collect::<Vec<_>>())
            }
            _ => (Vec::new(), Vec::new()),
        }
    };
    if st.spot_chip > spot_ids.len() {
        st.spot_chip = 0;
    }
    win.set_chips(strings(chips));
    win.set_chip(i32::try_from(st.spot_chip).unwrap_or(0));
    let spot = if st.spot_chip == 0 {
        String::new()
    } else {
        spot_ids.get(st.spot_chip - 1).cloned().unwrap_or_default()
    };
    st.spot_ids = spot_ids;
    let v = {
        let t = st.t();
        views::today_view(&t, phone, lib(), &spot)
    };
    win.set_t_first(v.no_home);
    win.set_t_empty(v.no_plants && !v.no_home);
    let q = st.query.trim().to_lowercase();
    let mut cards = Vec::new();
    let mut card_ids = Vec::new();
    if let Some(a) = &v.away {
        cards.push(PCard {
            title: a.clone().into(),
            line: "Reminders are paused. Tap to change or share a note for your plant sitter"
                .into(),
            icon: icon("pl-away"),
            tap: "away".into(),
        });
        card_ids.push("away".to_string());
    }
    if let Some((title, line, rain)) = &v.weather {
        cards.push(PCard {
            title: title.clone().into(),
            line: line.clone().into(),
            icon: icon(if *rain { "pl-rain" } else { "pl-weather" }),
            tap: String::new().into(),
        });
        card_ids.push("weather".to_string());
    } else if v.weather_off {
        cards.push(PCard {
            title: "Weather is off".into(),
            line: "Turn it on for rain skips, hot days and Diagnose. Tap to see what it sends."
                .into(),
            icon: icon("pl-weather"),
            tap: "weather_off".into(),
        });
        card_ids.push("weather_off".to_string());
    } else if v.no_place {
        cards.push(PCard {
            title: "No town set: no weather".into(),
            line: "Set where this home is to get its weather, rain skips and hot-day watering."
                .into(),
            icon: icon("pl-weather"),
            tap: "place".into(),
        });
        card_ids.push("place".to_string());
    }
    for f in &v.follow_ups {
        cards.push(PCard {
            title: f.title.clone().into(),
            line: f.line.clone().into(),
            icon: icon("pl-diagnose"),
            tap: String::new().into(),
        });
        card_ids.push(format!("follow:{}", f.plant));
    }
    win.set_t_cards(ModelRc::new(VecModel::from(cards)));
    st.shown_cards = card_ids;
    let mut tasks = Vec::new();
    let mut ids = Vec::new();
    for c in v
        .cards
        .iter()
        .filter(|c| q.is_empty() || c.title.to_lowercase().contains(&q))
    {
        let thumb = st.thumb(&c.photo);
        tasks.push(PTask {
            title: c.title.clone().into(),
            line: c.line.clone().into(),
            late: c.late,
            has_thumb: thumb.is_some(),
            thumb: thumb.unwrap_or_default(),
            spoken: format!("{}, {}", c.title, c.line).into(),
        });
        ids.push((c.plant.clone(), c.task));
    }
    win.set_t_tasks(ModelRc::new(VecModel::from(tasks)));
    st.shown_tasks = ids;
    win.set_t_counts(v.counts.clone().into());
    let skipped: Vec<PCard> = v
        .skipped
        .iter()
        .map(|c| PCard {
            title: c.title.clone().into(),
            line: c.line.clone().into(),
            icon: icon("pl-rain"),
            tap: SharedString::new(),
        })
        .collect();
    win.set_t_skipped(ModelRc::new(VecModel::from(skipped)));
    let done: Vec<PCard> = v
        .done
        .iter()
        .map(|(_, line)| {
            // the plant's name is the title; the line is what was done and by whom
            let parts: Vec<&str> = line.split(" · ").collect();
            let rest: Vec<&str> = parts
                .iter()
                .enumerate()
                .filter(|(i, _)| *i != 1)
                .map(|(_, x)| *x)
                .collect();
            (parts.get(1).copied().unwrap_or(""), rest.join(" · "))
        })
        .map(|(title, line)| PCard {
            title: title.into(),
            line: line.into(),
            icon: icon("check"),
            tap: SharedString::new(),
        })
        .collect();
    st.shown_done = v.done.iter().map(|(p, _)| p.clone()).collect();
    win.set_t_done(ModelRc::new(VecModel::from(done)));
    let next = if v.cards.is_empty() && !v.no_plants {
        if v.next.is_empty() {
            "All done for today".to_string()
        } else {
            format!("All done for today. {}", v.next)
        }
    } else {
        String::new()
    };
    win.set_t_next(next.into());
}

fn show_plants(win: &PlantsWindow, st: &mut Ui, phone: &dyn AppPhone) {
    let chips = views::chip_words(&st.t());
    win.set_chips(strings(chips));
    win.set_chip(i32::try_from(st.plant_chip).unwrap_or(0));
    let (tiles, empty) = {
        let t = st.t();
        views::tiles(&t, phone, lib(), st.plant_chip, &st.query)
    };
    let mut shown = Vec::new();
    let mut pt = Vec::new();
    for t in &tiles {
        let thumb = st.thumb(&t.photo);
        pt.push(PTile {
            name: t.name.clone().into(),
            spot: t.spot.clone().into(),
            line: t.line.clone().into(),
            needs: t.needs,
            toxic: t.toxic,
            has_thumb: thumb.is_some(),
            thumb: thumb.unwrap_or_default(),
        });
        shown.push(t.id.clone());
    }
    let rows: Vec<PTileRow> = pt
        .chunks(2)
        .map(|c| PTileRow {
            left: c.first().cloned().unwrap_or_default(),
            right: c.get(1).cloned().unwrap_or_default(),
            two: c.len() == 2,
        })
        .collect();
    win.set_g_rows(ModelRc::new(VecModel::from(rows)));
    win.set_g_empty(if st.t().plants.is_empty() {
        "No plants yet. Tap Add a plant.".into()
    } else {
        empty.into()
    });
    st.shown_tiles = shown;
}

fn show_scan(win: &PlantsWindow, st: &mut Ui, phone: &dyn AppPhone) {
    win.set_chips(strings(Vec::new()));
    let rows = views::recent_scans(&st.t(), phone);
    let list: Vec<PScan> = rows
        .iter()
        .map(|(_, kind, title, line)| PScan {
            title: title.clone().into(),
            line: line.clone().into(),
            icon: icon(if kind == "diagnose" {
                "pl-diagnose"
            } else {
                "pl-identify"
            }),
            thumb: slint::Image::default(),
            has_thumb: false,
        })
        .collect();
    st.shown_scans = rows.into_iter().map(|r| r.0).collect();
    win.set_s_recent(ModelRc::new(VecModel::from(list)));
}

/// Opens a plant's screen from where we are.
pub(crate) fn open_plant(win: &PlantsWindow, st: &mut Ui, phone: &dyn AppPhone, id: &str) {
    push(st, Place::Plant(id.to_string()));
    open_plant_here(win, st, phone, id);
}

/// Shows a plant's screen (the place is already set).
pub(crate) fn open_plant_here(win: &PlantsWindow, st: &mut Ui, phone: &dyn AppPhone, id: &str) {
    if st.plant != id {
        st.chart = 0;
        win.set_p_photo(0);
    }
    st.plant = id.to_string();
    show_plant(win, st, phone);
    win.set_screen(12);
}

thread_local! {
    /// Wikipedia's summaries by scientific name, this open of the app (None: asked, or nothing there).
    static WIKI: RefCell<std::collections::HashMap<String, Option<String>>> = RefCell::new(std::collections::HashMap::new());
}

/// Wikipedia's summary for a plant (at most 700 letters, as 0.20.4 showed), or None; the first time it's asked for
/// it's fetched away from the screen, and the page is drawn again when it comes.
fn wiki_summary(
    win: &PlantsWindow,
    phone: &dyn AppPhone,
    on: bool,
    scientific: &str,
) -> Option<String> {
    let name = scientific.trim().to_string();
    if !on || name.is_empty() {
        return None;
    }
    if let Some(got) = WIKI.with(|w| w.borrow().get(&name).cloned()) {
        return got;
    }
    WIKI.with(|w| w.borrow_mut().insert(name.clone(), None));
    let ph = crate::Outside {
        zone: phone.zone(),
        http: phone.http(),
    };
    let weak = win.as_weak();
    std::thread::spawn(move || {
        let got = plants_logic::outside::wikipedia(&ph, &name).map(|(text, _)| {
            if text.chars().count() > 700 {
                let mut t: String = text.chars().take(700).collect();
                t.push('…');
                t
            } else {
                text
            }
        });
        if got.is_some() {
            let _ = slint::invoke_from_event_loop(move || {
                WIKI.with(|w| w.borrow_mut().insert(name, got));
                if let Some(win) = weak.upgrade() {
                    win.invoke_tick();
                }
            });
        }
    });
    None
}

thread_local! {
    /// The plants GBIF was asked about, this open of the app (once each).
    static GBIF_ASKED: RefCell<std::collections::HashSet<String>> = RefCell::new(std::collections::HashSet::new());
}

/// Asks GBIF for a plant's family away from the screen, and keeps it on the plant when it comes (0.20.4's).
fn gbif_family(phone: &dyn AppPhone, id: &str, scientific: &str) {
    if !GBIF_ASKED.with(|g| g.borrow_mut().insert(id.to_string())) {
        return;
    }
    let ph = crate::Outside {
        zone: phone.zone(),
        http: phone.http(),
    };
    let (id, name) = (id.to_string(), scientific.trim().to_string());
    std::thread::spawn(move || {
        let Some((family, _)) = plants_logic::outside::gbif(&ph, &name) else {
            return;
        };
        if family.is_empty() {
            return;
        }
        let _ = slint::invoke_from_event_loop(move || {
            crate::with_app(move |win, st, phone| {
                let plant = st.t().plant(&id).cloned();
                if let Some(mut p) = plant.filter(|p| p.family.trim().is_empty()) {
                    p.family = family;
                    let saved = {
                        let mut t = st.t();
                        plants_logic::act::save_plant(&mut t, phone, p)
                    };
                    if saved.is_ok() {
                        win.invoke_tick();
                    }
                }
            });
        });
    });
}

/// Fills a plant's screen.
pub(crate) fn show_plant(win: &PlantsWindow, st: &mut Ui, phone: &dyn AppPhone) {
    let Some(p) = st.t().plant(&st.plant).cloned() else {
        return;
    };
    let u = views::units(&st.t(), phone);
    win.set_p_title(p.name.clone().into());
    win.set_p_can_edit(!p.view_only);
    // the photo header: newest first
    let mut photos: Vec<String> = p.photos.iter().rev().cloned().collect();
    photos.dedup();
    let imgs: Vec<slint::Image> = photos
        .iter()
        .take(10)
        .filter_map(|n| st.picture(n))
        .collect();
    if win.get_p_photo() >= i32::try_from(imgs.len()).unwrap_or(0) {
        win.set_p_photo(0);
    }
    win.set_p_photos(ModelRc::new(VecModel::from(imgs)));
    st.plant_photos = photos.into_iter().take(10).collect();
    win.set_p_name(p.name.clone().into());
    let sci = [p.scientific.as_str(), p.family.as_str()]
        .iter()
        .filter(|s| !s.is_empty())
        .copied()
        .collect::<Vec<_>>()
        .join(" · ");
    win.set_p_sci(sci.into());
    win.set_p_place(views::place(&st.t(), &p, true).into());
    let mut chips = Vec::new();
    if p.status != status::GROWING {
        chips.push(views::status_word(&p.status).to_string());
    }
    if p.view_only {
        chips.push("View only".into());
    }
    if !p.remote.owner.is_empty() {
        chips.push(format!("{}'s", p.remote.owner));
    }
    win.set_p_chips(strings(chips));
    let (safety, line, toxic) = views::safety(&p, lib());
    win.set_p_safety(safety.into());
    win.set_p_safety_line(line.into());
    win.set_p_toxic(toxic);
    win.set_p_main(
        match p.status.as_str() {
            status::WISHLIST => "I've got it now",
            status::GONE => "",
            _ => "Watered",
        }
        .into(),
    );
    if p.check_at > 0 {
        win.set_p_follow(format!("Check again on {}", views::day_words(p.check_at, phone)).into());
        win.set_p_follow_line(format!("Follow-up: {}", p.check_why).into());
    } else {
        win.set_p_follow(SharedString::new());
    }
    // Progress
    let (health, last, n) = progress::summary(&p);
    win.set_p_progress_empty(n == 0);
    win.set_p_progress_empty_line(
        "Track how it grows: add a photo and measurements every so often.".into(),
    );
    win.set_p_health(
        health
            .map(|h| h.word().to_string())
            .unwrap_or_else(|| "How it's doing".into())
            .into(),
    );
    win.set_p_health_line(
        last.map(|at| {
            format!(
                "Last update {} · {n} {}",
                views::day_words(at, phone),
                if n == 1 { "update" } else { "updates" }
            )
        })
        .unwrap_or_default()
        .into(),
    );
    let measures: Vec<PMeasure> = [Measure::Height, Measure::Spread, Measure::Leaves]
        .iter()
        .filter_map(|m| {
            let (_, last, change) = progress::change(&p, *m, 0, i64::MAX)?;
            Some(PMeasure {
                name: m.name().into(),
                value: m.shown(last, u.metric).into(),
                // a change needs two readings: one alone has nothing to compare with
                change: if progress::readings(&p, *m, 0, i64::MAX).len() >= 2 {
                    m.change(change, u.metric).into()
                } else {
                    SharedString::new()
                },
            })
        })
        .collect();
    win.set_p_measures(ModelRc::new(VecModel::from(measures)));
    let chartable: Vec<Measure> = progress::chartable(&p, 0, i64::MAX)
        .into_iter()
        .filter(|m| *m != Measure::Flowers)
        .collect();
    if st.chart >= chartable.len() {
        st.chart = 0;
    }
    win.set_p_chart_chips(strings(
        chartable.iter().map(|m| m.name().to_string()).collect(),
    ));
    win.set_p_chart_chip(i32::try_from(st.chart).unwrap_or(0));
    if let Some(m) = chartable.get(st.chart).copied() {
        let r = progress::readings(&p, m, 0, i64::MAX);
        let readings: Vec<plenty_ui::chart::Reading> = r
            .iter()
            .map(|(at, v)| plenty_ui::chart::Reading {
                at: *at as f64,
                value: *v,
                text: m.shown(*v, u.metric),
                when: views::day_words(*at, phone),
            })
            .collect();
        let ticks = month_ticks(&r, phone);
        let c = plenty_ui::chart::over_time(m.name(), &readings, &ticks);
        win.set_p_chart_line(c.line.into());
        win.set_p_chart_dots(ModelRc::new(VecModel::from(
            c.dots
                .iter()
                .map(|d| crate::ChartMark {
                    x: d.x,
                    y: d.y,
                    text: d.text.clone().into(),
                })
                .collect::<Vec<_>>(),
        )));
        win.set_p_chart_ticks(ModelRc::new(VecModel::from(
            c.ticks
                .iter()
                .map(|d| crate::ChartMark {
                    x: d.x,
                    y: d.y,
                    text: d.text.clone().into(),
                })
                .collect::<Vec<_>>(),
        )));
        win.set_p_chart_high(c.high.into());
        win.set_p_chart_low(c.low.into());
        win.set_p_chart_spoken(c.spoken.into());
    }
    // photos over time: newest first, each dated
    let mut strip: Vec<(String, i64)> = Vec::new();
    for up in p.progress.iter().rev() {
        for ph in &up.photos {
            strip.push((ph.clone(), up.at));
        }
    }
    let mut imgs = Vec::new();
    let mut dates = Vec::new();
    let mut names = Vec::new();
    for (n, at) in strip.iter().take(30) {
        if let Some(i) = st.thumb(n) {
            imgs.push(i);
            dates.push(views::day_words(*at, phone));
            names.push(n.clone());
        }
    }
    win.set_p_strip(ModelRc::new(VecModel::from(imgs)));
    win.set_p_strip_dates(strings(dates));
    st.strip = names;
    // care
    let rows = views::care_rows(&st.t(), phone, lib(), &p);
    win.set_p_care(ModelRc::new(VecModel::from(
        rows.iter()
            .map(|(t, title, line, off)| PCare {
                title: title.clone().into(),
                line: line.clone().into(),
                off: *off,
                icon: icon(task_icon(*t)),
            })
            .collect::<Vec<_>>(),
    )));
    st.care = rows.iter().map(|r| r.0).collect();
    let cool = {
        let t = st.t();
        t.care_settings().seasons
            && !plants::care::is_warm_season(
                t.home(&p.home_id),
                plants::dates::month(phone.now(), &plants_logic::phone::tz(phone)),
            )
    };
    win.set_p_care_note(
        if cool {
            "It's the cool season here: watering is stretched out and feeding has stopped."
        } else {
            ""
        }
        .into(),
    );
    win.set_p_spot(strings(views::spot_lines(&st.t(), &p, &u)));
    // journal
    let entries = views::journal(&p, phone, u.metric);
    let mut list = Vec::new();
    let mut ids = Vec::new();
    for (id, title, line, photo, is_progress) in entries.iter().take(60) {
        let thumb = st.thumb(photo);
        list.push(PEntry {
            title: title.clone().into(),
            line: line.clone().into(),
            has_thumb: thumb.is_some(),
            thumb: thumb.unwrap_or_default(),
        });
        ids.push((id.clone(), *is_progress));
    }
    win.set_p_journal(ModelRc::new(VecModel::from(list)));
    st.journal = ids;
    // about
    let entry = if p.care_key.is_empty() {
        lib().find(&p.scientific, &p.name)
    } else {
        lib().get(&p.care_key)
    };
    let about = entry
        .map(|e| {
            let mut s = e.about.clone();
            for tip in &e.tips {
                s.push_str(&format!("\n• {tip}"));
            }
            s
        })
        .unwrap_or_default();
    // Wikipedia's summary under About this plant, when Wikipedia is on (0.20.4's "About this plant"; fetched once
    // per open of the app, away from the screen)
    let wiki_on = plants_logic::sources::is_on(&st.t(), plants::settings::source::INFO_WIKIPEDIA);
    // GBIF fills an empty family once, on your own plant (0.20.4's), when GBIF is on
    let gbif_on = plants_logic::sources::is_on(&st.t(), plants::settings::source::INFO_GBIF);
    if gbif_on
        && p.family.trim().is_empty()
        && !p.scientific.trim().is_empty()
        && p.remote.is_mine()
        && !p.view_only
    {
        gbif_family(phone, &p.id, &p.scientific);
    }
    let about = match wiki_summary(win, phone, wiki_on, &p.scientific) {
        Some(w) if about.is_empty() => w,
        Some(w) => format!("{about}\n\n{w}"),
        None => about,
    };
    let notes = if p.notes.is_empty() {
        about
    } else if about.is_empty() {
        p.notes.clone()
    } else {
        format!("{}\n\n{about}", p.notes)
    };
    win.set_p_about(notes.into());
    // your own web pages about a plant, with its names filled in
    let links: Vec<(String, String)> = {
        let t = st.t();
        plants_logic::sources::active(&t, phone, "info")
            .into_iter()
            .filter(|x| x.kind == plants_logic::sources::KIND_LINK && !x.url.is_empty())
            .map(|x| {
                let url = x
                    .url
                    .replace("{name}", &plants::labels::uri_encode(&p.name))
                    .replace("{scientific}", &plants::labels::uri_encode(&p.scientific));
                (format!("Read on {}", x.name), url)
            })
            .collect()
    };
    win.set_p_links(strings(links.iter().map(|l| l.0.clone()).collect()));
    st.links = links.into_iter().map(|l| l.1).collect();
    win.set_p_wiki(
        if wiki_on && !p.scientific.is_empty() {
            "Read on Wikipedia"
        } else {
            ""
        }
        .into(),
    );
    let fam = views::family(&st.t(), &p);
    win.set_p_family(strings(fam.iter().map(|f| f.1.clone()).collect()));
    st.family = fam.into_iter().map(|f| f.0).collect();
}

/// The first of each month between the readings, for the chart's bottom.
fn month_ticks(r: &[(i64, f64)], phone: &dyn AppPhone) -> Vec<(f64, String)> {
    let (Some(first), Some(last)) = (r.first(), r.last()) else {
        return Vec::new();
    };
    let tz = plants_logic::phone::tz(phone);
    let mut out = Vec::new();
    let Ok(start) = jiff::Timestamp::from_millisecond(first.0) else {
        return out;
    };
    let mut d = start.to_zoned(tz.clone()).date().first_of_month();
    for _ in 0..24 {
        d = d.checked_add(jiff::Span::new().months(1)).unwrap_or(d);
        let Ok(z) = d.to_zoned(tz.clone()) else { break };
        let ms = z.timestamp().as_millisecond();
        if ms > last.0 {
            break;
        }
        let m = views::MONTHS
            .get(usize::try_from(d.month() - 1).unwrap_or(0))
            .unwrap_or(&"");
        out.push((ms as f64, m.chars().take(3).collect()));
    }
    out
}

/// A pot label scanned (or a link opened): its plant, or what it was.
pub(crate) fn label_scanned(win: &PlantsWindow, st: &mut Ui, phone: &dyn AppPhone, text: &str) {
    if text.trim().starts_with(plants::export::SEND_PREFIX) {
        let r = {
            let mut t = st.t();
            plants_logic::data::received(&mut t, phone, text)
        };
        say(win, Some(r.unwrap_or_else(|e| e)));
        show_main(win, st, phone);
        return;
    }
    let prefix = phone.client().and_then(|c| c.prefix());
    let found = {
        let t = st.t();
        plants::labels::find(&t.plants, text, prefix.as_deref()).map(|p| p.id.clone())
    };
    match found {
        Some(id) => open_plant(win, st, phone, &id),
        None => say(win, Some("That label isn't for one of your plants.".into())),
    }
}

/// Scans a pot label with the camera.
pub(crate) fn scan_label(win: &PlantsWindow, phone: &dyn AppPhone) {
    let w3 = win.as_weak();
    with_camera(
        phone,
        Box::new(move |phone: &dyn AppPhone| {
            phone.scan_code(
                "Point the camera at the pot label's code",
                Box::new(move |code| {
                    let Some(code) = code else { return };
                    let _ = slint::invoke_from_event_loop(move || {
                        if let Some(win) = w3.upgrade() {
                            win.invoke_file_in(format!("label:{code}").into());
                        }
                    });
                }),
            );
        }),
    );
}

/// Takes a photo or picks some (Take a photo, Your photos), handed back as `tag`.
pub(crate) fn photos_for(win: &PlantsWindow, st: &mut Ui, what: &str) {
    menu(
        win,
        st,
        &format!("photo_from:{what}"),
        vec![
            ("Take a photo".into(), "camera".into(), false),
            ("Your photos".into(), "gallery".into(), false),
        ],
    );
}

fn photo_from(win: &PlantsWindow, phone: &dyn AppPhone, how: &str, tag: &str) {
    let w3 = win.as_weak();
    let tag = tag.to_string();
    if how == "camera" {
        with_camera(
            phone,
            Box::new(move |phone: &dyn AppPhone| {
                phone.take_photo(Box::new(move |got| {
                    if let Some(bytes) = got {
                        crate::hand_in(
                            &w3,
                            &tag,
                            vec![crate::Picked {
                                bytes,
                                name: String::new(),
                                mime: "image/jpeg".into(),
                            }],
                        );
                    }
                }));
            }),
        );
    } else {
        phone.take_photos(Box::new(move |got| {
            if !got.is_empty() {
                crate::hand_in(
                    &w3,
                    &tag,
                    got.into_iter()
                        .map(|bytes| crate::Picked {
                            bytes,
                            name: String::new(),
                            mime: "image/jpeg".into(),
                        })
                        .collect(),
                );
            }
        }));
    }
}

fn task_done(win: &PlantsWindow, st: &mut Ui, phone: &dyn AppPhone, plant: &str, t: Task) {
    if t == Task::Progress {
        forms::open_progress(win, st, phone, plant, None);
        return;
    }
    let by = st.me(phone);
    let r = {
        let mut k = st.t();
        let r = act::done(&mut k, phone, plant, t, &by);
        plants_logic::remind::plan(&k, phone, lib());
        r
    };
    if let Err(e) = r {
        say(win, Some(e.0));
    }
}

fn snooze_menu(win: &PlantsWindow, st: &mut Ui, plant: &str, t: Task) {
    let key = format!("snooze:{plant}:{}", t.key());
    menu(
        win,
        st,
        &key,
        vec![
            ("For a day".into(), "1".into(), false),
            ("For 2 days".into(), "2".into(), false),
            ("For 3 days".into(), "3".into(), false),
            ("For 7 days".into(), "7".into(), false),
            ("Skip this time".into(), "skip".into(), false),
        ],
    );
}

fn add_plant_menu(win: &PlantsWindow, st: &mut Ui) {
    menu(
        win,
        st,
        "add_plant",
        vec![
            ("Identify a plant".into(), "identify".into(), false),
            ("Add by name".into(), "name".into(), false),
        ],
    );
}

pub(crate) fn wire(win: &PlantsWindow, st: &Rc<RefCell<Ui>>, phone: &Rc<dyn AppPhone>) {
    on!(win, st, phone, on_tab_chosen, |i| {
        let mut s = take!(st);
        s.query.clear();
        win.set_main_search(SharedString::new());
        if i == 1 {
            s.plant_chip = 0;
        }
        to_tabs(&win, &mut s, phone.as_ref(), i);
    });
    on!(win, st, phone, on_main_searched, |q| {
        let mut s = take!(st);
        s.query = q.to_string();
        show_main(&win, &mut s, phone.as_ref());
    });
    on!(win, st, phone, on_chip_chosen, |i| {
        let mut s = take!(st);
        if win.get_tab() == 0 {
            s.spot_chip = usize::try_from(i).unwrap_or(0);
        } else {
            s.plant_chip = usize::try_from(i).unwrap_or(0);
        }
        show_main(&win, &mut s, phone.as_ref());
    });
    on!(win, st, phone, on_switch_tapped, || {
        let mut s = take!(st);
        pages::open_switch(&win, &mut s, phone.as_ref());
    });
    on!(win, st, phone, on_sort_tapped, || {
        let mut s = take!(st);
        let now = s.t().words("sort");
        crate::choose(
            &win,
            &mut s,
            "sort",
            "Sort plants by",
            vec![
                ("care".into(), "Needs care first".into()),
                ("name".into(), "Name".into()),
                ("recent".into(), "Recently added".into()),
            ],
            if now.is_empty() { "care" } else { &now },
        );
    });
    on!(win, st, phone, on_add_tapped, || {
        let mut s = take!(st);
        add_plant_menu(&win, &mut s);
        win.set_menu_at_action(true);
    });
    // Today
    on!(win, st, phone, on_t_first_tapped, || {
        let mut s = take!(st);
        forms::open_home(&win, &mut s, phone.as_ref(), None);
    });
    on!(win, st, phone, on_t_identify_tapped, || {
        let mut s = take!(st);
        forms::open_identify(&win, &mut s, phone.as_ref(), Vec::new());
    });
    on!(win, st, phone, on_t_by_name_tapped, || {
        let mut s = take!(st);
        pages::open_library(&win, &mut s, phone.as_ref(), "add");
    });
    on!(win, st, phone, on_t_card_tapped, |i| {
        let mut s = take!(st);
        let Some(c) = s
            .shown_cards
            .get(usize::try_from(i).unwrap_or(usize::MAX))
            .cloned()
        else {
            return;
        };
        match c.as_str() {
            "away" => pages::open(&win, &mut s, phone.as_ref(), "away"),
            "weather_off" => {
                s.nav = plenty_ui::shared::Nav::default();
                s.nav.open(plants_logic::pages::SOURCES);
                s.nav.open(&format!("{}weather", plants_logic::pages::AREA));
                push(&mut s, Place::Settings);
                crate::show_settings(&win, &s, phone.as_ref());
                win.set_screen(1);
            }
            "place" => {
                let home = s.t().state.home.clone();
                forms::open_home(&win, &mut s, phone.as_ref(), Some(&home));
            }
            other => {
                if let Some(p) = other.strip_prefix("follow:") {
                    let key = format!("follow:{p}");
                    menu(
                        &win,
                        &mut s,
                        &key,
                        vec![
                            ("It's looking better".into(), "better".into(), false),
                            ("Diagnose it again".into(), "again".into(), false),
                            ("Open the plant".into(), "open".into(), false),
                        ],
                    );
                }
            }
        }
    });
    on!(win, st, phone, on_t_task_opened, |i| {
        let mut s = take!(st);
        if let Some((p, _)) = s
            .shown_tasks
            .get(usize::try_from(i).unwrap_or(usize::MAX))
            .cloned()
        {
            open_plant(&win, &mut s, phone.as_ref(), &p);
        }
    });
    on!(win, st, phone, on_t_task_done, |i| {
        let mut s = take!(st);
        if let Some((p, t)) = s
            .shown_tasks
            .get(usize::try_from(i).unwrap_or(usize::MAX))
            .cloned()
        {
            task_done(&win, &mut s, phone.as_ref(), &p, t);
            show_main(&win, &mut s, phone.as_ref());
        }
    });
    on!(win, st, phone, on_t_task_snooze, |i| {
        let mut s = take!(st);
        if let Some((p, t)) = s
            .shown_tasks
            .get(usize::try_from(i).unwrap_or(usize::MAX))
            .cloned()
        {
            snooze_menu(&win, &mut s, &p, t);
        }
    });
    on!(win, st, phone, on_t_task_held, |i| {
        let mut s = take!(st);
        if let Some((p, t)) = s
            .shown_tasks
            .get(usize::try_from(i).unwrap_or(usize::MAX))
            .cloned()
        {
            let key = format!("task:{p}:{}", t.key());
            let first = if t == Task::Water {
                "Water anyway"
            } else {
                "Done"
            };
            menu(
                &win,
                &mut s,
                &key,
                vec![
                    (first.into(), "done".into(), false),
                    ("Snooze".into(), "snooze".into(), false),
                    ("Skip this time".into(), "skip".into(), false),
                ],
            );
        }
    });
    on!(win, st, phone, on_t_done_tapped, |i| {
        let mut s = take!(st);
        if let Some(p) = s
            .shown_done
            .get(usize::try_from(i).unwrap_or(usize::MAX))
            .cloned()
        {
            open_plant(&win, &mut s, phone.as_ref(), &p);
        }
    });
    // Plants
    on!(win, st, phone, on_g_tapped, |r, c| {
        let mut s = take!(st);
        let i = usize::try_from(r * 2 + c).unwrap_or(usize::MAX);
        if let Some(p) = s.shown_tiles.get(i).cloned() {
            open_plant(&win, &mut s, phone.as_ref(), &p);
        }
    });
    // Scan
    on!(win, st, phone, on_s_identify_tapped, || {
        let mut s = take!(st);
        forms::open_identify(&win, &mut s, phone.as_ref(), Vec::new());
    });
    on!(win, st, phone, on_s_diagnose_tapped, || {
        let mut s = take!(st);
        forms::open_diagnose(&win, &mut s, phone.as_ref(), "");
    });
    on!(win, st, phone, on_s_photo_tapped, || {
        let w3 = win.as_weak();
        phone.take_photos(Box::new(move |got| {
            if !got.is_empty() {
                crate::hand_in(
                    &w3,
                    "identify_photos",
                    got.into_iter()
                        .map(|bytes| crate::Picked {
                            bytes,
                            name: String::new(),
                            mime: "image/jpeg".into(),
                        })
                        .collect(),
                );
            }
        }));
    });
    on!(win, st, phone, on_s_label_tapped, || {
        scan_label(&win, phone.as_ref());
    });
    on!(win, st, phone, on_s_recent_tapped, |i| {
        let mut s = take!(st);
        if let Some(id) = s
            .shown_scans
            .get(usize::try_from(i).unwrap_or(usize::MAX))
            .cloned()
        {
            // reopened as it was: Best matches, or Diagnose's results
            let Some(scan) = s.t().scans.iter().find(|x| x.id == id).cloned() else {
                return;
            };
            s.found_photos = vec![scan.photo.clone()]
                .into_iter()
                .filter(|n| !n.is_empty())
                .collect();
            if scan.kind == "diagnose" {
                let o = plants::json::object(&scan.data).unwrap_or_default();
                let report = plants::diagnose::Report::from_json(&o);
                let ai = plants::json::text(&o, "ai");
                s.diagnosed = Some((
                    report,
                    if ai.is_empty() { None } else { Some(ai) },
                    scan.plant_id.clone(),
                ));
                pages::open(&win, &mut s, phone.as_ref(), "diagnosed");
            } else {
                let (candidates, used) = plants::identify::read_scan(&scan.data);
                s.found = Some(plants_logic::identify::Found {
                    candidates,
                    used,
                    problems: Vec::new(),
                });
                pages::open(&win, &mut s, phone.as_ref(), "found");
            }
        }
    });
    on!(win, st, phone, on_s_recent_held, |i| {
        let mut s = take!(st);
        if let Some(id) = s
            .shown_scans
            .get(usize::try_from(i).unwrap_or(usize::MAX))
            .cloned()
        {
            confirm(
                &win,
                &mut s,
                &format!("delete_scan:{id}"),
                "Delete this scan?",
                "",
                "Delete",
                "Cancel",
                true,
            );
        }
    });
    // Tools
    on!(win, st, phone, on_tool_tapped, |g, r, t| {
        let mut s = take!(st);
        let key = TOOLS
            .get(usize::try_from(g).unwrap_or(9))
            .and_then(|(_, tools)| tools.get(usize::try_from(r * 3 + t).unwrap_or(99)))
            .map(|x| x.0);
        match key {
            Some("wishlist") => {
                s.plant_chip = 5;
                to_tabs(&win, &mut s, phone.as_ref(), 1);
            }
            Some("light") => pages::open_light(&win, &mut s, phone.as_ref(), None),
            Some(k) => pages::open(&win, &mut s, phone.as_ref(), k),
            None => {}
        }
    });
    wire_plant(win, st, phone);
}

fn wire_plant(win: &PlantsWindow, st: &Rc<RefCell<Ui>>, phone: &Rc<dyn AppPhone>) {
    on!(win, st, phone, on_p_back, || {
        let mut s = take!(st);
        go_back(&win, &mut s, phone.as_ref());
    });
    on!(win, st, phone, on_p_edit, || {
        let mut s = take!(st);
        let id = s.plant.clone();
        forms::open_plant_form(&win, &mut s, phone.as_ref(), &id);
    });
    on!(win, st, phone, on_p_share, || {
        let mut s = take!(st);
        let mine = s.t().plant(&s.plant).is_some_and(|p| p.remote.is_mine());
        let mut items = Vec::new();
        if crate::Ui::joined(phone.as_ref()) && mine {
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
        menu(&win, &mut s, "share", items);
    });
    on!(win, st, phone, on_p_more, || {
        let mut s = take!(st);
        let can = s.t().plant(&s.plant).is_some_and(|p| !p.view_only);
        let mut items = vec![
            ("Move".into(), "move".into(), false),
            ("Change status".into(), "status".into(), false),
            ("Add a cutting".into(), "cutting".into(), false),
            ("Pot label".into(), "label".into(), false),
            ("Progress report".into(), "report".into(), false),
        ];
        if can {
            items.push(("Delete".into(), "delete".into(), true));
        }
        menu(&win, &mut s, "plant_more", items);
    });
    on!(win, st, phone, on_p_photo_tapped, || {
        let mut s = take!(st);
        let list = s.plant_photos.clone();
        let at = usize::try_from(win.get_p_photo()).unwrap_or(0);
        pages::open_viewer(&win, &mut s, phone.as_ref(), list, at);
    });
    on!(win, st, phone, on_p_add_photo_tapped, || {
        let mut s = take!(st);
        let id = s.plant.clone();
        photos_for(&win, &mut s, &format!("plant_photo:{id}"));
    });
    on!(win, st, phone, on_p_place_tapped, || {
        let mut s = take!(st);
        pages::open_move(&win, &mut s, phone.as_ref());
    });
    on!(win, st, phone, on_p_move_tapped, || {
        let mut s = take!(st);
        pages::open_move(&win, &mut s, phone.as_ref());
    });
    on!(win, st, phone, on_p_safety_tapped, || {
        phone.open_link(
            "https://www.aspca.org/pet-care/animal-poison-control/toxic-and-non-toxic-plants",
        );
    });
    on!(win, st, phone, on_p_main_tapped, || {
        let mut s = take!(st);
        let id = s.plant.clone();
        let wish = s
            .t()
            .plant(&id)
            .is_some_and(|p| p.status == status::WISHLIST);
        if wish {
            let mut t = s.t();
            let _ = act::set_status(&mut t, phone.as_ref(), &id, status::GROWING);
            drop(t);
            say(&win, Some("Moved to your plants".into()));
        } else {
            task_done(&win, &mut s, phone.as_ref(), &id, Task::Water);
            say(&win, Some("Watered".into()));
        }
        show_plant(&win, &mut s, phone.as_ref());
    });
    on!(win, st, phone, on_p_diagnose_tapped, || {
        let mut s = take!(st);
        let id = s.plant.clone();
        forms::open_diagnose(&win, &mut s, phone.as_ref(), &id);
    });
    on!(win, st, phone, on_p_follow_tapped, || {
        let mut s = take!(st);
        let key = format!("follow:{}", s.plant);
        menu(
            &win,
            &mut s,
            &key,
            vec![
                ("It's looking better".into(), "better".into(), false),
                ("Diagnose it again".into(), "again".into(), false),
            ],
        );
    });
    on!(win, st, phone, on_p_chart_chosen, |i| {
        let mut s = take!(st);
        s.chart = usize::try_from(i).unwrap_or(0);
        show_plant(&win, &mut s, phone.as_ref());
    });
    on!(win, st, phone, on_p_strip_tapped, |i| {
        let mut s = take!(st);
        let list = s.strip.clone();
        pages::open_viewer(
            &win,
            &mut s,
            phone.as_ref(),
            list,
            usize::try_from(i).unwrap_or(0),
        );
    });
    on!(win, st, phone, on_p_compare_tapped, || {
        let mut s = take!(st);
        pages::open_compare(&win, &mut s, phone.as_ref());
    });
    on!(win, st, phone, on_p_update_tapped, || {
        let mut s = take!(st);
        let id = s.plant.clone();
        forms::open_progress(&win, &mut s, phone.as_ref(), &id, None);
    });
    on!(win, st, phone, on_p_report_tapped, || {
        let mut s = take!(st);
        let id = s.plant.clone();
        pages::open(&win, &mut s, phone.as_ref(), &format!("report:{id}"));
    });
    on!(win, st, phone, on_p_care_tapped, |i| {
        let mut s = take!(st);
        let Some(t) = s
            .care
            .get(usize::try_from(i).unwrap_or(usize::MAX))
            .copied()
        else {
            return;
        };
        let key = format!("care:{}", t.key());
        let off = s.t().plant(&s.plant).is_some_and(|p| p.every(t) <= 0);
        let mut items = Vec::new();
        if !off {
            items.push(("Done now".to_string(), "done".to_string(), false));
        }
        items.push(("How often".into(), "often".into(), false));
        if !off {
            items.push(("Turn off".into(), "off".into(), false));
        }
        menu(&win, &mut s, &key, items);
    });
    on!(win, st, phone, on_p_measure_tapped, || {
        let mut s = take!(st);
        let p = s
            .t()
            .plant(&s.plant)
            .map(|p| (p.home_id.clone(), p.spot_id.clone()));
        pages::open_light(&win, &mut s, phone.as_ref(), p);
    });
    on!(win, st, phone, on_p_entry_tapped, |i| {
        let mut s = take!(st);
        let Some((id, is_progress)) = s
            .journal
            .get(usize::try_from(i).unwrap_or(usize::MAX))
            .cloned()
        else {
            return;
        };
        let photos: Vec<String> = {
            let t = s.t();
            let Some(p) = t.plant(&s.plant) else { return };
            if is_progress {
                p.progress
                    .iter()
                    .find(|u| u.id == id)
                    .map(|u| u.photos.clone())
                    .unwrap_or_default()
            } else {
                p.log
                    .iter()
                    .find(|e| e.id == id)
                    .map(|e| vec![e.photo.clone()])
                    .unwrap_or_default()
                    .into_iter()
                    .filter(|x| !x.is_empty())
                    .collect()
            }
        };
        if !photos.is_empty() {
            pages::open_viewer(&win, &mut s, phone.as_ref(), photos, 0);
        }
    });
    on!(win, st, phone, on_p_entry_held, |i| {
        let mut s = take!(st);
        let Some((id, is_progress)) = s
            .journal
            .get(usize::try_from(i).unwrap_or(usize::MAX))
            .cloned()
        else {
            return;
        };
        if is_progress {
            let key = format!("update:{id}");
            menu(
                &win,
                &mut s,
                &key,
                vec![
                    ("Edit".into(), "edit".into(), false),
                    ("Delete".into(), "delete".into(), true),
                ],
            );
        }
    });
    on!(win, st, phone, on_p_add_note_tapped, || {
        let mut s = take!(st);
        ask_text(
            &win,
            &mut s,
            "note",
            "Add a note",
            "",
            "Note",
            "",
            "Add",
            false,
        );
    });
    on!(win, st, phone, on_p_link_tapped, |i| {
        let Ok(s) = st.try_borrow() else { return };
        if let Some(url) = s.links.get(usize::try_from(i).unwrap_or(usize::MAX)) {
            phone.open_link(url);
        }
    });
    on!(win, st, phone, on_p_wiki_tapped, || {
        let Ok(s) = st.try_borrow() else { return };
        let name = s
            .t()
            .plant(&s.plant)
            .map(|p| p.scientific.replace(' ', "_"))
            .unwrap_or_default();
        phone.open_link(&format!(
            "https://en.wikipedia.org/wiki/{}",
            plants::labels::uri_encode(&name)
        ));
    });
    on!(win, st, phone, on_p_family_tapped, |i| {
        let mut s = take!(st);
        if let Some(id) = s
            .family
            .get(usize::try_from(i).unwrap_or(usize::MAX))
            .cloned()
        {
            open_plant(&win, &mut s, phone.as_ref(), &id);
        }
    });
}

/// A menu choice that's the main screens' or the plant's. Whether it was.
pub(crate) fn menu_picked(
    win: &PlantsWindow,
    st: &mut Ui,
    phone: &dyn AppPhone,
    what: &str,
    v: &str,
) -> bool {
    let by = st.me(phone);
    if what == "add_plant" {
        if v == "identify" {
            forms::open_identify(win, st, phone, Vec::new());
        } else {
            pages::open_library(win, st, phone, "add");
        }
        return true;
    }
    if let Some(tag) = what.strip_prefix("photo_from:") {
        photo_from(win, phone, v, tag);
        return true;
    }
    if let Some(rest) = what.strip_prefix("snooze:") {
        let Some((plant, task)) = rest.rsplit_once(':') else {
            return true;
        };
        let Some(t) = Task::of(task) else { return true };
        {
            let mut k = st.t();
            if v == "skip" {
                let _ = act::skip(&mut k, phone, plant, t, &by);
            } else if let Ok(days) = v.parse::<i64>() {
                let _ = act::snooze(&mut k, phone, plant, t, days);
            }
            plants_logic::remind::plan(&k, phone, lib());
        }
        crate::refresh(win, st, phone);
        return true;
    }
    if let Some(rest) = what.strip_prefix("task:") {
        let Some((plant, task)) = rest.rsplit_once(':') else {
            return true;
        };
        let Some(t) = Task::of(task) else { return true };
        match v {
            "done" => task_done(win, st, phone, plant, t),
            "snooze" => {
                snooze_menu(win, st, plant, t);
                return true;
            }
            _ => {
                let mut k = st.t();
                let _ = act::skip(&mut k, phone, plant, t, &by);
            }
        }
        crate::refresh(win, st, phone);
        return true;
    }
    if let Some(plant) = what.strip_prefix("follow:") {
        match v {
            "better" => {
                let mut k = st.t();
                let _ = act::follow_up_better(&mut k, phone, plant, &by);
                drop(k);
                say(win, Some("Follow-up ended".into()));
            }
            "again" => forms::open_diagnose(win, st, phone, plant),
            _ => open_plant(win, st, phone, plant),
        }
        if v != "again" && v != "open" {
            crate::refresh(win, st, phone);
        }
        return true;
    }
    if let Some(task) = what.strip_prefix("care:") {
        let Some(t) = Task::of(task) else { return true };
        let plant = st.plant.clone();
        match v {
            "done" => task_done(win, st, phone, &plant, t),
            "often" => {
                let now = st.t().plant(&plant).map(|p| p.every(t)).unwrap_or(0);
                let shown = if now > 0 {
                    now
                } else if t == Task::Progress {
                    plants::progress::REMINDER_DAYS
                } else {
                    7
                };
                ask_text(
                    win,
                    st,
                    &format!("every:{task}"),
                    "How often",
                    &format!("{}: every how many days?", t.name()),
                    "Days",
                    &shown.to_string(),
                    "Use",
                    true,
                );
                return true;
            }
            _ => {
                let mut k = st.t();
                let _ = act::set_every(&mut k, phone, &plant, t, 0);
            }
        }
        show_plant(win, st, phone);
        return true;
    }
    if let Some(id) = what.strip_prefix("update:") {
        let plant = st.plant.clone();
        if v == "edit" {
            forms::open_progress(win, st, phone, &plant, Some(id));
        } else {
            let r = {
                let mut k = st.t();
                act::delete_progress(&mut k, phone, &plant, id)
            };
            match r {
                Ok(()) => say_undo(
                    win,
                    st,
                    "Progress update deleted",
                    vec![(plants_logic::keep::coll::PROGRESS.into(), id.to_string())],
                ),
                Err(e) => say(win, Some(e.0)),
            }
            show_plant(win, st, phone);
        }
        return true;
    }
    match what {
        "share" => {
            let plant = st.plant.clone();
            match v {
                "nearby" | "words" => {
                    let list: Vec<plants::model::Plant> =
                        st.t().plant(&plant).cloned().into_iter().collect();
                    if v == "nearby" {
                        let r = plants_logic::data::send_once(&st.t(), &list);
                        match r {
                            Ok((text, all)) => {
                                crate::send_once(win, phone, "Send to a phone nearby", &text);
                                if !all {
                                    say(win, Some("Some photos were left out: only 30 MB of photos go at once.".into()));
                                }
                            }
                            Err(e) => say(win, Some(e)),
                        }
                    } else if let Some(p) = list.first() {
                        let words = share_words(st, p);
                        phone.share_text(&p.name, &words);
                    }
                }
                share => {
                    let mut k = st.t();
                    if let Some(mut p) = k.plant(&plant).cloned() {
                        p.remote.share = share.to_string();
                        let sid_end = format!(".{}", p.id);
                        k.state.own.sent.retain(|key, _| !key.ends_with(&sid_end));
                        let _ = act::save_plant(&mut k, phone, p);
                    }
                    drop(k);
                    say(win, Some(plenty_ui::share::label(Some(v), |_| None)));
                }
            }
            true
        }
        "plant_more" => {
            let plant = st.plant.clone();
            match v {
                "move" => pages::open_move(win, st, phone),
                "status" => {
                    let now = st
                        .t()
                        .plant(&plant)
                        .map(|p| p.status.clone())
                        .unwrap_or_default();
                    crate::choose(
                        win,
                        st,
                        "status",
                        "Change status",
                        vec![
                            (status::GROWING.into(), "Growing: one you look after".into()),
                            (
                                status::PROPAGATING.into(),
                                "Propagating: a cutting or pup getting started".into(),
                            ),
                            (
                                status::WISHLIST.into(),
                                "Wishlist: one you'd like to get".into(),
                            ),
                            (
                                status::GONE.into(),
                                "Gone: kept with its journal, no reminders".into(),
                            ),
                        ],
                        &now,
                    );
                }
                "cutting" => {
                    let r = {
                        let mut k = st.t();
                        act::add_cutting(&mut k, phone, lib(), &plant, &by)
                    };
                    if let Ok(Some(id)) = r {
                        say(win, Some("Cutting added".into()));
                        open_plant(win, st, phone, &id);
                    }
                }
                "label" => {
                    let prefix = phone.client().and_then(|c| c.prefix());
                    let pdf = {
                        let t = st.t();
                        let list: Vec<&plants::model::Plant> =
                            t.plant(&plant).into_iter().collect();
                        plants_logic::pdf::labels(&t, &list, prefix.as_deref())
                    };
                    match pdf {
                        Ok(bytes) => {
                            if let Err(e) = phone.print_pdf("Pot label.pdf", &bytes) {
                                say(win, Some(e));
                            }
                        }
                        Err(e) => say(win, Some(e)),
                    }
                }
                "report" => pages::open(win, st, phone, &format!("report:{plant}")),
                "delete" => {
                    let r = {
                        let mut k = st.t();
                        act::delete_plant(&mut k, phone, &plant)
                    };
                    match r {
                        Ok(()) => {
                            go_back(win, st, phone);
                            say_undo(
                                win,
                                st,
                                "Plant deleted",
                                vec![(plants_logic::keep::coll::PLANT.into(), plant)],
                            );
                        }
                        Err(e) => say(win, Some(e.0)),
                    }
                }
                _ => {}
            }
            true
        }
        _ => false,
    }
}

/// A plant as words for the share sheet.
fn share_words(st: &Ui, p: &plants::model::Plant) -> String {
    let mut s = p.name.clone();
    if !p.scientific.is_empty() {
        s.push_str(&format!(" ({})", p.scientific));
    }
    for t in [Task::Water, Task::Fertilise, Task::Mist] {
        let d = p.every(t);
        if d > 0 {
            s.push_str(&format!("\n{} every {d} days", t.name()));
        }
    }
    if let Some(l) = plants::model::Light::of(&p.light_need) {
        s.push_str(&format!("\nNeeds {}", views::light_name(l).to_lowercase()));
    }
    if p.is_toxic() {
        s.push_str("\nToxic to pets");
    }
    let _ = st;
    s.push_str("\n\nFrom Plenty Plants");
    s
}

/// A choice that's the main screens'. Whether it was.
pub(crate) fn chose(
    win: &PlantsWindow,
    st: &mut Ui,
    phone: &dyn AppPhone,
    what: &str,
    v: &str,
) -> bool {
    match what {
        "sort" => {
            let _ = st.t().set("sort", serde_json::json!(v));
            show_main(win, st, phone);
            true
        }
        "status" => {
            let plant = st.plant.clone();
            let _ = act::set_status(&mut st.t(), phone, &plant, v);
            show_plant(win, st, phone);
            true
        }
        _ => false,
    }
}

/// A confirm that's the main screens'. Whether it was.
pub(crate) fn confirmed(win: &PlantsWindow, st: &mut Ui, phone: &dyn AppPhone, what: &str) -> bool {
    if let Some(id) = what.strip_prefix("delete_scan:") {
        let _ = st.t().delete_scan(id);
        show_main(win, st, phone);
        return true;
    }
    false
}

/// Words given for the main screens. Whether they were.
pub(crate) fn text_done(
    win: &PlantsWindow,
    st: &mut Ui,
    phone: &dyn AppPhone,
    what: &str,
    text: &str,
) -> bool {
    let by = st.me(phone);
    if what == "note" {
        if !text.trim().is_empty() {
            let plant = st.plant.clone();
            let _ = act::add_note(&mut st.t(), phone, &plant, text, &by);
            show_plant(win, st, phone);
        }
        return true;
    }
    if let Some(task) = what.strip_prefix("every:") {
        if let (Some(t), Ok(days)) = (Task::of(task), text.trim().parse::<i32>()) {
            let plant = st.plant.clone();
            let mut k = st.t();
            let _ = act::set_every(&mut k, phone, &plant, t, days.clamp(0, 365));
            plants_logic::remind::plan(&k, phone, lib());
            drop(k);
            show_plant(win, st, phone);
        }
        return true;
    }
    false
}

/// Photos or a code handed back for the main screens. Whether they were.
pub(crate) fn file_in(win: &PlantsWindow, st: &mut Ui, phone: &dyn AppPhone, tag: &str) -> bool {
    if let Some(code) = tag.strip_prefix("label:") {
        label_scanned(win, st, phone, code);
        return true;
    }
    if tag == "identify_photos" {
        let got: Vec<Vec<u8>> = crate::taken_in().into_iter().map(|p| p.bytes).collect();
        forms::open_identify(win, st, phone, got);
        return true;
    }
    if let Some(plant) = tag.strip_prefix("plant_photo:") {
        let by = st.me(phone);
        let got = crate::taken_in();
        let mut n = 0;
        {
            let mut k = st.t();
            let ids = plants_logic::phone::Ids::new(phone);
            for p in got {
                if let Ok(name) = k.save_photo(&p.bytes, &ids) {
                    let _ = act::add_photo(&mut k, phone, plant, &name, &by);
                    n += 1;
                }
            }
            let _ = k.save_state();
        }
        if n == 0 {
            say(win, Some("That photo couldn't be read.".into()));
        }
        win.set_p_photo(0);
        show_plant(win, st, phone);
        return true;
    }
    if tag == "first:" {
        let got = crate::taken_in();
        let Some(p) = got.into_iter().next() else {
            return true;
        };
        let r = {
            let mut k = st.t();
            let r = plants_logic::data::bring_in(&mut k, phone, &p.bytes);
            if r.is_ok() {
                k.state.welcomed = true;
                let _ = k.save_state();
            }
            r
        };
        match r {
            Ok(words) => {
                to_tabs(win, st, phone, 0);
                say(win, Some(words));
            }
            Err(e) => say(win, Some(e)),
        }
        return true;
    }
    false
}
