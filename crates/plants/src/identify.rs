//! Identify (0.20.4's `Identify.kt`, handover §5.3 and §8): each switched-on source is asked in its order and the
//! answers are merged by scientific name. A candidate's rank is its best score plus 0.15 for each further source that
//! agrees (agreeing sources count for more than one sure source); the best six are shown, with common names from the
//! care library where a source gave none, and toxic and weed flags.
//!
//! The identifier on the phone is the Iris 9 classifier by Bruno Paiva (CC BY 4.0; 1,569 species, MobileNetV3-Large),
//! the same file 0.20.4 shipped, run by Plenty Core's `plenty-ml` (rten) from an ONNX copy made by our own converter
//! (`tools/iris-model.sh`, `tools/iris-onnx.py`) and pinned here. Its scores are averaged over the photos (up to five); the best five at 3%
//! or more are its answer, named from its fact sheet's `species` map. Online sources get only the photos (and the
//! part of the plant), nothing else; their answers are read here.

use serde_json::{json, Map, Value};

use crate::json::{self, Obj};
use crate::library::{clean, weed_for, Library, Weed};

/// The Iris 9 TensorFlow Lite file as 0.20.4 shipped it (Hugging Face `brunopaiva15/iris`, revision 0d5bd21).
pub const IRIS9_TFLITE_SHA256: &str =
    "a919ae6a24f7e7717a36d5213a800a3410f7cee0f694f5014ba8eb07f0a6caa3";
/// Its size in bytes.
pub const IRIS9_TFLITE_SIZE: u64 = 9_005_584;
/// The ONNX copy the app runs (`iris9.onnx` in its assets), made from that file by `tools/iris-onnx.py` (our own
/// converter: the same bytes every time) and checked against this before it's used.
pub const IRIS9_ONNX_SHA256: &str =
    "03ad1bdd0c4e249ea9026ae1bacd8d34f534cfcc59c1ba33cc5005410cb44b17";
/// Its size in bytes.
pub const IRIS9_ONNX_SIZE: u64 = 8_956_985;
/// Its name in the app's assets.
pub const IRIS9_ONNX: &str = "iris9.onnx";
/// The fact sheet (`model.json`: the species' scientific names), and the labels in output order.
pub const IRIS9_FILES: [&str; 2] = ["model.json", "labels.txt"];
/// The Hugging Face revision every file is fetched at.
pub const IRIS_REVISION: &str = "0d5bd2131f62c7ccbb2af2dbf772e391397ab8b7";
/// How many species Iris 9 knows (its `labels.txt`, in output order).
pub const IRIS9_CLASSES: usize = 1569;
/// The most photos looked at per identification (and sent to an online source).
pub const MAX_PHOTOS: usize = 5;
/// The phone's identifier's answers below this score are left out.
pub const FLOOR: f64 = 0.03;
/// Candidates shown.
pub const SHOWN: usize = 6;

/// The parts of a plant a photo can show (Pl@ntNet's `organs`), with their words.
pub const ORGANS: [(&str, &str); 6] = [
    ("auto", "Not sure"),
    ("leaf", "Leaf"),
    ("flower", "Flower"),
    ("fruit", "Fruit"),
    ("bark", "Bark"),
    ("habit", "Whole plant"),
];

/// The scientific name for an Iris label (`monstera-deliciosa`): from the fact sheet's `species` map, else the
/// label with spaces and a capital ("Monstera deliciosa").
pub fn species_name(label: &str, names: &Obj) -> String {
    match names.get(label).and_then(Value::as_str) {
        Some(n) if !n.is_empty() => n.to_string(),
        _ => {
            let spaced = label.replace('-', " ");
            let mut c = spaced.chars();
            match c.next() {
                Some(f) => f.to_uppercase().chain(c).collect(),
                None => String::new(),
            }
        }
    }
}

/// The fact sheet's `species` map (`model.json`), empty when unreadable.
pub fn species_map(model_json: &str) -> Obj {
    json::object(model_json)
        .and_then(|o| json::obj(&o, "species").cloned())
        .unwrap_or_default()
}

/// The labels file's ids, in output order.
pub fn labels(text: &str) -> Vec<String> {
    text.lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(String::from)
        .collect()
}

/// The phone's identifier's answer from its averaged scores: the best five at [`FLOOR`] or more, as (scientific
/// name, score).
pub fn on_phone(scores: &[f32], labels: &[String], names: &Obj) -> Vec<(String, f64)> {
    let mut idx: Vec<usize> = (0..scores.len().min(labels.len())).collect();
    idx.sort_by(|a, b| {
        let (x, y) = (scores.get(*a), scores.get(*b));
        y.partial_cmp(&x).unwrap_or(std::cmp::Ordering::Equal)
    });
    idx.into_iter()
        .take(5)
        .filter_map(|i| {
            let s = f64::from(*scores.get(i)?);
            let l = labels.get(i)?;
            (s >= FLOOR).then(|| (species_name(l, names), s))
        })
        .collect()
}

/// One possible plant, with what each source thought of it (0 to 1).
#[derive(Debug, Clone, PartialEq)]
pub struct Candidate {
    /// Its scientific name.
    pub scientific: String,
    /// A common name.
    pub common: String,
    /// Its family.
    pub family: String,
    /// Each source's score, by source name, in the order they answered.
    pub scores: Vec<(String, f64)>,
}

impl Candidate {
    /// The best score any source gave.
    pub fn best(&self) -> f64 {
        self.scores.iter().map(|(_, s)| *s).fold(0.0, f64::max)
    }

    /// Its rank: the best score, plus 0.15 for each further source that named it.
    pub fn rank(&self) -> f64 {
        self.best() + 0.15 * (self.scores.len() as f64 - 1.0).max(0.0)
    }

    /// The best score as a whole percentage, cut down ("91%" for 0.917), as 0.20.4 showed it.
    pub fn percent(&self) -> i64 {
        (self.best() * 100.0) as i64
    }

    /// As a scan's data keeps it.
    pub fn to_json(&self) -> Obj {
        let mut scores = Map::new();
        for (k, v) in &self.scores {
            scores.insert(k.clone(), json!(v));
        }
        let mut o = Obj::new();
        o.insert("scientific".into(), json!(self.scientific));
        o.insert("common".into(), json!(self.common));
        o.insert("family".into(), json!(self.family));
        o.insert("scores".into(), Value::Object(scores));
        o
    }

    /// From a scan's data.
    pub fn from_json(o: &Obj) -> Candidate {
        Candidate {
            scientific: json::text(o, "scientific"),
            common: json::text(o, "common"),
            family: json::text(o, "family"),
            scores: json::obj(o, "scores")
                .map(|s| {
                    s.keys()
                        .map(|k| (k.clone(), json::double_or(s, k, 0.0)))
                        .collect()
                })
                .unwrap_or_default(),
        }
    }
}

/// The answers being merged, source by source.
#[derive(Debug, Clone, Default)]
pub struct Merge {
    found: Vec<(String, Candidate)>,
    /// The sources that answered, by name.
    pub used: Vec<String>,
    /// Each source that failed, with its words ("Pl@ntNet: …").
    pub problems: Vec<String>,
}

impl Merge {
    /// Adds what a source thinks (an empty name or a score of 0 or less is left out).
    pub fn add(&mut self, source: &str, scientific: &str, common: &str, family: &str, score: f64) {
        let name = scientific.trim();
        if name.is_empty() || score <= 0.0 || !score.is_finite() {
            return;
        }
        let key = clean(name);
        let pos = match self.found.iter().position(|(k, _)| *k == key) {
            Some(p) => p,
            None => {
                self.found.push((
                    key,
                    Candidate {
                        scientific: name.into(),
                        common: common.into(),
                        family: family.into(),
                        scores: Vec::new(),
                    },
                ));
                self.found.len() - 1
            }
        };
        if let Some((_, c)) = self.found.get_mut(pos) {
            if c.common.is_empty() {
                c.common = common.into();
            }
            if c.family.is_empty() {
                c.family = family.into();
            }
            match c.scores.iter_mut().find(|(s, _)| s == source) {
                Some(e) => e.1 = e.1.max(score),
                None => c.scores.push((source.into(), score)),
            }
        }
    }

    /// Adds a whole source's answer.
    pub fn add_all(&mut self, source: &str, list: &[Candidate]) {
        self.used.push(source.into());
        for c in list {
            self.add(source, &c.scientific, &c.common, &c.family, c.best());
        }
    }

    /// The best [`SHOWN`], highest rank first, with common names from the library where none was given.
    pub fn finish(self, lib: &Library) -> Vec<Candidate> {
        let mut list: Vec<Candidate> = self.found.into_iter().map(|(_, c)| c).collect();
        for c in list.iter_mut().filter(|c| c.common.is_empty()) {
            if let Some(e) = lib.find(&c.scientific, "") {
                let (es, cs) = (clean(&e.sci), clean(&c.scientific));
                if es == cs || cs.starts_with(&es) {
                    c.common = e.name.clone();
                }
            }
        }
        // a stable sort keeps the order sources named them in when ranks are equal, as 0.20.4's sortedByDescending
        list.sort_by(|a, b| {
            b.rank()
                .partial_cmp(&a.rank())
                .unwrap_or(std::cmp::Ordering::Equal)
        });
        list.truncate(SHOWN);
        list
    }
}

/// What the results show beside a candidate.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Flags {
    /// Toxic to pets or people (from the care library).
    pub toxic: bool,
    /// One of Queensland's weeds; true for restricted ones.
    pub weed: Option<bool>,
}

/// A candidate's toxic and weed flags.
pub fn flags(c: &Candidate, lib: &Library, weeds: &[Weed]) -> Flags {
    Flags {
        toxic: lib
            .find(&c.scientific, &c.common)
            .is_some_and(|e| e.is_toxic()),
        weed: weed_for(weeds, &c.scientific).map(|w| w.status == "restricted"),
    }
}

/// Pl@ntNet's own server.
pub const PLANTNET: &str = "https://my-api.plantnet.org";

/// Pl@ntNet's identify address (or a server that answers the same way), with the key when there is one.
pub fn plantnet_url(base: &str, key: &str) -> String {
    let mut u = format!(
        "{}/v2/identify/all?lang=en&nb-results=6&include-related-images=false",
        base.trim_end_matches('/')
    );
    if !key.is_empty() {
        u.push_str("&api-key=");
        u.push_str(&form_encode(key));
    }
    u
}

/// Words made safe in an address as Java's `URLEncoder` makes them (spaces as `+`).
pub fn form_encode(s: &str) -> String {
    let mut out = String::new();
    for b in s.bytes() {
        match b {
            b'a'..=b'z' | b'A'..=b'Z' | b'0'..=b'9' | b'.' | b'-' | b'*' | b'_' => {
                out.push(b as char)
            }
            b' ' => out.push('+'),
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

fn answer_list<'a>(text: &str, path: &[&str], hold: &'a mut Option<Obj>) -> &'a [Value] {
    *hold = json::object(text);
    let mut cur: Option<&Obj> = hold.as_ref();
    let (last, rest) = match path.split_last() {
        Some(x) => x,
        None => return &[],
    };
    for k in rest {
        cur = cur.and_then(|o| json::obj(o, k));
    }
    cur.map(|o| json::list(o, last)).unwrap_or(&[])
}

/// Pl@ntNet's answer (`results`, each with `species` and `score`).
pub fn read_plantnet(text: &str) -> Vec<Candidate> {
    let mut hold = None;
    answer_list(text, &["results"], &mut hold)
        .iter()
        .filter_map(Value::as_object)
        .filter_map(|r| {
            let sp = json::obj(r, "species")?;
            Some(Candidate {
                scientific: json::text(sp, "scientificNameWithoutAuthor"),
                common: json::words(sp, "commonNames")
                    .into_iter()
                    .next()
                    .unwrap_or_default(),
                family: json::obj(sp, "family")
                    .map(|f| json::text(f, "scientificNameWithoutAuthor"))
                    .unwrap_or_default(),
                scores: vec![("x".into(), json::double_or(r, "score", 0.0))],
            })
        })
        .collect()
}

/// Plant.id's address.
pub const PLANT_ID: &str = "https://plant.id/api/v3/identification?details=common_names,taxonomy";

/// Plant.id's request: the photos (JPEG, base64) and no similar images.
pub fn plant_id_body(photos_base64: &[String]) -> String {
    json!({ "images": photos_base64.iter().take(MAX_PHOTOS).collect::<Vec<_>>(), "similar_images": false })
        .to_string()
}

/// Plant.id's answer (`result.classification.suggestions`).
pub fn read_plant_id(text: &str) -> Vec<Candidate> {
    let mut hold = None;
    answer_list(
        text,
        &["result", "classification", "suggestions"],
        &mut hold,
    )
    .iter()
    .filter_map(Value::as_object)
    .map(|s| {
        let d = json::obj(s, "details");
        Candidate {
            scientific: json::text(s, "name"),
            common: d
                .map(|d| json::words(d, "common_names"))
                .and_then(|w| w.into_iter().next())
                .unwrap_or_default(),
            family: d
                .and_then(|d| json::obj(d, "taxonomy"))
                .map(|t| json::text(t, "family"))
                .unwrap_or_default(),
            scores: vec![("x".into(), json::double_or(s, "probability", 0.0))],
        }
    })
    .collect()
}

/// The Plenty Connect server's identify request (`POST /api/v1/plants/identify`): photos and their parts.
pub fn server_body(photos_base64: &[String], organs: &[String]) -> Value {
    json!({
        "images": photos_base64.iter().take(MAX_PHOTOS).collect::<Vec<_>>(),
        "organs": organs.iter().take(MAX_PHOTOS).collect::<Vec<_>>(),
    })
}

/// The server's answer (`results`, each `scientific`, `common`, `family`, `score`); None when it has none.
pub fn read_server(text: &str) -> Option<Vec<Candidate>> {
    let o = json::object(text)?;
    let list = o.get("results")?.as_array()?;
    Some(
        list.iter()
            .filter_map(Value::as_object)
            .map(|r| Candidate {
                scientific: json::text(r, "scientific"),
                common: json::text(r, "common"),
                family: json::text(r, "family"),
                scores: vec![("x".into(), json::double_or(r, "score", 0.0))],
            })
            .collect(),
    )
}

/// A Recent scans entry's title and line for an identification ("Monstera", "91% · Monstera deliciosa"), and its
/// data (the candidates and the sources used), as 0.20.4 kept them.
pub fn scan_words(list: &[Candidate], used: &[String]) -> Option<(String, String, String)> {
    let best = list.first()?;
    let title = if best.common.is_empty() {
        best.scientific.clone()
    } else {
        best.common.clone()
    };
    let detail = format!("{}% · {}", best.percent(), best.scientific);
    let data = json!({
        "candidates": list.iter().map(|c| Value::Object(c.to_json())).collect::<Vec<_>>(),
        "used": used,
    });
    Some((title, detail, data.to_string()))
}

/// A Recent scans entry's data read back: the candidates and the sources used.
pub fn read_scan(data: &str) -> (Vec<Candidate>, Vec<String>) {
    match json::object(data) {
        Some(o) => (
            json::objects(&o, "candidates")
                .map(Candidate::from_json)
                .collect(),
            json::words(&o, "used"),
        ),
        None => (Vec::new(), Vec::new()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::library::weeds;

    #[test]
    fn sources_agreeing_rank_higher() {
        let lib = Library::built_in();
        let mut m = Merge::default();
        m.add("This phone", "Monstera deliciosa", "", "", 0.62);
        m.add("This phone", "Philodendron bipinnatifidum", "", "", 0.70);
        m.add(
            "Pl@ntNet",
            "Monstera  deliciosa",
            "Swiss cheese plant",
            "Araceae",
            0.55,
        );
        m.add("Pl@ntNet", "Nothing", "", "", 0.0);
        let list = m.finish(&lib);
        assert_eq!(list.len(), 2);
        assert_eq!(list[0].scientific, "Monstera deliciosa");
        assert!((list[0].rank() - 0.77).abs() < 1e-9);
        assert_eq!(list[0].common, "Swiss cheese plant");
        assert_eq!(list[0].family, "Araceae");
        assert_eq!(list[0].percent(), 62);
    }

    #[test]
    fn common_names_from_the_library() {
        let lib = Library::built_in();
        let mut m = Merge::default();
        m.add("This phone", "Epipremnum aureum", "", "", 0.9);
        assert_eq!(m.finish(&lib)[0].common, lib.get("pothos").unwrap().name);
    }

    #[test]
    fn six_at_most() {
        let mut m = Merge::default();
        for i in 0..9 {
            m.add(
                "s",
                &format!("Plant {i}"),
                "",
                "",
                0.1 + f64::from(i) / 100.0,
            );
        }
        let list = m.finish(&Library::default());
        assert_eq!(list.len(), 6);
        assert_eq!(list[0].scientific, "Plant 8");
    }

    #[test]
    fn the_phones_answer() {
        let labels = labels("monstera-deliciosa\nficus-lyrata\nrosa-x\n\n");
        let names = species_map(r#"{"species":{"monstera-deliciosa":"Monstera deliciosa"}}"#);
        let got = on_phone(&[0.80, 0.02, 0.18], &labels, &names);
        assert_eq!(
            got,
            vec![
                ("Monstera deliciosa".to_string(), 0.800000011920929),
                ("Rosa x".to_string(), 0.18000000715255737)
            ]
        );
    }

    #[test]
    fn plantnet_answers_read() {
        let text = r#"{"results":[{"score":0.91,"species":{"scientificNameWithoutAuthor":"Monstera deliciosa",
            "commonNames":["Swiss cheese plant"],"family":{"scientificNameWithoutAuthor":"Araceae"}}},{"score":0.1}]}"#;
        let r = read_plantnet(text);
        assert_eq!(r.len(), 1);
        assert_eq!(
            (r[0].common.as_str(), r[0].family.as_str(), r[0].best()),
            ("Swiss cheese plant", "Araceae", 0.91)
        );
        assert!(read_plantnet("not json").is_empty());
        assert_eq!(
            plantnet_url("https://x.org/", "a b+c"),
            "https://x.org/v2/identify/all?lang=en&nb-results=6&include-related-images=false&api-key=a+b%2Bc"
        );
    }

    #[test]
    fn plant_id_and_server_answers_read() {
        let text = r#"{"result":{"classification":{"suggestions":[{"name":"Ficus lyrata","probability":0.8,
            "details":{"common_names":["Fiddle-leaf fig"],"taxonomy":{"family":"Moraceae"}}}]}}}"#;
        let r = read_plant_id(text);
        assert_eq!(
            (
                r[0].scientific.as_str(),
                r[0].common.as_str(),
                r[0].family.as_str()
            ),
            ("Ficus lyrata", "Fiddle-leaf fig", "Moraceae")
        );
        let s = read_server(r#"{"results":[{"scientific":"Rosa","score":"0.5"}]}"#).unwrap();
        assert_eq!(s[0].best(), 0.5);
        assert!(read_server(r#"{"error":"not-here"}"#).is_none());
        assert!(plant_id_body(&["AA".into()]).contains("\"similar_images\":false"));
    }

    #[test]
    fn flags_and_scans() {
        let lib = Library::built_in();
        let w = weeds();
        let c = Candidate {
            scientific: "Lantana camara".into(),
            common: String::new(),
            family: String::new(),
            scores: vec![("x".into(), 0.5)],
        };
        assert!(flags(&c, &lib, &w).weed.is_some());
        let a = Candidate {
            scientific: "Aglaonema commutatum".into(),
            common: "Chinese Evergreen".into(),
            family: String::new(),
            scores: vec![("This phone".into(), 0.917)],
        };
        assert!(flags(&a, &lib, &w).toxic);
        let (title, detail, data) =
            scan_words(std::slice::from_ref(&a), &["This phone".into()]).unwrap();
        assert_eq!(title, "Chinese Evergreen");
        assert_eq!(detail, "91% · Aglaonema commutatum");
        let (back, used) = read_scan(&data);
        assert_eq!(back, vec![a]);
        assert_eq!(used, vec!["This phone"]);
    }

    #[test]
    fn the_build_script_fetches_the_pinned_files() {
        let script = include_str!("../../../tools/iris-model.sh");
        assert!(script.contains(IRIS9_ONNX_SHA256));
        assert!(script.contains(IRIS9_TFLITE_SHA256));
        assert!(script.contains(IRIS_REVISION));
    }

    #[test]
    fn species_names_without_the_map() {
        assert_eq!(species_name("ficus-lyrata", &Obj::new()), "Ficus lyrata");
        assert_eq!(species_name("", &Obj::new()), "");
    }
}
