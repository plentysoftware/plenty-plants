//! Reading JSON as forgivingly as 0.20.4 did (Android's `org.json` with `optString`, `optInt`, `optLong`,
//! `optDouble`, `optBoolean`): a missing field takes its default, a number written as words still counts, and outside
//! input never panics. Every record also keeps the fields this version doesn't know ([`rest`]), so a newer app's or a
//! newer server's fields survive a round trip here (Standard §9.2).

use serde_json::{Map, Value};

/// A JSON object, in its written order.
pub type Obj = Map<String, Value>;

/// The object in `text`, or None when it isn't one.
pub fn object(text: &str) -> Option<Obj> {
    match serde_json::from_str::<Value>(text) {
        Ok(Value::Object(o)) => Some(o),
        _ => None,
    }
}

/// `optString`: words as they are, a number or switch as its words, missing or null as `default`.
pub fn text_or(o: &Obj, key: &str, default: &str) -> String {
    match o.get(key) {
        None | Some(Value::Null) => default.to_string(),
        Some(Value::String(s)) => s.clone(),
        Some(Value::Number(n)) => n
            .as_i64()
            .map(|i| i.to_string())
            .unwrap_or_else(|| n.to_string()),
        Some(v) => v.to_string(),
    }
}

/// `optString` with "" as the default.
pub fn text(o: &Obj, key: &str) -> String {
    text_or(o, key, "")
}

fn as_f64(v: &Value) -> Option<f64> {
    match v {
        Value::Number(n) => n.as_f64(),
        Value::String(s) => s.trim().parse::<f64>().ok(),
        _ => None,
    }
}

fn as_whole(v: &Value) -> Option<i64> {
    match v {
        Value::Number(n) => n.as_i64().or_else(|| n.as_f64().map(cut)),
        Value::String(s) => {
            let t = s.trim();
            t.parse::<i64>()
                .ok()
                .or_else(|| t.parse::<f64>().ok().map(cut))
        }
        _ => None,
    }
}

/// A fraction cut toward zero, held inside what a whole number can be (NaN as 0).
fn cut(f: f64) -> i64 {
    if f.is_nan() {
        0
    } else {
        f.trunc().clamp(-9.0e18, 9.0e18) as i64
    }
}

/// `optLong(key, default)`.
pub fn long_or(o: &Obj, key: &str, default: i64) -> i64 {
    o.get(key).and_then(as_whole).unwrap_or(default)
}

/// `optLong(key)`.
pub fn long(o: &Obj, key: &str) -> i64 {
    long_or(o, key, 0)
}

/// `optInt(key, default)`: as `optLong`, kept within a 32-bit whole number.
pub fn int_or(o: &Obj, key: &str, default: i32) -> i32 {
    o.get(key)
        .and_then(as_whole)
        .map(|i| i.clamp(i64::from(i32::MIN), i64::from(i32::MAX)) as i32)
        .unwrap_or(default)
}

/// `optInt(key)`.
pub fn int(o: &Obj, key: &str) -> i32 {
    int_or(o, key, 0)
}

/// `optDouble(key, default)`; NaN and infinities count as missing.
pub fn double_or(o: &Obj, key: &str, default: f64) -> f64 {
    o.get(key)
        .and_then(as_f64)
        .filter(|f| f.is_finite())
        .unwrap_or(default)
}

/// A number that may be missing or `null` (progress measurements): None then.
pub fn maybe_double(o: &Obj, key: &str) -> Option<f64> {
    o.get(key).and_then(as_f64).filter(|f| f.is_finite())
}

/// `optBoolean(key)`: true, or the words "true" in any case.
pub fn boolean(o: &Obj, key: &str) -> bool {
    match o.get(key) {
        Some(Value::Bool(b)) => *b,
        Some(Value::String(s)) => s.eq_ignore_ascii_case("true"),
        _ => false,
    }
}

/// The object at `key`, if it is one.
pub fn obj<'a>(o: &'a Obj, key: &str) -> Option<&'a Obj> {
    o.get(key).and_then(Value::as_object)
}

/// The list at `key` (empty when missing or not a list).
pub fn list<'a>(o: &'a Obj, key: &str) -> &'a [Value] {
    o.get(key)
        .and_then(Value::as_array)
        .map(Vec::as_slice)
        .unwrap_or(&[])
}

/// The objects in the list at `key` (anything else left out).
pub fn objects<'a>(o: &'a Obj, key: &str) -> impl Iterator<Item = &'a Obj> {
    list(o, key).iter().filter_map(Value::as_object)
}

/// Each entry of the list at `key` as words (`optString(i)`), empty ones left out.
pub fn words(o: &Obj, key: &str) -> Vec<String> {
    list(o, key)
        .iter()
        .map(|v| match v {
            Value::String(s) => s.clone(),
            Value::Null => String::new(),
            other => other.to_string(),
        })
        .filter(|s| !s.is_empty())
        .collect()
}

/// The fields of `o` not named in `known`: kept and written back as they came.
pub fn rest(o: &Obj, known: &[&str]) -> Obj {
    o.iter()
        .filter(|(k, _)| !known.contains(&k.as_str()))
        .map(|(k, v)| (k.clone(), v.clone()))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn o(v: Value) -> Obj {
        v.as_object().cloned().unwrap()
    }

    #[test]
    fn forgiving_like_org_json() {
        let x = o(json!({"a": "4", "b": 7.9, "c": null, "d": "true", "e": 12, "f": "x"}));
        assert_eq!(int(&x, "a"), 4);
        assert_eq!(int(&x, "b"), 7);
        assert_eq!(long_or(&x, "c", 9), 9);
        assert!(boolean(&x, "d"));
        assert_eq!(text(&x, "e"), "12");
        assert_eq!(text(&x, "c"), "");
        assert_eq!(int_or(&x, "f", 25), 25);
        assert_eq!(double_or(&x, "missing", 1.5), 1.5);
        assert_eq!(maybe_double(&x, "c"), None);
    }

    #[test]
    fn unknown_fields_are_kept() {
        let x = o(json!({"id": "1", "new": [1, 2]}));
        let r = rest(&x, &["id"]);
        assert_eq!(r.get("new"), Some(&json!([1, 2])));
        assert!(!r.contains_key("id"));
    }
}
