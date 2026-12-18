//! Plants' own Settings pages (handover §7) and what Plenty Core's shared pages need from Plants: the main page in the
//! family order (Plenty Connect, Other ways to sync; Your data, Backups, Recycle bin; **Plants**: Homes and spots,
//! Plants and care, Sources and AI; Notifications; Permissions; Look and feel with Make it yours's Widgets first;
//! Privacy and security with Going online; Help, Send feedback, About, Plenty Software), Plants and care (today's
//! values exactly), Sources and AI with each area's page and AI write-ups, Notifications (the daily reminder and
//! Away mode), Permissions, Your data's own formats, and the credits.

use plants::settings::{source as ids, HOT_CHOICES, RAIN_CHOICES, REMIND_TIMES};
use plenty_ui::settings::{make, App, Need, NeedGroup, Page, Row, Section, Value};
use serde_json::json;

use crate::keep::{Kept, Problem};
use crate::phone::Phone;
use crate::sources;

/// Homes and spots (opens Plants' own screen).
pub const HOMES: &str = "pl_homes";
/// Plants and care.
pub const CARE: &str = "pl_care";
/// Sources and AI.
pub const SOURCES: &str = "pl_sources";
/// AI write-ups.
pub const AI: &str = "pl_ai";
/// An area's page: `pl_src_<area>`.
pub const AREA: &str = "pl_src_";

/// The app's Settings description.
pub fn app() -> App {
    App {
        name: "Plenty Plants".into(),
        description: "Your plants, their care, and where the answers come from".into(),
        connect: true,
        other_sync: true,
        backups: true,
        bin: true,
        own: vec![make::section(
            Some("Plants"),
            vec![
                make::opens("Homes and spots", "pl-home", HOMES),
                make::opens("Plants and care", "pl-water", CARE),
                make::opens("Sources and AI", "pl-sources", SOURCES),
            ],
        )],
        notifications: true,
        permissions: true,
        advanced: false,
        help_page: Some("https://github.com/plentysoftware/plenty-plants#help".into()),
        version: crate::VERSION.into(),
        home_assistant: true,
        widgets: vec![
            make::action(
                "Add the Today's care widget",
                None,
                "add_widget",
                None,
                false,
            ),
            make::action("Add the Quick Settings tile", None, "add_tile", None, false),
            make::note("Touch and hold the Plants icon for Identify, Diagnose and Today's care."),
        ],
        bottom_bar: true,
        // Plants' export takes a password; it doesn't carry the Plenty Connect details
        export: plenty_ui::settings::Export {
            password: true,
            connect: false,
        },
    }
}

/// The privacy round's pieces Plants turns on (Plenty Core's docs/PRIVACY-ROUND.md): Share privately and plain file
/// names for plant photos shared, and, as Plants goes online (the identifier, the weather, care sources), offline
/// mode, a proxy or Tor, and What this app sent.
pub fn pieces() -> plenty_ui::privacy::Pieces {
    plenty_ui::privacy::Pieces {
        share_privately: true,
        plain_names: true,
        offline: true,
        proxy: true,
        sent: true,
        ..Default::default()
    }
}

/// About's credits: the identifier, the online sources and every crate.
pub fn credits() -> Vec<String> {
    [
        "Iris plant identifier (Iris 9) by Bruno Paiva, huggingface.co/brunopaiva15/iris (CC BY 4.0), converted to ONNX for this app",
        "Pl@ntNet (my.plantnet.org), when you turn it on",
        "Weather by Open-Meteo.com (CC BY 4.0), when you turn it on",
        "Wikipedia summaries (CC BY-SA 4.0), when you turn them on",
        "GBIF species names (CC BY 4.0), when you turn them on",
        "iNaturalist (a link)",
        "ASPCA toxic and non-toxic plant list (a link)",
        "Biosecurity Queensland (a link)",
        "Slint (GPL-3.0)",
        "rten, by Robert Knight (MIT or Apache-2.0)",
        "pdf-writer (MIT or Apache-2.0)",
        "image (MIT or Apache-2.0)",
        "qrcode (MIT or Apache-2.0)",
        "jiff (MIT or Unlicense)",
        "serde_json (MIT or Apache-2.0)",
        "zip (MIT)",
        "flate2 (MIT or Apache-2.0)",
        "sha2 (MIT or Apache-2.0)",
        "base64 (MIT or Apache-2.0)",
        "ureq and rustls (MIT or Apache-2.0)",
        "zxing-android-embedded (Apache-2.0)",
    ]
    .iter()
    .map(|s| (*s).to_string())
    .collect()
}

/// What Android allows now.
#[derive(Debug, Clone, Copy, Default)]
pub struct Allowed {
    /// Notifications.
    pub notifications: bool,
    /// The camera.
    pub camera: bool,
}

fn time_words(m: i32) -> String {
    let h = m / 60;
    let ampm = if h < 12 { "am" } else { "pm" };
    let h12 = if h % 12 == 0 { 12 } else { h % 12 };
    format!("{h12} {ampm}")
}

fn care_page(k: &Kept, metric: bool, fahrenheit: bool) -> Page {
    let s = k.care_settings();
    let mut schedule = vec![
        make::toggle(
            "Follow the seasons",
            Some("Waters less in the cool season (the dry season in the tropics) and stops feeding outside the growing season. Each home's climate decides when that is."),
            "seasons",
            s.seasons,
            None,
        ),
        make::toggle(
            "Follow the weather",
            Some("Outdoor plants skip a watering when enough rain fell yesterday or is due today, and are watered a day early on a hot day. Needs the weather turned on in Sources and AI."),
            "weather_care",
            s.weather,
            None,
        ),
    ];
    if s.weather {
        schedule.push(make::choice(
            "Rain that counts as a watering",
            Some("Rain fallen yesterday or due today."),
            "rain_skip_mm",
            RAIN_CHOICES
                .iter()
                .map(|mm| {
                    (
                        Value::Int(i64::from(*mm)),
                        plants::units::rain(f64::from(*mm), metric),
                    )
                })
                .collect(),
            Value::Int(i64::from(s.rain_skip_mm)),
        ));
        schedule.push(make::choice(
            "A hot day",
            Some("From this temperature, outdoor plants are watered a day early."),
            "hot_day",
            HOT_CHOICES
                .iter()
                .map(|c| {
                    (
                        Value::Int(i64::from(*c)),
                        format!("{}°", plants::units::deg(f64::from(*c), fahrenheit)),
                    )
                })
                .collect(),
            Value::Int(i64::from(s.hot_day)),
        ));
    }
    let household: Vec<String> = k
        .setting("household")
        .and_then(|v| v.as_array().cloned())
        .unwrap_or_default()
        .iter()
        .filter_map(|x| x.as_str().map(str::to_string))
        .collect();
    let has = |w: &str| household.iter().any(|x| x == w);
    let who = vec![
        make::toggle("Dogs", None, "household_dog", has("dog"), None),
        make::toggle("Cats", None, "household_cat", has("cat"), None),
        make::toggle(
            "Young kids",
            None,
            "household_kids",
            has("kids"),
            Some("Used for pet and kid safety warnings"),
        ),
    ];
    let name = k.words("my_name");
    let house = vec![
        make::choice(
            "Who sees new plants",
            Some("New homes and plants go to everyone in your Plenty Connect household, or stay just yours. You can change each one with Share with someone."),
            "who_sees",
            vec![
                (Value::Text("household".into()), "The household".into()),
                (Value::Text("private".into()), "Just me".into()),
            ],
            Value::Text(if k.words("who_sees") == "private" { "private".into() } else { "household".into() }),
        ),
        make::action(
            "Your name in the journal",
            Some("Shown beside what you do in a shared plant's journal (\"Watered by Sarah\"). Your Plenty Connect name is used when you've joined."),
            "my_name",
            Some(if name.is_empty() { "Not set" } else { &name }),
            false,
        ),
    ];
    let sort = k.words("sort");
    let screens = vec![make::choice(
        "Sort plants by",
        None,
        "sort",
        vec![
            (Value::Text("care".into()), "Needs care first".into()),
            (Value::Text("name".into()), "Name".into()),
            (Value::Text("recent".into()), "Recently added".into()),
        ],
        Value::Text(if sort.is_empty() { "care".into() } else { sort }),
    )];
    make::page(
        CARE,
        "Plants and care",
        "How the care schedule follows the seasons and the weather, and who lives with your plants",
        vec![
            make::section(Some("The schedule"), schedule),
            make::section(Some("Who lives here"), who),
            make::section(Some("Household"), house),
            make::section(Some("Screens"), screens),
        ],
    )
}

fn sources_page(k: &Kept, phone: &dyn Phone) -> Page {
    let areas: Vec<Row> = sources::areas()
        .iter()
        .map(|a| Row::Page {
            title: sources::area_name(a).into(),
            icon: match *a {
                "identify" => "pl-identify",
                "diagnose" => "pl-diagnose",
                "info" => "pl-note",
                "safety" => "pl-shield",
                _ => "pl-weather",
            },
            page: format!("{AREA}{a}"),
            summary: Some(sources::on_count(k, phone, a)),
        })
        .collect();
    let ai = sources::ai(k, phone);
    make::page(
        SOURCES,
        "Sources and AI",
        "Where Plants gets its answers. The ones on this phone are on; every online one starts off.",
        vec![
            make::section(Some("Areas"), areas),
            make::section(
                Some("AI"),
                vec![Row::Page {
                    title: "AI write-ups".into(),
                    icon: "pl-ai",
                    page: AI.into(),
                    summary: Some(if ai.on { "On".into() } else { "Off".into() }),
                }],
            ),
            make::section(
                None,
                vec![make::note("Only what a source needs is sent, and only when you use it: photos to identify, a home's position for its weather, a plant's name for its summary.")],
            ),
        ],
    )
}

/// The switch keys of the built-in sources (`on_<id>`).
pub const BUILT_IN_KEYS: [(&str, &str); 13] = [
    (ids::ID_PHONE, "on_id-phone"),
    (ids::ID_SERVER, "on_id-server"),
    (ids::ID_PLANTNET, "on_id-plantnet"),
    (ids::ID_INAT, "on_id-inat"),
    (ids::DX_CHECKER, "on_dx-checker"),
    (ids::DX_PLANTNET, "on_dx-plantnet"),
    (ids::INFO_LIBRARY, "on_info-library"),
    (ids::INFO_WIKIPEDIA, "on_info-wikipedia"),
    (ids::INFO_GBIF, "on_info-gbif"),
    (ids::SAFETY_LIST, "on_safety-list"),
    (ids::SAFETY_ASPCA, "on_safety-aspca"),
    (ids::SAFETY_WEEDS, "on_safety-weeds"),
    (ids::WEATHER_OPENMETEO, "on_weather-openmeteo"),
];

/// The rows for sources people added (switch keys by place in the area's list).
pub const ADDED_KEYS: [&str; 12] = [
    "added_0", "added_1", "added_2", "added_3", "added_4", "added_5", "added_6", "added_7",
    "added_8", "added_9", "added_10", "added_11",
];

fn area_page(k: &Kept, phone: &dyn Phone, area: &str) -> Page {
    let list = sources::in_area(k, phone, area);
    let mut in_order = Vec::new();
    let mut added_i = 0;
    for s in &list {
        let key = if s.built_in {
            BUILT_IN_KEYS
                .iter()
                .find(|(id, _)| *id == s.id)
                .map(|x| x.1)
        } else {
            let k2 = ADDED_KEYS.get(added_i).copied();
            added_i += 1;
            k2
        };
        if let Some(key) = key {
            in_order.push(make::toggle(
                &s.name,
                Some(&s.about),
                key,
                sources::is_on(k, &s.id),
                None,
            ));
        }
    }
    let mut sections = vec![make::section(Some("In order"), in_order)];
    sections.push(make::section(
        None,
        vec![
            make::action("Add a source", None, "src_add", None, false),
            make::action("Change the order", None, "src_order", None, false),
        ],
    ));
    if area == "identify" || area == "diagnose" {
        let key = sources::plantnet_key(phone);
        sections.push(make::section(
            Some("Pl@ntNet key"),
            vec![
                make::action("Pl@ntNet key", Some("Pl@ntNet is free for up to 500 identifications a day with your own key. The key stays on this phone."), "plantnet_key", Some(if key.is_empty() { "Not set" } else { "Set" }), false),
                make::action("Get a free key", None, "plantnet_get", None, false),
            ],
        ));
    }
    let mine: Vec<Row> = list
        .iter()
        .filter(|s| !s.built_in)
        .zip([
            "src_mine_0",
            "src_mine_1",
            "src_mine_2",
            "src_mine_3",
            "src_mine_4",
            "src_mine_5",
        ])
        .map(|(s, id)| make::action(&s.name, Some(&s.url), id, Some("Change it"), false))
        .collect();
    if !mine.is_empty() {
        sections.push(make::section(Some("Sources you added"), mine));
    }
    make::page(
        &format!("{AREA}{area}"),
        sources::area_name(area),
        sources::area_line(area),
        sections,
    )
}

fn ai_page(k: &Kept, phone: &dyn Phone) -> Page {
    let a = sources::ai(k, phone);
    let kind = if a.kind == "openai"
        && !a.url.is_empty()
        && plenty_sync::net::parse_url(&a.url).is_some_and(|u| plenty_sync::net::is_local(&u.host))
    {
        "A model on your computer or server"
    } else {
        sources::ai_kind_name(&a.kind)
    };
    let mut setup = vec![make::action("Which AI", None, "ai_kind", Some(kind), false)];
    if a.kind != "server" && !a.kind.is_empty() {
        setup.push(make::action(
            "Address",
            None,
            "ai_url",
            Some(if a.url.is_empty() {
                "Its usual one"
            } else {
                &a.url
            }),
            false,
        ));
        setup.push(make::action(
            "API key",
            Some("Kept on this phone only."),
            "ai_key",
            Some(if a.key.is_empty() { "Not set" } else { "Set" }),
            false,
        ));
        setup.push(make::action(
            "Model",
            None,
            "ai_model",
            Some(if a.model.is_empty() {
                "Not set"
            } else {
                &a.model
            }),
            false,
        ));
    }
    if !a.kind.is_empty() {
        setup.push(make::action("Test it", None, "ai_test", None, false));
        setup.push(make::action(
            "Forget this set-up",
            None,
            "ai_forget",
            None,
            true,
        ));
    }
    make::page(
        AI,
        "AI write-ups",
        "A short write-up of a diagnosis from an AI you choose. Off to start with.",
        vec![
            make::section(None, vec![make::toggle("AI write-ups", None, "ai_on", a.on, None)]),
            make::section(Some("Set up"), setup),
            make::section(None, vec![make::note("Only the facts of a diagnosis and one photo are sent, and only when you diagnose with write-ups on.")]),
        ],
    )
}

fn notifications(k: &Kept, a: Allowed) -> Page {
    let mut rows = Vec::new();
    if !a.notifications {
        rows.push(make::action(
            plenty_ui::words::word("plenty_core_allow_notifications"),
            Some("For the daily care reminder."),
            "notifications",
            None,
            false,
        ));
    }
    let on = k.flag("remind");
    rows.push(make::toggle(
        "Daily reminder",
        None,
        "remind",
        on,
        Some("What needs watering and care today"),
    ));
    if on {
        rows.push(make::choice(
            "Time",
            None,
            "remind_at",
            REMIND_TIMES
                .iter()
                .map(|m| (Value::Int(i64::from(*m)), time_words(*m)))
                .collect(),
            Value::Int(k.number("remind_at", 420)),
        ));
    }
    let away = k.number("away_until", 0);
    rows.push(make::action(
        "Away mode",
        None,
        "away",
        Some(if away > 0 { "On" } else { "Off" }),
        false,
    ));
    rows.push(make::action(
        "Show today's reminder now",
        None,
        "remind_now",
        None,
        false,
    ));
    let mut page =
        plenty_ui::settings::notifications(vec![make::section(Some("Care reminders"), rows)], true);
    page.description = "The daily care reminder, and Away mode".into();
    page
}

/// Plants' own page, or None for Plenty Core's.
pub fn page(
    k: &Kept,
    phone: &dyn Phone,
    id: &str,
    a: Allowed,
    metric: bool,
    fahrenheit: bool,
) -> Option<Page> {
    match id {
        CARE => Some(care_page(k, metric, fahrenheit)),
        SOURCES => Some(sources_page(k, phone)),
        AI => Some(ai_page(k, phone)),
        HOMES => Some(make::page(id, "", "", Vec::new())),
        _ if id.starts_with(AREA) => Some(area_page(k, phone, id.trim_start_matches(AREA))),
        plenty_ui::settings::ids::NOTIFICATIONS => Some(notifications(k, a)),
        plenty_ui::settings::ids::PERMISSIONS => Some(plenty_ui::settings::permissions_grouped(
            &[NeedGroup {
                label: "Plants".into(),
                needs: vec![
                    Need {
                        id: "notifications",
                        title: plenty_ui::words::word("plenty_perm_notifications").to_string(),
                        why: "For the daily care reminder.".into(),
                        allowed: a.notifications,
                    },
                    Need {
                        id: "camera",
                        title: plenty_ui::words::word("plenty_perm_camera").to_string(),
                        why: "To scan a pot label or a Transfer code. Photos go through your camera app.".into(),
                        allowed: a.camera,
                    },
                ],
            }],
            Some("Plants never asks for your location, contacts, microphone or files.".into()),
        )),
        _ => None,
    }
}

/// A setting changed on one of Plants' pages. Whether it was Plants'.
pub fn set(k: &mut Kept, _phone: &dyn Phone, key: &str, v: &Value) -> Result<bool, Problem> {
    if let Some(who) = key.strip_prefix("household_") {
        let mut list: Vec<String> = k
            .setting("household")
            .and_then(|v| v.as_array().cloned())
            .unwrap_or_default()
            .iter()
            .filter_map(|x| x.as_str().map(str::to_string))
            .collect();
        list.retain(|x| x != who);
        if matches!(v, Value::Bool(true)) {
            list.push(who.to_string());
        }
        k.set("household", json!(list))?;
        return Ok(true);
    }
    if let Some((id, _)) = BUILT_IN_KEYS.iter().find(|(_, k2)| *k2 == key) {
        sources::set_on(k, id, matches!(v, Value::Bool(true)))?;
        return Ok(true);
    }
    match (key, v) {
        ("seasons" | "weather_care" | "remind" | "ai_on", Value::Bool(b)) => {
            k.set(key, json!(b))?;
            Ok(true)
        }
        ("rain_skip_mm" | "hot_day" | "remind_at", Value::Int(i)) => {
            k.set(key, json!(i))?;
            Ok(true)
        }
        ("who_sees" | "sort", Value::Text(t)) => {
            k.set(key, json!(t))?;
            Ok(true)
        }
        _ => Ok(false),
    }
}

/// A source added by the person switched (by its row's key, `added_<n>`, in its area).
pub fn set_added(
    k: &mut Kept,
    phone: &dyn Phone,
    area: &str,
    key: &str,
    on: bool,
) -> Result<bool, Problem> {
    let Some(i) = ADDED_KEYS.iter().position(|x| *x == key) else {
        return Ok(false);
    };
    let mine: Vec<sources::Source> = sources::in_area(k, phone, area)
        .into_iter()
        .filter(|s| !s.built_in)
        .collect();
    if let Some(s) = mine.get(i) {
        sources::set_on(k, &s.id, on)?;
        return Ok(true);
    }
    Ok(false)
}

/// Your data's own formats.
pub fn your_data() -> Vec<Section> {
    vec![make::section(
        Some("Plants' own formats"),
        vec![
            make::chooser_row("Everything as a .zip", "Homes, plants, journals, progress and photos. Plants (and 0.20.4) can bring it back in.", "export", "export_zip"),
            make::chooser_row("Bring in a .zip", "Adds the homes and plants it has that aren't here", "import", "import_zip"),
            make::chooser_row("Plants as CSV", "One row a plant, for a spreadsheet", "export", "export_plants_csv"),
            make::chooser_row("Care journal as CSV", "One row an entry, for a spreadsheet", "export", "export_journal_csv"),
        ],
    )]
}

/// Privacy and security's Going online: a row per area with how many online sources are on, opening its page.
pub fn online(k: &Kept, phone: &dyn Phone) -> Vec<Row> {
    sources::areas()
        .iter()
        .map(|a| {
            let n = sources::online_on(k, phone, a);
            Row::Page {
                title: sources::area_name(a).into(),
                icon: "globe",
                page: format!("{AREA}{a}"),
                summary: Some(if n == 0 {
                    "Nothing online".into()
                } else {
                    format!("{n} online")
                }),
            }
        })
        .collect()
}

/// What this app sends to Plenty Connect.
pub fn kinds(k: &Kept) -> Vec<(String, String, bool)> {
    vec![
        (
            "homes".into(),
            "Homes and spots".into(),
            k.state.own.send_homes,
        ),
        (
            "plants".into(),
            "Plants and their care".into(),
            k.state.own.send_plants,
        ),
        (
            "settings".into(),
            "Plants' settings".into(),
            k.state.own.send_settings,
        ),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fake::Fake;

    #[test]
    fn the_main_page_and_plants_pages() {
        let main = plenty_ui::settings::main(&app());
        let titles: Vec<String> = main
            .sections
            .iter()
            .flat_map(|s| s.rows.iter().map(|r| r.title().to_string()))
            .collect();
        let at = |t: &str| titles.iter().position(|x| x == t).unwrap_or(usize::MAX);
        assert!(at("Homes and spots") < at("Notifications"));
        assert!(at("Help") < at("About"));
        let t = tempfile::tempdir().unwrap();
        let f = Fake::new(t.path().to_path_buf());
        let mut k = Kept::open(&f).unwrap();
        let p = page(&k, &f, CARE, Allowed::default(), true, false).unwrap();
        assert_eq!(p.sections.len(), 4);
        assert!(set(&mut k, &f, "household_cat", &Value::Bool(true)).unwrap());
        assert_eq!(k.setting("household"), Some(json!(["cat"])));
        assert!(set(&mut k, &f, "on_weather-openmeteo", &Value::Bool(true)).unwrap());
        assert!(sources::weather_on(&k, &f));
        let area = page(&k, &f, "pl_src_identify", Allowed::default(), true, false).unwrap();
        assert_eq!(area.title, "Identify");
        assert_eq!(online(&k, &f)[4].title(), "Weather");
    }
}
