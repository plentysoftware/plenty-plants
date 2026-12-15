//! Identify and Diagnose, run (0.20.4's `Identify` and `Diagnose.run`, handover §5.3, §8): every source switched
//! on, in its order. Identify: the Iris identifier on this phone (Plenty Core's `plenty-ml`, the model from the APK's
//! assets, pinned by SHA-256), Pl@ntNet with the free key, the Plenty Connect server, and sources people added
//! (Pl@ntNet-style servers, Plant.id); answers merged as 0.20.4 merged them, with toxic and weed flags. Diagnose:
//! the plant checker on this phone, Pl@ntNet's disease check and Plant.id's health check on the close-ups, and the AI
//! write-up when it's on. Each kept as a recent scan. Never on the screen's thread.

use std::sync::{Arc, Mutex, OnceLock};

use base64::Engine;
use plants::diagnose::{self, Answers, Report};
use plants::identify::{self as rules, Candidate, Merge};
use plants::library::Library;
use plants::model::{Plant, Scan};
use plenty_ml::{Classifier, Framing, ModelFile, Rgb};

use crate::connect::Server;
use crate::keep::{Kept, Problem};
use crate::phone::{Ids, Phone};
use crate::sources::{self, Source, KIND_PLANTID, KIND_PLANTNET};
use crate::{net, views};

/// The identifier's model file, pinned (the engine's numbers).
pub const IRIS9: ModelFile = ModelFile {
    name: rules::IRIS9_ONNX,
    source: "Iris 9 by Bruno Paiva (huggingface.co/brunopaiva15/iris, CC BY 4.0), converted to ONNX by tools/iris-onnx.py",
    size: rules::IRIS9_ONNX_SIZE,
    sha256: rules::IRIS9_ONNX_SHA256,
};

struct Iris {
    model: Classifier,
    labels: Vec<String>,
    names: plants::json::Obj,
}

static IRIS: OnceLock<Mutex<Option<Arc<Iris>>>> = OnceLock::new();

fn iris(phone: &dyn Phone) -> Result<Arc<Iris>, String> {
    let cell = IRIS.get_or_init(|| Mutex::new(None));
    let mut slot = cell.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(i) = slot.as_ref() {
        return Ok(i.clone());
    }
    let bytes = phone
        .asset(rules::IRIS9_ONNX)
        .ok_or_else(|| plenty_ml::Problem::Model.to_string())?;
    let model = Classifier::new(bytes, &IRIS9, Framing::IRIS9, rules::IRIS9_CLASSES)
        .map_err(|e| e.to_string())?;
    let labels = rules::labels(&String::from_utf8_lossy(
        &phone.asset("labels.txt").unwrap_or_default(),
    ));
    let names = rules::species_map(&String::from_utf8_lossy(
        &phone.asset("model.json").unwrap_or_default(),
    ));
    let i = Arc::new(Iris {
        model,
        labels,
        names,
    });
    *slot = Some(i.clone());
    Ok(i)
}

/// A photo as the identifier reads it.
pub fn rgb_of(jpeg: &[u8]) -> Option<Rgb> {
    let p = plenty_ui::picture::decode(
        jpeg,
        &plenty_ui::picture::Read {
            max_side: 1600,
            upright: true,
        },
    )
    .ok()?;
    Rgb::from_argb(p.width, p.height, &p.pixels)
}

fn b64(bytes: &[u8]) -> String {
    base64::engine::general_purpose::STANDARD.encode(bytes)
}

/// What an identification found.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Found {
    /// The best six.
    pub candidates: Vec<Candidate>,
    /// The sources that answered.
    pub used: Vec<String>,
    /// Sources that couldn't, in words.
    pub problems: Vec<String>,
}

/// What a scan needs from what's kept, taken in a moment (so the slow part runs without holding it): the sources on
/// in its area, Format's units, the plant's home's recent weather and the AI set-up.
#[derive(Debug, Clone)]
pub struct Asked {
    /// The sources on, in order.
    pub sources: Vec<Source>,
    /// Format's units.
    pub shown: diagnose::Shown,
    /// The plant's home's recent weather.
    pub recent: Option<plants::weather::Recent>,
    /// The AI set-up.
    pub ai: sources::Ai,
}

/// Takes what a scan in `area` needs.
pub fn asked(k: &Kept, phone: &dyn Phone, area: &str, plant: Option<&Plant>) -> Asked {
    let u = views::units(k, phone);
    Asked {
        sources: sources::active(k, phone, area),
        shown: diagnose::Shown {
            metric: u.metric,
            fahrenheit: u.fahrenheit,
        },
        recent: plant
            .and_then(|p| k.state.weather.get(&p.home_id))
            .and_then(|s| plants::weather::parse(s))
            .map(|r| r.recent(crate::phone::today(phone))),
        ai: sources::ai(k, phone),
    }
}

/// Identifies the photos (with each one's part, `auto` when not sure) with every Identify source that's on.
pub fn identify(
    k: &Kept,
    phone: &dyn Phone,
    server: Option<&dyn Server>,
    lib: &Library,
    photos: &[Vec<u8>],
    organs: &[String],
) -> Found {
    identify_with(
        &asked(k, phone, "identify", None),
        phone,
        server,
        lib,
        photos,
        organs,
    )
}

/// Identify with what was taken already.
pub fn identify_with(
    a: &Asked,
    phone: &dyn Phone,
    server: Option<&dyn Server>,
    lib: &Library,
    photos: &[Vec<u8>],
    organs: &[String],
) -> Found {
    let photos: Vec<&Vec<u8>> = photos.iter().take(rules::MAX_PHOTOS).collect();
    let mut m = Merge::default();
    for s in a.sources.clone() {
        let r = ask_identify(phone, server, &s, &photos, organs, &mut m);
        if let Err(e) = r {
            m.problems.push(format!("{}: {e}", s.name));
        }
    }
    let used = m.used.clone();
    let problems = m.problems.clone();
    Found {
        candidates: m.finish(lib),
        used,
        problems,
    }
}

#[allow(clippy::too_many_arguments)]
fn ask_identify(
    phone: &dyn Phone,
    server: Option<&dyn Server>,
    s: &Source,
    photos: &[&Vec<u8>],
    organs: &[String],
    m: &mut Merge,
) -> Result<(), String> {
    use plants::settings::source as ids;
    match (s.id.as_str(), s.kind.as_str()) {
        (ids::ID_PHONE, _) => {
            let iris = iris(phone)?;
            let rgbs: Vec<Rgb> = photos.iter().filter_map(|p| rgb_of(p)).collect();
            if rgbs.is_empty() {
                return Err(plenty_ml::Problem::Photo.to_string());
            }
            let scores = iris
                .model
                .scores(&rgbs)
                .ok_or_else(|| plenty_ml::Problem::Running.to_string())?;
            m.used.push(s.name.clone());
            for (sci, score) in rules::on_phone(&scores, &iris.labels, &iris.names) {
                m.add(&s.name, &sci, "", "", score);
            }
            Ok(())
        }
        (ids::ID_PLANTNET, _) | (_, KIND_PLANTNET) => {
            let key = if s.built_in {
                sources::plantnet_key(phone)
            } else {
                s.key.clone()
            };
            if s.built_in && key.is_empty() {
                return Ok(());
            }
            let base = if s.url.is_empty() {
                rules::PLANTNET
            } else {
                &s.url
            };
            let http = phone.http().ok_or("No connection.")?;
            let organ_list: Vec<String> = (0..photos.len())
                .map(|i| organs.get(i).cloned().unwrap_or_else(|| "auto".into()))
                .collect();
            let fields: Vec<(&str, &str)> =
                organ_list.iter().map(|o| ("organs", o.as_str())).collect();
            let files: Vec<(&str, &[u8])> =
                photos.iter().map(|p| ("images", p.as_slice())).collect();
            let (body, kind) = net::multipart(&fields, &files);
            let text = net::send(
                &http,
                "POST",
                &rules::plantnet_url(base, &key),
                &[],
                Some((&body, &kind)),
            )?;
            m.add_all(
                &s.name,
                &rules::read_plantnet(&String::from_utf8_lossy(&text)),
            );
            Ok(())
        }
        (_, KIND_PLANTID) => {
            let http = phone.http().ok_or("No connection.")?;
            let photos64: Vec<String> = photos.iter().map(|p| b64(p)).collect();
            let text = net::post_json(
                &http,
                rules::PLANT_ID,
                &[("Api-Key", s.key.clone())],
                &rules::plant_id_body(&photos64),
            )?;
            m.add_all(&s.name, &rules::read_plant_id(&text));
            Ok(())
        }
        (ids::ID_SERVER, _) => {
            let Some(server) = server else {
                return Err("Join Plenty Connect first.".into());
            };
            let photos64: Vec<String> = photos.iter().map(|p| b64(p)).collect();
            let v = server.call(
                "POST",
                "/api/v1/plants/identify",
                Some(&rules::server_body(&photos64, organs)),
            )?;
            let list = rules::read_server(&v.to_string())
                .ok_or("Your server has no plant identifier set up.")?;
            m.add_all(&s.name, &list);
            Ok(())
        }
        _ => Ok(()),
    }
}

/// Keeps an identification as a recent scan; its id.
pub fn keep_identify(
    k: &mut Kept,
    phone: &dyn Phone,
    found: &Found,
    photo: &str,
) -> Result<Option<String>, Problem> {
    let Some((title, detail, data)) = rules::scan_words(&found.candidates, &found.used) else {
        return Ok(None);
    };
    let id = Ids::new(phone).next();
    let mut s = Scan::from_json(&plants::json::Obj::new(), &mut || id.clone());
    s.kind = "identify".into();
    s.at = phone.now();
    s.title = title;
    s.detail = detail;
    s.photo = photo.into();
    s.data = data;
    k.add_scan(s, phone.now())?;
    Ok(Some(id))
}

/// The iNaturalist link for a photo's best guess (or none).
pub fn inaturalist(name: &str) -> String {
    if name.trim().is_empty() {
        "https://www.inaturalist.org/observations/upload".into()
    } else {
        format!(
            "https://www.inaturalist.org/taxa/search?q={}",
            rules::form_encode(name.trim())
        )
    }
}

/// Runs Diagnose: the checker and the online checks that are on, then the report (and the AI write-up when on).
#[allow(clippy::too_many_arguments)]
pub fn diagnose(
    k: &Kept,
    phone: &dyn Phone,
    server: Option<&dyn Server>,
    lib: &Library,
    plant: Option<&Plant>,
    answers: &Answers,
    close_ups: &[Vec<u8>],
) -> (Report, Option<String>) {
    let a = asked(k, phone, "diagnose", plant);
    diagnose_with(&a, phone, server, lib, plant, answers, close_ups)
}

/// Diagnose with what was taken already.
#[allow(clippy::too_many_arguments)]
pub fn diagnose_with(
    a: &Asked,
    phone: &dyn Phone,
    server: Option<&dyn Server>,
    lib: &Library,
    plant: Option<&Plant>,
    answers: &Answers,
    close_ups: &[Vec<u8>],
) -> (Report, Option<String>) {
    let shown = a.shown;
    let entry = plant.and_then(|p| {
        if p.care_key.is_empty() {
            lib.find(&p.scientific, &p.name)
        } else {
            lib.get(&p.care_key)
        }
    });
    let recent = a.recent;
    let mut causes = Vec::new();
    let mut used = Vec::new();
    let mut problems = Vec::new();
    for s in a.sources.clone() {
        use plants::settings::source as ids;
        let r: Result<bool, String> = match (s.id.as_str(), s.kind.as_str()) {
            (ids::DX_CHECKER, _) => {
                causes.extend(diagnose::check(
                    plant,
                    entry,
                    answers,
                    recent.as_ref(),
                    phone.now(),
                    shown,
                ));
                Ok(true)
            }
            (ids::DX_PLANTNET, _) | (_, KIND_PLANTNET) => {
                let key = if s.built_in {
                    sources::plantnet_key(phone)
                } else {
                    s.key.clone()
                };
                if close_ups.is_empty() || (s.built_in && key.is_empty()) {
                    Ok(false)
                } else {
                    (|| {
                        let http = phone.http().ok_or("No connection.")?;
                        let fields: Vec<(&str, &str)> = close_ups
                            .iter()
                            .take(5)
                            .map(|_| ("organs", "leaf"))
                            .collect();
                        let files: Vec<(&str, &[u8])> = close_ups
                            .iter()
                            .take(5)
                            .map(|p| ("images", p.as_slice()))
                            .collect();
                        let (body, kind) = net::multipart(&fields, &files);
                        let text = net::send(
                            &http,
                            "POST",
                            &diagnose::plantnet_url(&s.url, &key),
                            &[],
                            Some((&body, &kind)),
                        )?;
                        causes.extend(diagnose::read_plantnet(
                            &String::from_utf8_lossy(&text),
                            &s.name,
                        ));
                        Ok(true)
                    })()
                }
            }
            (_, KIND_PLANTID) => {
                if close_ups.is_empty() {
                    Ok(false)
                } else {
                    (|| {
                        let http = phone.http().ok_or("No connection.")?;
                        let imgs: Vec<String> = close_ups.iter().take(5).map(|p| b64(p)).collect();
                        let body = serde_json::json!({"images": imgs}).to_string();
                        let text = net::post_json(
                            &http,
                            diagnose::PLANT_ID_HEALTH,
                            &[("Api-Key", s.key.clone())],
                            &body,
                        )?;
                        causes.extend(diagnose::read_plant_id(&text, &s.name));
                        Ok(true)
                    })()
                }
            }
            _ => Ok(false),
        };
        match r {
            Ok(true) => used.push(s.name.clone()),
            Ok(false) => {}
            Err(e) => problems.push(format!("{}: {e}", s.name)),
        }
    }
    let report = diagnose::report(causes, used, problems);
    let ai = a.ai.clone();
    let write_up = if ai.ready() {
        let prompt = diagnose::ai_prompt(plant, &report, answers);
        ask_ai(
            phone,
            server,
            &ai,
            &prompt,
            close_ups.first().map(|p| b64(p)).as_deref(),
        )
        .ok()
    } else {
        None
    };
    (report, write_up)
}

/// Asks the AI (the person's own set-up). Its answer, or what went wrong.
pub fn ask_ai(
    phone: &dyn Phone,
    server: Option<&dyn Server>,
    ai: &sources::Ai,
    prompt: &str,
    photo64: Option<&str>,
) -> Result<String, String> {
    if ai.kind == "server" {
        let server = server.ok_or("Join Plenty Connect first.")?;
        let mut body = serde_json::json!({"prompt": prompt});
        if let Some(p) = photo64 {
            if let Some(m) = body.as_object_mut() {
                m.insert("image".into(), serde_json::json!(p));
            }
        }
        let v = server
            .call("POST", "/api/v1/plants/ai", Some(&body))
            .map_err(|_| "Your server has no AI set up.".to_string())?;
        return sources::ai_answer("server", &v.to_string())
            .ok_or_else(|| "The AI gave no answer.".into());
    }
    let (url, headers, body) =
        sources::ai_request(ai, prompt, photo64).ok_or("AI isn't set up.")?;
    let http = phone.http().ok_or("No connection.")?;
    let text = net::post_json(&http, &url, &headers, &body)?;
    sources::ai_answer(&ai.kind, &text).ok_or_else(|| "The AI gave no answer.".into())
}

/// Keeps a diagnosis as a recent scan; its id.
pub fn keep_diagnose(
    k: &mut Kept,
    phone: &dyn Phone,
    plant: Option<&Plant>,
    report: &Report,
    write_up: Option<&str>,
    photo: &str,
) -> Result<String, Problem> {
    let id = Ids::new(phone).next();
    let mut s = Scan::from_json(&plants::json::Obj::new(), &mut || id.clone());
    s.kind = "diagnose".into();
    s.at = phone.now();
    s.title = plant.map_or_else(|| "A plant".to_string(), |p| p.name.clone());
    s.detail = report.headline.clone();
    s.plant_id = plant.map(|p| p.id.clone()).unwrap_or_default();
    s.photo = photo.into();
    let mut o = report.to_json();
    if let Some(w) = write_up {
        o.insert("ai".into(), serde_json::json!(w));
    }
    s.data = serde_json::Value::Object(o).to_string();
    k.add_scan(s, phone.now())?;
    Ok(id)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fake::Fake;

    #[test]
    fn without_the_model_the_phone_says_so_and_diagnose_still_works() {
        let t = tempfile::tempdir().unwrap();
        let f = Fake::new(t.path().to_path_buf());
        let mut k = Kept::open(&f).unwrap();
        let lib = Library::built_in();
        let found = identify(&k, &f, None, &lib, &[vec![1, 2, 3]], &[]);
        assert!(found.candidates.is_empty());
        assert!(
            found.problems[0].starts_with("On this phone: The identifier on this phone is missing")
        );
        let mut a = Answers::default();
        a.symptoms.insert("white_powder".into());
        let (r, ai) = diagnose(&k, &f, None, &lib, None, &a, &[]);
        assert_eq!(r.causes[0].id, "mildew");
        assert_eq!(r.sources, vec!["Plant checker".to_string()]);
        assert!(ai.is_none());
        let id = keep_diagnose(&mut k, &f, None, &r, None, "").unwrap();
        assert_eq!(k.scans[0].id, id);
        assert_eq!(k.scans[0].detail, "A bit stressed: powdery mildew");
        assert_eq!(
            inaturalist("Monstera deliciosa"),
            "https://www.inaturalist.org/taxa/search?q=Monstera+deliciosa"
        );
    }
}
