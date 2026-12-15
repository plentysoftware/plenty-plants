//! Pot labels (0.20.4's `Labels`, handover §9.2): a QR code holding `plentyplants:plant?id=<plant id>&r=<record id>`,
//! printed 15 to an A4 sheet (3 across, 5 down). Old printed labels must keep opening their plant: by its id here,
//! by its record id on Plenty Connect, or (one of this phone's own) by the record id without this phone's prefix.

use crate::model::Plant;

/// The start of every label's words.
pub const SCHEME: &str = "plentyplants:plant";
/// Labels on a sheet: across, down.
pub const SHEET: (usize, usize) = (3, 5);

/// Words made safe in an address as Android's `Uri.encode` makes them.
pub fn uri_encode(s: &str) -> String {
    let mut out = String::new();
    for b in s.bytes() {
        if b.is_ascii_alphanumeric() || b"_-!.~'()*".contains(&b) {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

fn uri_decode(s: &str) -> String {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        let hex = |c: u8| (c as char).to_digit(16);
        match (
            b.get(i),
            b.get(i + 1).copied().and_then(hex),
            b.get(i + 2).copied().and_then(hex),
        ) {
            (Some(b'%'), Some(h), Some(l)) => {
                out.push((h * 16 + l) as u8);
                i += 3;
            }
            (Some(c), _, _) => {
                out.push(*c);
                i += 1;
            }
            (None, _, _) => break,
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// A label's words for a plant: its id, and its record id (its own on Plenty Connect, or this phone's prefix and its
/// id; none when not joined).
pub fn content(p: &Plant, my_prefix: Option<&str>) -> String {
    let r = if !p.remote.remote.is_empty() {
        p.remote.remote.clone()
    } else {
        my_prefix
            .map(|x| format!("{x}{}", p.id))
            .unwrap_or_default()
    };
    let mut s = format!("{SCHEME}?id={}", uri_encode(&p.id));
    if !r.is_empty() {
        s.push_str("&r=");
        s.push_str(&uri_encode(&r));
    }
    s
}

/// A scanned label's plant id and record id, or None when it isn't a Plenty Plants label.
pub fn read(text: &str) -> Option<(String, String)> {
    let rest = text.trim().strip_prefix(SCHEME)?;
    let query = rest.split_once('?').map(|(_, q)| q).unwrap_or("");
    let (mut id, mut r) = (String::new(), String::new());
    for pair in query.split('&') {
        let (k, v) = pair.split_once('=').unwrap_or((pair, ""));
        let v = uri_decode(&v.replace('+', " "));
        match k {
            "id" if id.is_empty() => id = v,
            "r" if r.is_empty() => r = v,
            _ => {}
        }
    }
    Some((id, r))
}

/// The plant a scanned label is for, among `plants`.
pub fn find<'a>(plants: &'a [Plant], text: &str, my_prefix: Option<&str>) -> Option<&'a Plant> {
    let (id, r) = read(text)?;
    plants
        .iter()
        .find(|p| !id.is_empty() && p.id == id)
        .or_else(|| {
            plants
                .iter()
                .find(|p| !r.is_empty() && p.remote.remote == r)
        })
        .or_else(|| {
            let own = my_prefix.and_then(|x| r.strip_prefix(x))?;
            plants.iter().find(|p| p.id == own)
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn labels_both_ways() {
        let mut p = Plant::new("3f2a9c1e-1111", "Monstera", 0);
        assert_eq!(content(&p, None), "plentyplants:plant?id=3f2a9c1e-1111");
        assert_eq!(
            content(&p, Some("dev123456789.")),
            "plentyplants:plant?id=3f2a9c1e-1111&r=dev123456789.3f2a9c1e-1111"
        );
        p.remote.remote = "other.x y".into();
        let text = content(&p, Some("dev."));
        assert_eq!(text, "plentyplants:plant?id=3f2a9c1e-1111&r=other.x%20y");
        assert_eq!(
            read(&text),
            Some(("3f2a9c1e-1111".into(), "other.x y".into()))
        );
        assert_eq!(read("https://example.org"), None);
    }

    #[test]
    fn old_labels_still_open_their_plant() {
        let mut here = Plant::new("s123", "From the server", 0);
        here.remote.remote = "phoneB.p9".into();
        let mine = Plant::new("p1", "Mine", 0);
        let plants = vec![here, mine];
        assert_eq!(
            find(&plants, "plentyplants:plant?id=p1", None)
                .unwrap()
                .name,
            "Mine"
        );
        // printed on phone B: its id means nothing here, its record id does
        assert_eq!(
            find(&plants, "plentyplants:plant?id=p9&r=phoneB.p9", None)
                .unwrap()
                .name,
            "From the server"
        );
        // printed here before a reinstall changed nothing: the prefix comes off
        assert_eq!(
            find(&plants, "plentyplants:plant?id=zz&r=mine.p1", Some("mine."))
                .unwrap()
                .name,
            "Mine"
        );
        assert!(find(&plants, "plentyplants:plant?id=nope", None).is_none());
    }
}
