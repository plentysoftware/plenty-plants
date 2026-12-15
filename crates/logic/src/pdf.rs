//! The PDFs, made on the phone and sent nowhere (handover §5.4, §6.5), on Plenty Core's `plenty_pdf::sheet`:
//!
//! - **Pot labels:** 15 to an A4 (3 × 5), each with the plant's QR code (`plentyplants:plant?id=…&r=…`, which every
//!   phone's Scan a pot label opens), its name, scientific name and spot.
//! - **The Progress report:** page 1 the plant's name, scientific name and spot, "Progress report" and the dates;
//!   the first and latest photos with their dates; Growth (start, end, change) beside the chart; Care (watered, on
//!   time, fed, turned, misted, skipped); How it's been doing (health counts, each Diagnose, follow-ups); then every
//!   update in full, and notes and journal entries when ticked. "Made with Plenty Plants on 14 December 2026" and
//!   page numbers at the foot. Named "Monstera progress report 14 December 2026.pdf".

use plants::labels;
use plants::model::{kind, Health, Plant};
use plants::progress::{self, Measure};
use plenty_pdf::sheet::{grid, write, Mark, Sheet};
use plenty_pdf::A4;

use crate::keep::Kept;
use crate::phone::{tz, Phone};
use crate::views::{self, day_words};

fn text(x: f32, y: f32, size: f32, bold: bool, grey: f32, t: &str) -> Mark {
    Mark::Text {
        x,
        y,
        size,
        bold,
        grey,
        text: t.to_string(),
    }
}

fn clip(s: &str, n: usize) -> String {
    if s.chars().count() <= n {
        s.to_string()
    } else {
        let mut c: String = s.chars().take(n.saturating_sub(1)).collect();
        c.push('…');
        c
    }
}

/// A photo for the PDF: (JPEG, width, height), shrunk to `side` pixels.
fn photo_for_pdf(k: &Kept, name: &str, side: u32) -> Option<(Vec<u8>, u32, u32)> {
    let bytes = k.photo_bytes(name)?;
    let p = plenty_ui::picture::decode(
        &bytes,
        &plenty_ui::picture::Read {
            max_side: side,
            upright: true,
        },
    )
    .ok()?;
    let jpeg = p.to_jpeg(80).ok()?;
    Some((jpeg, p.width, p.height))
}

fn photo_mark(k: &Kept, name: &str, x: f32, y: f32, w: f32, h: f32) -> Option<Mark> {
    let (jpeg, pw, ph) = photo_for_pdf(k, name, 800)?;
    // kept in shape inside the box
    let ratio = pw as f32 / ph.max(1) as f32;
    let (bw, bh) = if ratio > w / h {
        (w, w / ratio)
    } else {
        (h * ratio, h)
    };
    Some(Mark::Photo {
        x: x + (w - bw) / 2.0,
        y: y + (h - bh) / 2.0,
        w: bw,
        h: bh,
        jpeg,
        px_w: pw,
        px_h: ph,
    })
}

/// Pot labels for these plants: the PDF, or why not.
pub fn labels(k: &Kept, plants: &[&Plant], my_prefix: Option<&str>) -> Result<Vec<u8>, String> {
    if plants.is_empty() {
        return Err("Pick a plant first.".into());
    }
    let boxes = grid(A4, labels::SHEET.0, labels::SHEET.1, 24.0, 8.0);
    let mut pages = Vec::new();
    for chunk in plants.chunks(boxes.len().max(1)) {
        let mut marks = Vec::new();
        for (p, (x, y, w, h)) in chunk.iter().zip(boxes.iter()) {
            marks.push(Mark::Line {
                points: vec![(*x, *y), (x + w, *y), (x + w, y + h), (*x, y + h), (*x, *y)],
                width: 0.4,
                grey: 0.75,
            });
            let code = labels::content(p, my_prefix);
            let qr_side = (h - 16.0).min(w * 0.42);
            if let Some((size, dark)) = plenty_ui::qr::squares(&code) {
                marks.push(Mark::Squares {
                    x: x + 8.0,
                    y: y + (h - qr_side) / 2.0,
                    cell: qr_side / size.max(1) as f32,
                    size,
                    dark,
                });
            }
            let tx = x + qr_side + 16.0;
            let room = ((w - qr_side - 22.0) / 5.5) as usize;
            marks.push(text(
                tx,
                y + h / 2.0 - 10.0,
                12.0,
                true,
                0.0,
                &clip(&p.name, room),
            ));
            if !p.scientific.is_empty() {
                marks.push(text(
                    tx,
                    y + h / 2.0 + 4.0,
                    8.5,
                    false,
                    0.3,
                    &clip(&p.scientific, room + 6),
                ));
            }
            marks.push(text(
                tx,
                y + h / 2.0 + 17.0,
                8.0,
                false,
                0.45,
                &clip(&views::place(k, p, true), room + 6),
            ));
        }
        pages.push(Sheet { size: A4, marks });
    }
    write(&pages).map_err(|_| "The labels couldn't be made.".to_string())
}

/// What goes in the report.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Parts {
    /// Photos, first and latest.
    pub photos: bool,
    /// Measurements and the chart.
    pub growth: bool,
    /// Care: watering, feeding, on time.
    pub care: bool,
    /// Health checks and Diagnose.
    pub health: bool,
    /// Notes.
    pub notes: bool,
}

impl Default for Parts {
    fn default() -> Self {
        Parts {
            photos: true,
            growth: true,
            care: true,
            health: true,
            notes: false,
        }
    }
}

/// The report's file name.
pub fn report_name(p: &Plant, phone: &dyn Phone) -> String {
    let safe: String = p
        .name
        .chars()
        .map(|c| {
            if c.is_alphanumeric() || c == ' ' || c == '-' {
                c
            } else {
                ' '
            }
        })
        .collect();
    let d = jiff::Timestamp::from_millisecond(phone.now())
        .map(|t| t.to_zoned(tz(phone)).date())
        .unwrap_or_default();
    format!(
        "{} progress report {} {} {}.pdf",
        safe.trim(),
        d.day(),
        views::MONTHS
            .get(usize::try_from(d.month() - 1).unwrap_or(0))
            .unwrap_or(&""),
        d.year()
    )
}

/// The report's line: "1 June to 14 December 2026 · 6 updates, 31 photos".
pub fn report_line(p: &Plant, phone: &dyn Phone, from: i64, to: i64) -> String {
    let ups = progress::within(p, from, to);
    let photos: usize = ups.iter().map(|u| u.photos.len()).sum();
    let start = if from <= 0 { p.created } else { from };
    format!(
        "{} to {} · {} {}, {} {}",
        day_words(start, phone),
        day_words(to, phone),
        ups.len(),
        if ups.len() == 1 { "update" } else { "updates" },
        photos,
        if photos == 1 { "photo" } else { "photos" }
    )
}

struct Pages {
    done: Vec<Sheet>,
    marks: Vec<Mark>,
    y: f32,
}

impl Pages {
    fn page(&mut self) -> &mut Vec<Mark> {
        &mut self.marks
    }
    fn room(&mut self, need: f32) {
        if self.y + need > A4.1 - 60.0 {
            let marks = std::mem::take(&mut self.marks);
            self.done.push(Sheet { size: A4, marks });
            self.y = 50.0;
        }
    }
    fn line(&mut self, size: f32, bold: bool, grey: f32, t: &str) {
        self.room(size + 6.0);
        self.y += size + 4.0;
        let y = self.y;
        self.page()
            .push(text(40.0, y, size, bold, grey, &clip(t, 95)));
    }
    fn heading(&mut self, t: &str) {
        self.y += 10.0;
        self.line(13.0, true, 0.0, t);
        let y = self.y + 4.0;
        self.page().push(Mark::Line {
            points: vec![(40.0, y), (555.0, y)],
            width: 0.5,
            grey: 0.7,
        });
        self.y += 6.0;
    }
    fn finish(mut self) -> Vec<Sheet> {
        let marks = std::mem::take(&mut self.marks);
        self.done.push(Sheet { size: A4, marks });
        self.done
    }
}

/// The Progress report for a time (`from` 0: everything): the PDF, or why not.
pub fn report(
    k: &Kept,
    phone: &dyn Phone,
    p: &Plant,
    from: i64,
    to: i64,
    parts: Parts,
) -> Result<Vec<u8>, String> {
    let metric = views::units(k, phone).metric;
    let ups = progress::within(p, from, to);
    let mut d = Pages {
        done: Vec::new(),
        marks: Vec::new(),
        y: 40.0,
    };
    d.line(22.0, true, 0.0, &p.name);
    if !p.scientific.is_empty() {
        d.line(11.0, false, 0.35, &p.scientific);
    }
    d.line(10.0, false, 0.35, &views::place(k, p, true));
    d.y += 6.0;
    d.line(15.0, true, 0.0, "Progress report");
    d.line(10.0, false, 0.35, &report_line(p, phone, from, to));
    if parts.photos {
        let first = ups.iter().find(|u| !u.photos.is_empty());
        let last = ups.iter().rev().find(|u| !u.photos.is_empty());
        if let (Some(f), Some(l)) = (first, last) {
            d.room(220.0);
            let y = d.y + 12.0;
            let mut marks = Vec::new();
            for (i, u) in [f, l].iter().enumerate() {
                if i == 1 && f.id == l.id {
                    break;
                }
                let x = 40.0 + i as f32 * 262.0;
                if let Some(m) = u
                    .photos
                    .first()
                    .and_then(|n| photo_mark(k, n, x, y, 252.0, 190.0))
                {
                    marks.push(m);
                }
                marks.push(text(
                    x,
                    y + 204.0,
                    9.0,
                    false,
                    0.35,
                    &day_words(u.at, phone),
                ));
            }
            d.page().extend(marks);
            d.y = y + 212.0;
        }
    }
    if parts.growth {
        d.heading("Growth");
        let mut any = false;
        for m in Measure::ALL {
            if let Some((a, b, c)) = progress::change(p, m, from, to) {
                any = true;
                // one reading has nothing to compare with: just the reading
                let words = if progress::readings(p, m, from, to).len() >= 2 {
                    format!(
                        "{}: {} to {} ({})",
                        m.name(),
                        m.shown(a, metric),
                        m.shown(b, metric),
                        m.change(c, metric)
                    )
                } else {
                    format!("{}: {}", m.name(), m.shown(b, metric))
                };
                d.line(10.5, false, 0.0, &words);
            }
        }
        if !any {
            d.line(10.0, false, 0.35, "No measurements in this time.");
        }
        if let Some(m) = progress::chartable(p, from, to).first().copied() {
            let r = progress::readings(p, m, from, to);
            d.room(130.0);
            let (x0, y0, w, h) = (40.0, d.y + 12.0, 515.0, 110.0);
            let (t0, t1) = (r.first().map_or(0, |x| x.0), r.last().map_or(1, |x| x.0));
            let lo = r.iter().map(|x| x.1).fold(f64::INFINITY, f64::min);
            let hi = r.iter().map(|x| x.1).fold(f64::NEG_INFINITY, f64::max);
            let pts: Vec<(f32, f32)> = r
                .iter()
                .map(|(t, v)| {
                    let fx = if t1 > t0 {
                        (t - t0) as f32 / (t1 - t0) as f32
                    } else {
                        0.5
                    };
                    let fy = if hi > lo {
                        ((v - lo) / (hi - lo)) as f32
                    } else {
                        0.5
                    };
                    (x0 + fx * w, y0 + h - fy * h)
                })
                .collect();
            let page = d.page();
            page.push(Mark::Line {
                points: vec![(x0, y0 + h), (x0 + w, y0 + h)],
                width: 0.5,
                grey: 0.6,
            });
            page.push(Mark::Line {
                points: pts,
                width: 1.5,
                grey: 0.15,
            });
            page.push(text(
                x0,
                y0 - 2.0,
                8.0,
                false,
                0.4,
                &format!("{}: {}", m.name(), m.shown(hi, metric)),
            ));
            page.push(text(
                x0,
                y0 + h + 10.0,
                8.0,
                false,
                0.4,
                &m.shown(lo, metric),
            ));
            d.y = y0 + h + 16.0;
        }
    }
    if parts.care {
        d.heading("Care");
        let c = progress::care_counts(p, from, to, &tz(phone));
        let on_time = c
            .on_time_percent()
            .map(|x| format!(", {} on time ({x}%)", c.on_time))
            .unwrap_or_default();
        d.line(
            10.5,
            false,
            0.0,
            &format!("Watered {} times{on_time}", c.watered),
        );
        d.line(
            10.5,
            false,
            0.0,
            &format!(
                "Fed {} · turned {} · misted {} · skipped {}",
                c.fed, c.turned, c.misted, c.skipped
            ),
        );
    }
    if parts.health {
        d.heading("How it's been doing");
        let count = |h: Health| {
            ups.iter()
                .filter(|u| Health::of(&u.health) == Some(h))
                .count()
        };
        d.line(
            10.5,
            false,
            0.0,
            &format!(
                "Thriving {} · Doing OK {} · Struggling {}",
                count(Health::Thriving),
                count(Health::Ok),
                count(Health::Struggling)
            ),
        );
        for e in p
            .log
            .iter()
            .filter(|e| e.kind == kind::DIAGNOSE && e.at >= from && e.at <= to)
        {
            d.line(
                10.0,
                false,
                0.2,
                &format!("{}: {}", day_words(e.at, phone), e.text),
            );
        }
        for e in p
            .log
            .iter()
            .filter(|e| e.kind == kind::CHECK && e.at >= from && e.at <= to)
        {
            d.line(
                10.0,
                false,
                0.2,
                &format!("{}: follow-up checked", day_words(e.at, phone)),
            );
        }
    }
    d.heading("Every update");
    if ups.is_empty() {
        d.line(10.0, false, 0.35, "No progress updates in this time.");
    }
    for u in &ups {
        d.line(11.0, true, 0.0, &day_words(u.at, phone));
        d.line(10.0, false, 0.2, &progress::journal_line(u, metric));
        if !u.note.is_empty() {
            d.line(10.0, false, 0.2, &u.note);
        }
        if parts.photos && !u.photos.is_empty() {
            d.room(96.0);
            let y = d.y + 6.0;
            let mut marks = Vec::new();
            for (i, n) in u.photos.iter().take(5).enumerate() {
                if let Some(m) = photo_mark(k, n, 40.0 + i as f32 * 104.0, y, 96.0, 84.0) {
                    marks.push(m);
                }
            }
            d.page().extend(marks);
            d.y = y + 90.0;
        }
    }
    if parts.notes {
        d.heading("Notes");
        if !p.notes.is_empty() {
            d.line(10.0, false, 0.2, &p.notes);
        }
        for e in p
            .log
            .iter()
            .filter(|e| e.kind == kind::NOTE && e.at >= from && e.at <= to)
        {
            d.line(
                10.0,
                false,
                0.2,
                &format!("{}: {}", day_words(e.at, phone), e.text),
            );
        }
    }
    // the foot of every page
    let made = format!(
        "Made with Plenty Plants on {}",
        day_words(phone.now(), phone)
    );
    let mut pages = d.finish();
    let n = pages.len();
    for (i, s) in pages.iter_mut().enumerate() {
        s.marks
            .push(text(40.0, A4.1 - 30.0, 8.0, false, 0.45, &made));
        s.marks.push(text(
            500.0,
            A4.1 - 30.0,
            8.0,
            false,
            0.45,
            &format!("{} of {n}", i + 1),
        ));
    }
    write(&pages).map_err(|_| "The report couldn't be made.".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fake::Fake;

    #[test]
    fn labels_and_a_report() {
        let t = tempfile::tempdir().unwrap();
        let f = Fake::new(t.path().to_path_buf());
        let k = Kept::open(&f).unwrap();
        let mut p = Plant::new("p1", "Monstera", 0);
        p.scientific = "Monstera deliciosa".into();
        let ps: Vec<&Plant> = std::iter::repeat_n(&p, 16).collect();
        let pdf = labels(&k, &ps, None).unwrap();
        assert_eq!(plenty_pdf::page_count(&pdf), Some(2));
        let u = plants::model::Progress::from_json(
            &plants::json::object(
                r#"{"id":"u","at":1797000000000,"height":40,"health":"thriving"}"#,
            )
            .unwrap(),
            &mut String::new,
        );
        progress::save(&mut p, u, 1);
        let pdf = report(&k, &f, &p, 0, f.now(), Parts::default()).unwrap();
        assert_eq!(plenty_pdf::page_count(&pdf), Some(1));
        assert_eq!(
            report_name(&p, &f),
            "Monstera progress report 15 December 2026.pdf"
        );
    }
}
