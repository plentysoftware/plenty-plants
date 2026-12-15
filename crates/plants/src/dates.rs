//! Calendar days in the phone's time zone, as 0.20.4 counted them (`Care.startOfDay` and `Care.days`): times are
//! milliseconds since 1970, a day starts at local midnight, and the days between two times are counted by calendar
//! day (half a day added before dividing, so a summer-time change doesn't lose one).

use jiff::tz::TimeZone;
use jiff::Timestamp;

/// A day in milliseconds.
pub const DAY: i64 = 86_400_000;

fn zoned(ms: i64, tz: &TimeZone) -> Option<jiff::Zoned> {
    Timestamp::from_millisecond(ms)
        .ok()
        .map(|t| t.to_zoned(tz.clone()))
}

/// Local midnight at the start of the day `ms` falls in.
pub fn start_of_day(ms: i64, tz: &TimeZone) -> i64 {
    zoned(ms, tz)
        .and_then(|z| z.start_of_day().ok())
        .map(|z| z.timestamp().as_millisecond())
        .unwrap_or(ms - ms.rem_euclid(DAY))
}

/// The last millisecond of the day `ms` falls in.
pub fn end_of_day(ms: i64, tz: &TimeZone) -> i64 {
    start_of_day(ms, tz) + DAY - 1
}

/// Days from `from` to `to` by calendar day (negative when `to` is earlier), as 0.20.4.
pub fn days(from: i64, to: i64, tz: &TimeZone) -> i64 {
    // Kotlin's division cuts toward zero
    (start_of_day(to, tz) - start_of_day(from, tz) + DAY / 2) / DAY
}

/// The month `ms` falls in, 1 (January) to 12.
pub fn month(ms: i64, tz: &TimeZone) -> i8 {
    zoned(ms, tz).map(|z| z.month()).unwrap_or(1)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn brisbane() -> TimeZone {
        TimeZone::get("Australia/Brisbane").unwrap()
    }

    // 0.20.4's ModelTest.days
    #[test]
    fn days_by_calendar_day() {
        let tz = brisbane();
        let a = start_of_day(1_765_800_000_000, &tz);
        assert_eq!(days(a, a + 3_600_000, &tz), 0);
        assert_eq!(days(a, a + 3 * DAY, &tz), 3);
        // backwards, 0.20.4's sum cuts toward zero after adding half a day: three days back counts as −2 (it only
        // happens with a time still to come, which 0.20.4 treated the same way)
        assert_eq!(days(a + 3 * DAY, a, &tz), -2);
        // 11 pm to 1 am the next day is a day
        assert_eq!(days(a + 23 * 3_600_000, a + 25 * 3_600_000, &tz), 1);
    }

    #[test]
    fn across_a_summer_time_change() {
        let tz = TimeZone::get("Australia/Sydney").unwrap();
        // 4 October 2026 is the day clocks go forward in Sydney (23 hours long)
        let sat = jiff::civil::date(2026, 10, 3)
            .at(9, 0, 0, 0)
            .to_zoned(tz.clone())
            .unwrap()
            .timestamp()
            .as_millisecond();
        assert_eq!(days(sat, sat + 2 * DAY, &tz), 2);
        assert_eq!(month(sat, &tz), 10);
    }
}
