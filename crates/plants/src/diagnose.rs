//! Diagnose (0.20.4's `Diagnose.kt`, handover §8): the symptom checker on the phone weighs what someone noticed
//! against the plant's care, its spot, its watering and the home's weather, and ranks the causes Likely, Possible,
//! Normal and Rule out, so a guess never reads as a certainty. The causes, weights, words and fixes (natural first)
//! are 0.20.4's exactly. Pl@ntNet's disease check and Plant.id's health check add what they see in the close-ups
//! (read here, asked by the app). The report's four summaries: Looks healthy, Worth keeping an eye on, A bit
//! stressed, Needs attention.

use std::collections::BTreeSet;

use serde_json::{json, Value};

use crate::json::{self, Obj};
use crate::library::Entry;
use crate::model::{Light, Plant, Task};
use crate::units;
use crate::weather::Recent;

/// How sure the checker is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Verdict {
    /// Likely.
    Likely,
    /// Possible.
    Possible,
    /// Normal (nothing wrong).
    Normal,
    /// Ruled out.
    RuleOut,
}

impl Verdict {
    /// The name kept in a scan (0.20.4's enum names).
    pub fn key(self) -> &'static str {
        match self {
            Verdict::Likely => "LIKELY",
            Verdict::Possible => "POSSIBLE",
            Verdict::Normal => "NORMAL",
            Verdict::RuleOut => "RULE_OUT",
        }
    }

    /// From a kept name (Possible for anything else, as 0.20.4).
    pub fn of(key: &str) -> Verdict {
        match key {
            "LIKELY" => Verdict::Likely,
            "NORMAL" => Verdict::Normal,
            "RULE_OUT" => Verdict::RuleOut,
            _ => Verdict::Possible,
        }
    }

    /// Its word on screen.
    pub fn word(self) -> &'static str {
        match self {
            Verdict::Likely => "Likely",
            Verdict::Possible => "Possible",
            Verdict::Normal => "Normal",
            Verdict::RuleOut => "Rule out",
        }
    }
}

/// One cause.
#[derive(Debug, Clone, PartialEq)]
pub struct Cause {
    /// Its id (`overwater`, `pn-…`).
    pub id: String,
    /// Its title.
    pub title: String,
    /// How sure.
    pub verdict: Verdict,
    /// Why.
    pub why: String,
    /// What to do, natural fixes first.
    pub steps: Vec<String>,
    /// The stronger fix, if the first ones don't work.
    pub if_needed: String,
    /// The online source that saw it ("" the checker).
    pub source: String,
    /// Serious enough to need attention.
    pub serious: bool,
}

impl Cause {
    fn new(id: &str, title: &str, verdict: Verdict, why: String, steps: &[&str]) -> Cause {
        Cause {
            id: id.into(),
            title: title.into(),
            verdict,
            why,
            steps: steps.iter().map(|s| s.to_string()).collect(),
            if_needed: String::new(),
            source: String::new(),
            serious: false,
        }
    }

    fn if_needed(mut self, s: &str) -> Cause {
        self.if_needed = s.into();
        self
    }

    fn serious(mut self, b: bool) -> Cause {
        self.serious = b;
        self
    }

    /// As kept in a scan (0.20.4's shape).
    pub fn to_json(&self) -> Obj {
        let v = json!({"id": self.id, "title": self.title, "verdict": self.verdict.key(), "why": self.why,
            "steps": self.steps, "ifNeeded": self.if_needed, "source": self.source, "serious": self.serious});
        v.as_object().cloned().unwrap_or_default()
    }

    /// From a kept scan.
    pub fn from_json(o: &Obj) -> Cause {
        Cause {
            id: json::text(o, "id"),
            title: json::text(o, "title"),
            verdict: Verdict::of(&json::text(o, "verdict")),
            why: json::text(o, "why"),
            steps: json::words(o, "steps"),
            if_needed: json::text(o, "ifNeeded"),
            source: json::text(o, "source"),
            serious: json::boolean(o, "serious"),
        }
    }
}

/// The symptoms people can pick, as (id, words), in 0.20.4's order.
pub const SYMPTOMS: [(&str, &str); 23] = [
    ("droop", "Drooping"),
    ("curl", "Curling leaves"),
    ("yellow", "Yellow leaves"),
    ("yellow_lower", "Lower leaves yellowing"),
    ("brown_tips", "Brown tips or edges"),
    ("brown_spots", "Brown spots"),
    ("black_spots", "Black spots"),
    ("crispy", "Crispy leaves"),
    ("pale", "Pale or faded"),
    ("leaf_drop", "Dropping leaves"),
    ("mushy", "Mushy stem or base"),
    ("smell", "Sour smell from the soil"),
    ("leggy", "Leggy, stretching"),
    ("slow", "Not growing"),
    ("bumps", "Bumps on stems"),
    ("sticky", "Sticky leaves"),
    ("white_fluff", "White fluff"),
    ("webbing", "Fine webbing"),
    ("bugs", "Bugs I can see"),
    ("gnats", "Little flies"),
    ("holes", "Holes in leaves"),
    ("white_powder", "White powder"),
    ("roots_out", "Roots out of the pot"),
];

/// Changes people can pick, as (id, words).
pub const CHANGES: [(&str, &str); 6] = [
    ("moved", "Moved it"),
    ("repotted", "Repotted it"),
    ("fertilised", "Fed it"),
    ("new_home", "Just brought it home"),
    ("holiday", "I was away"),
    ("cold_snap", "A cold snap"),
];

/// What someone told it (most filled in from the plant's history).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Answers {
    /// Symptom ids.
    pub symptoms: BTreeSet<String>,
    /// Change ids.
    pub changes: BTreeSet<String>,
    /// The light where it lives (a light key, "" unknown).
    pub light: String,
    /// How often it's watered, in days (0 don't know).
    pub water_days: i32,
    /// Outdoors.
    pub outdoors: bool,
    /// `yes`, `no` or "" (don't know).
    pub drains: String,
    /// A note.
    pub note: String,
}

/// How numbers are shown in the words.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Shown {
    /// Metric (cm), or inches.
    pub metric: bool,
    /// °F.
    pub fahrenheit: bool,
}

const DAY: i64 = 86_400_000;

fn verdict(n: i32) -> Option<Verdict> {
    if n >= 5 {
        Some(Verdict::Likely)
    } else if n >= 3 {
        Some(Verdict::Possible)
    } else {
        None
    }
}

fn score(parts: &[(bool, i32)]) -> i32 {
    parts.iter().filter(|p| p.0).map(|p| p.1).sum()
}

fn why(reasons: Vec<(bool, String)>, otherwise: &str) -> String {
    let s: Vec<String> = reasons.into_iter().filter(|r| r.0).map(|r| r.1).collect();
    if s.is_empty() {
        otherwise.into()
    } else {
        s.join(" ")
    }
}

fn light_rank(l: Light) -> usize {
    Light::ALL.iter().position(|x| *x == l).unwrap_or(1)
}

const REMOVE_LEAVES: &str = "Pick off the worst leaves and bin them (not the compost).";
const ISOLATE: &str = "Move it away from your other plants.";
const WATER_MORNING: &str = "Water in the morning, before the heat.";
const AIRFLOW: &str = "Give it more space and air around it.";
const NEEM_IF: &str =
    "If they keep coming back: neem oil or a horticultural oil, following the label.";
const CHECK_UNDERSIDE: &str =
    "Check under the leaves and along the stems with a magnifying glass to be sure.";

/// The symptom checker: ranked causes from the answers, the plant (and its library entry) and the recent weather.
pub fn check(
    plant: Option<&Plant>,
    entry: Option<&Entry>,
    a: &Answers,
    weather: Option<&Recent>,
    now: i64,
    shown: Shown,
) -> Vec<Cause> {
    let s = |k: &str| a.symptoms.contains(k);
    let ch = |k: &str| a.changes.contains(k);
    let need_key = plant
        .map(|p| p.light_need.as_str())
        .filter(|k| !k.is_empty())
        .or(entry.map(|e| e.light.as_str()))
        .unwrap_or("");
    let need = Light::of(need_key).unwrap_or(Light::Medium);
    let here = Light::of(&a.light);
    let recommended = plant
        .map(|p| p.every(Task::Water))
        .filter(|d| *d > 0)
        .or(entry.map(|e| e.water_warm))
        .unwrap_or(0);
    let water_more = recommended > 0 && a.water_days > 0 && a.water_days * 10 < recommended * 7;
    let water_less = recommended > 0 && a.water_days > 0 && a.water_days * 10 > recommended * 15;
    let recent_max = weather.map_or(0.0, |w| w.max);
    let hot = recent_max >= 33.0;
    let cold = weather.and_then(|w| w.min).unwrap_or(20.0) < 10.0 || ch("cold_snap");
    let last_feed = plant.map_or(0, |p| p.last(Task::Fertilise));
    let no_feed = plant.is_some() && (last_feed == 0 || now - last_feed > 90 * DAY);
    let name = plant.map_or("this plant", |p| p.name.as_str());
    let deg = |c: f64| units::deg(c, shown.fahrenheit);
    let drains_no = a.drains == "no";

    let mut out: Vec<Cause> = Vec::new();

    // too much water, root rot
    let n = score(&[
        (s("mushy"), 3),
        (s("smell"), 3),
        (s("yellow"), 2),
        (s("droop"), 1),
        (s("black_spots"), 1),
        (s("gnats"), 1),
        (water_more, 2),
        (drains_no, 2),
    ]);
    if let Some(v) = verdict(n) {
        let rot = s("mushy") || s("smell");
        out.push(
            Cause::new(
                "overwater",
                "Too much water (root rot)",
                v,
                why(
                    vec![
                        (
                            water_more,
                            format!(
                                "Watered every {} days, but it only wants about every {recommended}.",
                                a.water_days
                            ),
                        ),
                        (rot, "A mushy base or sour smell means the roots are rotting.".into()),
                        (drains_no, "Its pot doesn't drain, so water sits around the roots.".into()),
                        (
                            s("yellow") && !water_more,
                            "Yellowing with drooping often means the roots are staying too wet.".into(),
                        ),
                    ],
                    "Wet roots can't breathe, so the plant droops and yellows even though it has water.",
                ),
                &[
                    "Let the top half of the mix dry out before watering again.",
                    "Slide it out of the pot: cut off soft brown roots and repot in fresh, free-draining mix.",
                    "Use a pot with drainage holes and tip out the saucer after watering.",
                ],
            )
            .if_needed("If most roots are gone, take cuttings from healthy stems to start again.")
            .serious(rot),
        );
    }
    if water_less && !s("mushy") && s("droop") {
        out.push(Cause::new(
            "overwater-no",
            "Too much water (root rot)",
            Verdict::RuleOut,
            format!(
                "Watered every {} days, which is less than it wants, so too much water is unlikely.",
                a.water_days
            ),
            &[],
        ));
    }

    // too little water
    let n = score(&[
        (s("droop"), 2),
        (s("crispy"), 2),
        (s("curl"), 1),
        (s("brown_tips"), 1),
        (s("leaf_drop"), 1),
        (water_less, 2),
        (hot && a.outdoors, 1),
        (ch("holiday"), 2),
    ]);
    if let Some(v) = verdict(n) {
        out.push(Cause::new(
            "underwater",
            "Too little water",
            v,
            why(
                vec![
                    (
                        water_less,
                        format!(
                            "Watered every {} days, but it wants about every {recommended}.",
                            a.water_days
                        ),
                    ),
                    (ch("holiday"), "You were away, so it may have dried right out.".into()),
                    (
                        hot && a.outdoors,
                        format!(
                            "It's been up to {}° outside, which dries pots out fast.",
                            deg(recent_max)
                        ),
                    ),
                ],
                "Drooping with crispy or curling leaves is the classic sign of thirst.",
            ),
            &[
                "Give it a good soak: water until it runs out the bottom, or sit the pot in water for 20 minutes.",
                WATER_MORNING,
                "Outside, mulch the soil to hold the water in.",
            ],
        ));
    }

    // heat and sun
    let too_bright = here.is_some_and(|h| light_rank(h) > light_rank(need));
    let n = score(&[
        (s("curl"), 2),
        (s("crispy"), 1),
        (s("droop"), 1),
        (s("pale"), 1),
        (hot, 2),
        (a.outdoors && too_bright, 2),
        (too_bright && !a.outdoors, 1),
    ]);
    if let Some(v) = verdict(n) {
        out.push(Cause::new(
            "heat",
            "Heat or sunburn",
            v,
            why(
                vec![
                    (hot, format!("It's been up to {}°.", deg(recent_max))),
                    (too_bright, "Its spot is brighter than it likes.".into()),
                    (
                        s("curl"),
                        "Leaves curl to save water in heat and strong light.".into(),
                    ),
                ],
                "Heat and strong light scorch and curl leaves.",
            ),
            &[
                "Move it out of the afternoon sun, or give it shade cloth on hot days.",
                WATER_MORNING,
                "Don't feed it during a heatwave.",
            ],
        ));
    }

    // not enough light
    let too_dark = here.is_some_and(|h| light_rank(h) < light_rank(need));
    let n = score(&[
        (s("leggy"), 3),
        (s("pale"), 1),
        (s("slow"), 1),
        (s("leaf_drop"), 1),
        (too_dark, 2),
    ]);
    if let Some(v) = verdict(n) {
        out.push(Cause::new(
            "lowlight",
            "Not enough light",
            v,
            why(
                vec![
                    (too_dark, "Its spot is darker than it likes.".into()),
                    (
                        s("leggy"),
                        "Long gaps between leaves mean it's stretching for light.".into(),
                    ),
                ],
                "Without enough light it grows slowly, pale and leggy.",
            ),
            &[
                "Move it closer to a window, or to a brighter spot.",
                "Use the light meter to find a spot that suits it.",
                "Trim leggy stems back to encourage bushier growth (and root the cuttings).",
            ],
        ));
    }

    // cold
    let n = score(&[
        (cold, 3),
        (s("black_spots"), 1),
        (s("droop"), 1),
        (s("leaf_drop"), 1),
        (s("mushy"), 1),
    ]);
    if let Some(v) = verdict(n) {
        out.push(Cause::new(
            "cold",
            "Cold damage",
            v,
            format!(
                "Cold nights below about {}° damage tropical plants: dark, soft patches and dropped leaves.",
                deg(10.0)
            ),
            &[
                "Move it somewhere warmer and away from cold windows and doors.",
                "Water less while it's cold.",
                "Wait for new growth before cutting off damaged parts; they protect the plant meanwhile.",
            ],
        ));
    }

    // dry air
    let misty = entry.is_some_and(|e| e.mist > 0);
    let n = score(&[
        (s("brown_tips"), 2),
        (s("crispy"), 1),
        (misty, 1),
        (!a.outdoors && s("curl"), 1),
    ]);
    if let Some(v) = verdict(n) {
        let w = if misty {
            format!(
                "{} likes humid air, and brown tips are the first sign it's too dry.",
                entry.map_or(name, |e| e.name.as_str())
            )
        } else {
            "Aircon and heaters dry the air, browning leaf tips.".into()
        };
        out.push(Cause::new(
            "dryair",
            "Dry air",
            v,
            w,
            &[
                "Group plants together to raise the humidity around them.",
                "Stand the pot on a tray of wet pebbles.",
                "Use rainwater or water left standing overnight if your tap water is hard.",
            ],
        ));
    }

    // hungry
    let n = score(&[
        (s("pale"), 2),
        (s("yellow"), 1),
        (s("slow"), 1),
        (no_feed, 1),
        (s("yellow_lower"), 1),
    ]);
    if let Some(v) = verdict(n) {
        out.push(Cause::new(
            "hungry",
            "Hungry (needs feeding)",
            v,
            if no_feed {
                "It hasn't been fed for over three months.".into()
            } else {
                "Pale new growth and yellowing older leaves can mean it's run out of food.".into()
            },
            &[
                "Feed with a half-strength liquid fertiliser every few weeks in the growing season.",
                "Worm tea or seaweed solution is a gentle, natural feed.",
                "Old mix runs out of food: repot in fresh mix in spring.",
            ],
        ));
    }

    // too much fertiliser
    let n = score(&[
        (ch("fertilised"), 3),
        (s("brown_tips"), 1),
        (s("crispy"), 1),
        (s("droop"), 1),
    ]);
    if let Some(v) = verdict(n) {
        out.push(Cause::new(
            "burn",
            "Too much fertiliser",
            v,
            "Fertiliser salts build up and burn the roots, browning tips and edges.".into(),
            &[
                "Flush the pot: run plenty of water through it to wash out the salts.",
                "Stop feeding for a month or two.",
            ],
        ));
    }

    // moved, repotted
    let moved = ch("moved") || ch("repotted") || ch("new_home");
    let n = score(&[
        (moved, 3),
        (s("leaf_drop"), 2),
        (s("droop"), 1),
        (s("yellow"), 1),
    ]);
    if let Some(v) = verdict(n) {
        out.push(Cause::new(
            "shock",
            "Settling in after a change",
            v,
            "Plants often drop a few leaves after a move or repot while they adjust.".into(),
            &[
                "Leave it be in its new spot: moving it again sets it back.",
                "Don't feed it for a month while it settles.",
            ],
        ));
    }

    // sap suckers
    let n = score(&[
        (s("sticky"), 3),
        (s("white_fluff"), 3),
        (s("bugs"), 2),
        (s("bumps"), 1),
        (s("curl"), 1),
    ]);
    if let Some(v) = verdict(n) {
        out.push(
            Cause::new(
                "sapsuckers",
                "Sap-sucking pests (mealybugs, scale, aphids)",
                v,
                why(
                    vec![
                        (s("white_fluff"), "White cottony fluff is usually mealybugs.".into()),
                        (s("sticky"), "Sticky leaves come from sap-sucking pests.".into()),
                    ],
                    "Small insects on stems and under leaves feed on the sap.",
                ),
                &[
                    ISOLATE,
                    "Wipe pests off with a cotton bud dipped in methylated spirits (rubbing alcohol).",
                    "Spray with soapy water (a teaspoon of pure soap in a litre of water) every 5–7 days for three weeks.",
                ],
            )
            .if_needed(NEEM_IF)
            .serious(true),
        );
    }

    // spider mites
    let n = score(&[
        (s("webbing"), 4),
        (s("pale"), 1),
        (s("crispy"), 1),
        (hot && !a.outdoors, 1),
    ]);
    if let Some(v) = verdict(n) {
        out.push(
            Cause::new(
                "mites",
                "Spider mites",
                v,
                "Fine webbing and speckled leaves are spider mites, worst in hot, dry air.".into(),
                &[
                    ISOLATE,
                    "Rinse the leaves well in the shower, especially underneath.",
                    "Raise the humidity: mites hate moist air.",
                ],
            )
            .if_needed(NEEM_IF)
            .serious(true),
        );
    }

    // fungus gnats
    let n = score(&[(s("gnats"), 4), (water_more, 1)]);
    if let Some(v) = verdict(n) {
        out.push(Cause::new(
            "gnats",
            "Fungus gnats",
            v,
            "Fungus gnats breed in damp potting mix. The adults are harmless; their larvae nibble roots.".into(),
            &[
                if shown.metric {
                    "Let the top 3–5 cm of the mix dry out between waterings."
                } else {
                    "Let the top 1–2 inches of the mix dry out between waterings."
                },
                "Yellow sticky traps catch the adults.",
                "Water from the bottom for a while so the top stays dry.",
            ],
        ));
    }

    // leaf spots
    let wet = weather.map_or(0.0, |w| w.rain) > 20.0;
    let n = score(&[
        (s("brown_spots"), 3),
        (s("black_spots"), 2),
        (wet && a.outdoors, 1),
        (s("yellow"), 1),
    ]);
    if let Some(v) = verdict(n) {
        out.push(
            Cause::new(
                "leafspot",
                "Leaf spot (fungus or bacteria)",
                v,
                if wet && a.outdoors {
                    "A wet spell makes leaf spots spread on outdoor plants.".into()
                } else {
                    "Spots with yellow edges are usually a fungus or bacteria, spread by water on the leaves.".into()
                },
                &[REMOVE_LEAVES, "Water the soil, not the leaves.", AIRFLOW],
            )
            .if_needed("If it keeps spreading: a copper-based fungicide, following the label."),
        );
    }

    // powdery mildew
    if s("white_powder") {
        out.push(Cause::new(
            "mildew",
            "Powdery mildew",
            Verdict::Likely,
            "White powder on the leaves is powdery mildew, a fungus that likes still air.".into(),
            &[
                REMOVE_LEAVES,
                "Spray weekly with 1 part milk to 9 parts water.",
                AIRFLOW,
            ],
        ));
    }

    // chewing pests
    if s("holes") {
        out.push(
            Cause::new(
                "chewers",
                "Chewing pests (caterpillars, snails)",
                if s("bugs") {
                    Verdict::Likely
                } else {
                    Verdict::Possible
                },
                "Holes and ragged edges are chewing pests, often at night.".into(),
                &[
                    "Check with a torch after dark: snails, slugs and caterpillars feed at night.",
                    "Pick them off by hand.",
                ],
            )
            .if_needed(
                "For caterpillars that keep coming: Bt (Bacillus thuringiensis) spray only affects caterpillars.",
            ),
        );
    }

    // root bound
    let n = score(&[(s("roots_out"), 3), (s("slow"), 1), (s("droop"), 1)]);
    if let Some(v) = verdict(n) {
        out.push(Cause::new(
            "rootbound",
            "Root-bound",
            v,
            "Roots out of the pot mean it's filled the pot and runs short of water and food."
                .into(),
            &[
                "Repot into a pot one size bigger, in spring or the growing season.",
                "Gently tease out circling roots before repotting.",
            ],
        ));
    }

    // what's normal
    if s("yellow_lower") && !s("yellow") && !s("mushy") {
        out.push(Cause::new(
            "aging",
            "Old leaves dying off (normal)",
            Verdict::Normal,
            "Plants let their oldest, lowest leaves go as they grow. Nothing to worry about if the new growth looks good.".into(),
            &["Pull off the yellow leaves once they come away easily."],
        ));
    }
    if s("bumps") {
        let sap = s("sticky") || s("white_fluff") || s("bugs");
        out.push(Cause::new(
            "aerial",
            "Aerial roots (normal)",
            if sap {
                Verdict::Possible
            } else {
                Verdict::Normal
            },
            "Bumps or roots along the stem are often aerial roots, which climbing plants grow naturally.".into(),
            &[CHECK_UNDERSIDE],
        ));
        if !sap {
            out.push(Cause::new(
                "pests-no",
                "Sap-sucking pests (mealybugs, scale, aphids)",
                Verdict::RuleOut,
                "Bumps without stickiness, fluff or bugs are rarely pests.".into(),
                &[CHECK_UNDERSIDE],
            ));
        }
    }
    // stable, as Kotlin's sortedBy
    out.sort_by_key(|c| c.verdict);
    out
}

/// The report's summary.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Status {
    /// Looks healthy.
    Healthy = 0,
    /// Worth keeping an eye on.
    Watch = 1,
    /// A bit stressed.
    Stressed = 2,
    /// Needs attention.
    Attention = 3,
}

impl Status {
    fn of(n: i64) -> Status {
        match n {
            1 => Status::Watch,
            2 => Status::Stressed,
            3 => Status::Attention,
            _ => Status::Healthy,
        }
    }
}

/// The whole diagnosis.
#[derive(Debug, Clone, PartialEq)]
pub struct Report {
    /// The summary.
    pub status: Status,
    /// Its words ("A bit stressed: too little water").
    pub headline: String,
    /// The causes, Likely first.
    pub causes: Vec<Cause>,
    /// The sources that answered.
    pub sources: Vec<String>,
    /// Sources that couldn't ("Pl@ntNet: no connection").
    pub problems: Vec<String>,
}

/// The report from every source's causes, as 0.20.4 summed them up.
pub fn report(mut causes: Vec<Cause>, sources: Vec<String>, problems: Vec<String>) -> Report {
    causes.sort_by_key(|c| c.verdict);
    let likely: Vec<&Cause> = causes
        .iter()
        .filter(|c| c.verdict == Verdict::Likely)
        .collect();
    let status = if likely.iter().any(|c| c.serious) {
        Status::Attention
    } else if !likely.is_empty() {
        Status::Stressed
    } else if causes.iter().any(|c| c.verdict == Verdict::Possible) {
        Status::Watch
    } else {
        Status::Healthy
    };
    let first = likely
        .first()
        .map(|c| c.title.to_lowercase())
        .unwrap_or_default();
    let headline = match status {
        Status::Attention => format!("Needs attention: {first}"),
        Status::Stressed => format!("A bit stressed: {first}"),
        Status::Watch => "Worth keeping an eye on".into(),
        Status::Healthy => "Looks healthy".into(),
    };
    Report {
        status,
        headline,
        causes,
        sources,
        problems,
    }
}

impl Report {
    /// As kept in a scan.
    pub fn to_json(&self) -> Obj {
        let v = json!({"status": self.status as i64, "headline": self.headline,
            "causes": self.causes.iter().map(|c| Value::Object(c.to_json())).collect::<Vec<_>>(),
            "sources": self.sources, "problems": self.problems});
        v.as_object().cloned().unwrap_or_default()
    }

    /// From a kept scan.
    pub fn from_json(o: &Obj) -> Report {
        Report {
            status: Status::of(json::long(o, "status")),
            headline: json::text(o, "headline"),
            causes: json::objects(o, "causes").map(Cause::from_json).collect(),
            sources: json::words(o, "sources"),
            problems: json::words(o, "problems"),
        }
    }

    /// The top cause that isn't normal or ruled out.
    pub fn top(&self) -> Option<&Cause> {
        self.causes
            .iter()
            .find(|c| matches!(c.verdict, Verdict::Likely | Verdict::Possible))
    }
}

/// "Nothing stands out" when the checker found nothing.
pub const NOTHING_FOUND: &str = "Nothing stands out from what you've told it. Keep an eye on it, and try again with close-up photos if it changes.";
/// Diagnose needs something to go on.
pub const NEED_SOMETHING: &str = "Add a photo or pick what you've noticed first";

fn online_verdict(score: f64) -> Option<Verdict> {
    if score >= 0.5 {
        Some(Verdict::Likely)
    } else if score >= 0.15 {
        Some(Verdict::Possible)
    } else {
        None
    }
}

fn seen_by(source: &str, score: f64) -> String {
    format!(
        "{source} found signs of this ({}% sure).",
        (score * 100.0) as i64
    )
}

/// Pl@ntNet's disease check's address.
pub fn plantnet_url(base: &str, key: &str) -> String {
    let base = if base.is_empty() {
        crate::identify::PLANTNET
    } else {
        base
    };
    let mut u = format!(
        "{}/v2/diseases/identify?lang=en",
        base.trim_end_matches('/')
    );
    if !key.is_empty() {
        u.push_str("&api-key=");
        u.push_str(&crate::identify::form_encode(key));
    }
    u
}

/// Pl@ntNet's disease answer: its best three at 15% or more.
pub fn read_plantnet(text: &str, source: &str) -> Vec<Cause> {
    let Some(o) = json::object(text) else {
        return Vec::new();
    };
    json::objects(&o, "results")
        .filter_map(|r| {
            let score = json::double_or(r, "score", 0.0);
            let v = online_verdict(score)?;
            let mut label = json::text(r, "label");
            if label.is_empty() {
                label = json::text(r, "description");
            }
            if label.is_empty() {
                label = json::text(r, "name");
            }
            let mut c = Cause::new(
                &format!("pn-{}", json::text(r, "name")),
                &label,
                v,
                seen_by(source, score),
                &[REMOVE_LEAVES, ISOLATE],
            );
            c.source = source.into();
            Some(c)
        })
        .take(3)
        .collect()
}

/// Plant.id's health check's address.
pub const PLANT_ID_HEALTH: &str =
    "https://plant.id/api/v3/health_assessment?details=treatment,description";

/// Plant.id's health answer: its best three at 15% or more, with its natural treatments.
pub fn read_plant_id(text: &str, source: &str) -> Vec<Cause> {
    let Some(o) = json::object(text) else {
        return Vec::new();
    };
    let list = json::obj(&o, "result")
        .and_then(|r| json::obj(r, "disease"))
        .map(|d| json::list(d, "suggestions"))
        .unwrap_or(&[]);
    list.iter()
        .enumerate()
        .filter_map(|(i, r)| {
            let r = r.as_object()?;
            let score = json::double_or(r, "probability", 0.0);
            let v = online_verdict(score)?;
            let steps: Vec<String> = json::obj(r, "details")
                .and_then(|d| json::obj(d, "treatment"))
                .map(|t| json::words(t, "biological"))
                .unwrap_or_default()
                .into_iter()
                .take(3)
                .collect();
            let name = json::text(r, "name");
            let mut title: String = name.chars().take(1).flat_map(char::to_uppercase).collect();
            title.extend(name.chars().skip(1));
            Some(Cause {
                id: format!("pid-{i}"),
                title,
                verdict: v,
                why: seen_by(source, score),
                steps,
                if_needed: String::new(),
                source: source.into(),
                serious: false,
            })
        })
        .take(3)
        .collect()
}

/// The AI write-up's question, from the facts (as 0.20.4 asked it).
pub fn ai_prompt(plant: Option<&Plant>, report: &Report, a: &Answers) -> String {
    let mut f = String::new();
    f.push_str(&format!(
        "Plant: {} ({})\n",
        plant.map_or("unknown", |p| p.name.as_str()),
        plant.map_or("", |p| p.scientific.as_str())
    ));
    f.push_str(&format!(
        "Lives: {}, light {}\n",
        if a.outdoors { "outdoors" } else { "indoors" },
        a.light
    ));
    if a.water_days > 0 {
        f.push_str(&format!("Watered every {} days\n", a.water_days));
    }
    f.push_str(&format!(
        "Noticed: {}\n",
        a.symptoms.iter().cloned().collect::<Vec<_>>().join(", ")
    ));
    if !a.note.trim().is_empty() {
        f.push_str(&format!("Owner says: {}\n", a.note));
    }
    f.push_str(&format!(
        "Checker found: {}\n",
        report
            .causes
            .iter()
            .map(|c| format!("{} {}", c.verdict.key().to_lowercase(), c.title))
            .collect::<Vec<_>>()
            .join("; ")
    ));
    format!("You are a careful gardener. In 4 to 6 short plain sentences, explain what is most likely going on with this plant and what to do first, natural fixes before products. Say clearly what is a guess. Don't invent facts. Facts:\n{f}")
}

/// Answers filled in from the plant: its spot's light and whether it's outdoors, and how often it's really been
/// watered (the average gap between its last waterings, or its schedule).
pub fn answers_for(plant: &Plant, light: &str, outdoors: bool) -> Answers {
    let mut waters: Vec<i64> = plant
        .log
        .iter()
        .filter(|e| e.kind == Task::Water.key())
        .map(|e| e.at)
        .collect();
    waters.sort_unstable();
    let gaps: Vec<i64> = waters
        .windows(2)
        .map(|w| w.get(1).copied().unwrap_or(0) - w.first().copied().unwrap_or(0))
        .collect();
    let recent: Vec<i64> = gaps.iter().rev().take(5).copied().collect();
    let water_days = if recent.is_empty() {
        plant.every(Task::Water)
    } else {
        let avg = recent.iter().sum::<i64>() as f64 / recent.len() as f64 / DAY as f64;
        (avg.round() as i32).max(1)
    };
    Answers {
        light: light.into(),
        water_days,
        outdoors,
        ..Answers::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::library::Library;

    fn ans(sym: &[&str], ch: &[&str]) -> Answers {
        Answers {
            symptoms: sym.iter().map(|s| s.to_string()).collect(),
            changes: ch.iter().map(|s| s.to_string()).collect(),
            ..Answers::default()
        }
    }

    fn ids(c: &[Cause]) -> Vec<(&str, Verdict)> {
        c.iter().map(|c| (c.id.as_str(), c.verdict)).collect()
    }

    const NOW: i64 = 1_765_000_000_000;

    #[test]
    fn root_rot_from_a_mushy_base_and_watering_too_often() {
        let mut p = Plant::new("p", "Fern", 0);
        p.set_every(Task::Water, 7);
        let mut a = ans(&["mushy", "yellow"], &[]);
        a.water_days = 2;
        let c = check(Some(&p), None, &a, None, NOW, Shown::default());
        let over = c.iter().find(|c| c.id == "overwater").unwrap();
        assert_eq!(over.verdict, Verdict::Likely);
        assert!(over.serious);
        assert_eq!(
            over.why,
            "Watered every 2 days, but it only wants about every 7. A mushy base or sour smell means the roots are rotting."
        );
        let r = report(c, vec!["Plant checker".into()], vec![]);
        assert_eq!(r.status, Status::Attention);
        assert_eq!(r.headline, "Needs attention: too much water (root rot)");
    }

    #[test]
    fn thirst_rules_out_too_much_water() {
        let mut p = Plant::new("p", "Basil", 0);
        p.set_every(Task::Water, 4);
        let mut a = ans(&["droop", "crispy"], &["holiday"]);
        a.water_days = 10;
        let c = check(Some(&p), None, &a, None, NOW, Shown::default());
        assert_eq!(ids(&c).first(), Some(&("underwater", Verdict::Likely)));
        assert!(ids(&c).contains(&("overwater-no", Verdict::RuleOut)));
        let r = report(c, vec![], vec![]);
        assert_eq!(r.status, Status::Stressed);
        assert_eq!(r.headline, "A bit stressed: too little water");
    }

    #[test]
    fn heat_and_light_against_its_needs() {
        let mut p = Plant::new("p", "Peace lily", 0);
        p.light_need = "low".into();
        let mut a = ans(&["curl"], &[]);
        a.light = "sun".into();
        a.outdoors = true;
        let w = Recent {
            max: 36.0,
            min: Some(18.0),
            rain: 0.0,
        };
        let c = check(
            Some(&p),
            None,
            &a,
            Some(&w),
            NOW,
            Shown {
                metric: true,
                fahrenheit: true,
            },
        );
        let heat = c.iter().find(|c| c.id == "heat").unwrap();
        assert_eq!(heat.verdict, Verdict::Likely);
        assert!(heat.why.starts_with("It's been up to 97°."));
        // dark spot, leggy
        let mut a = ans(&["leggy"], &[]);
        a.light = "low".into();
        p.light_need = "bright".into();
        let c = check(Some(&p), None, &a, None, NOW, Shown::default());
        assert_eq!(ids(&c).first(), Some(&("lowlight", Verdict::Likely)));
    }

    #[test]
    fn normal_things_and_pests() {
        let c = check(
            None,
            None,
            &ans(&["bumps"], &[]),
            None,
            NOW,
            Shown::default(),
        );
        assert_eq!(
            ids(&c),
            vec![("aerial", Verdict::Normal), ("pests-no", Verdict::RuleOut)]
        );
        let c = check(
            None,
            None,
            &ans(&["bumps", "white_fluff", "sticky"], &[]),
            None,
            NOW,
            Shown::default(),
        );
        assert_eq!(c[0].id, "sapsuckers");
        assert_eq!(c[0].if_needed, NEEM_IF);
        let c = check(
            None,
            None,
            &ans(&["white_powder", "holes"], &[]),
            None,
            NOW,
            Shown::default(),
        );
        assert_eq!(
            ids(&c),
            vec![("mildew", Verdict::Likely), ("chewers", Verdict::Possible)]
        );
        let c = check(
            None,
            None,
            &ans(&["yellow_lower"], &[]),
            None,
            NOW,
            Shown::default(),
        );
        assert_eq!(ids(&c), vec![("aging", Verdict::Normal)]);
        let r = report(c, vec![], vec![]);
        assert_eq!(r.headline, "Looks healthy");
    }

    #[test]
    fn gnats_follow_format_and_dry_air_names_the_kind() {
        let c = check(
            None,
            None,
            &ans(&["gnats"], &[]),
            None,
            NOW,
            Shown {
                metric: false,
                fahrenheit: false,
            },
        );
        assert_eq!(
            c[0].steps[0],
            "Let the top 1–2 inches of the mix dry out between waterings."
        );
        let lib = Library::built_in();
        let e = lib.entries.iter().find(|e| e.mist > 0).unwrap();
        let c = check(
            None,
            Some(e),
            &ans(&["brown_tips"], &[]),
            None,
            NOW,
            Shown::default(),
        );
        let d = c.iter().find(|c| c.id == "dryair").unwrap();
        assert_eq!(d.verdict, Verdict::Possible);
        assert!(d.why.starts_with(&e.name));
        let r = report(c, vec![], vec![]);
        assert_eq!(r.headline, "Worth keeping an eye on");
    }

    #[test]
    fn cold_and_wet_weather() {
        let w = Recent {
            max: 20.0,
            min: Some(4.0),
            rain: 30.0,
        };
        let mut a = ans(&["brown_spots", "black_spots"], &[]);
        a.outdoors = true;
        let c = check(None, None, &a, Some(&w), NOW, Shown::default());
        let leaf = c.iter().find(|c| c.id == "leafspot").unwrap();
        assert_eq!(leaf.verdict, Verdict::Likely);
        assert_eq!(
            leaf.why,
            "A wet spell makes leaf spots spread on outdoor plants."
        );
        let cold = c.iter().find(|c| c.id == "cold").unwrap();
        assert_eq!(cold.verdict, Verdict::Possible);
    }

    #[test]
    fn online_checks_and_the_kept_scan() {
        let pn = read_plantnet(
            r#"{"results":[{"name":"x1","label":"Rust","score":0.62},{"name":"x2","description":"Blight","score":0.2},{"name":"x3","score":0.1}]}"#,
            "Pl@ntNet",
        );
        assert_eq!(pn.len(), 2);
        assert_eq!(pn[0].why, "Pl@ntNet found signs of this (62% sure).");
        assert_eq!(pn[1].title, "Blight");
        let pid = read_plant_id(
            r#"{"result":{"disease":{"suggestions":[{"name":"fungi","probability":0.7,"details":{"treatment":{"biological":["a","b","c","d"]}}}]}}}"#,
            "Plant.id",
        );
        assert_eq!(pid[0].title, "Fungi");
        assert_eq!(pid[0].steps.len(), 3);
        let r = report(pn, vec!["Pl@ntNet".into()], vec![]);
        let back = Report::from_json(&r.to_json());
        assert_eq!(back, r);
        assert_eq!(back.top().unwrap().title, "Rust");
        assert_eq!(
            plantnet_url("", "k y"),
            "https://my-api.plantnet.org/v2/diseases/identify?lang=en&api-key=k+y"
        );
    }

    #[test]
    fn answers_from_the_journal() {
        let mut p = Plant::new("p", "Fern", 0);
        p.set_every(Task::Water, 7);
        assert_eq!(answers_for(&p, "low", false).water_days, 7);
        for (i, d) in [0, 3, 6, 9].iter().enumerate() {
            p.log.push(crate::model::LogEntry::new(
                &format!("e{i}"),
                "water",
                d * DAY,
                "",
                "",
            ));
        }
        assert_eq!(answers_for(&p, "low", false).water_days, 3);
        let prompt = ai_prompt(
            Some(&p),
            &report(vec![], vec![], vec![]),
            &ans(&["droop"], &[]),
        );
        assert!(prompt.contains("Plant: Fern ()\nLives: indoors, light \nNoticed: droop\n"));
    }
}
