//! Units as Settings › Format says (every Plenty app the same): °C or °F, millimetres or inches of rain, lux or
//! foot-candles, pots in cm or inches, water in ml or fluid ounces, measurements in cm or inches. Plants keeps
//! everything metric; this only changes what's shown (0.20.4's `Units`, and handover §8's progress units).

/// Rounds as Kotlin's `roundToInt` (half up, towards +∞), so every number shown is 0.20.4's.
fn round(f: f64) -> i64 {
    (f + 0.5).floor() as i64
}

/// A temperature in °C as the number shown (°C, or °F when `fahrenheit`).
pub fn deg(celsius: f64, fahrenheit: bool) -> i64 {
    if fahrenheit {
        round(celsius * 9.0 / 5.0 + 32.0)
    } else {
        round(celsius)
    }
}

/// Millimetres as inches, one decimal ("0.2").
pub fn inches(mm: f64) -> String {
    format!("{:.1}", mm / 25.4)
}

/// Rain in words ("6 mm" or "0.2 in").
pub fn rain(mm: f64, metric: bool) -> String {
    if metric {
        format!("{} mm", round(mm))
    } else {
        format!("{} in", inches(mm))
    }
}

/// A pot's width (kept in cm) as the number shown: cm, or whole inches (never 0) when Format isn't metric.
pub fn pot_number(cm: i32, metric: bool) -> i32 {
    if metric {
        cm
    } else {
        (round(f64::from(cm) / 2.54) as i32).max(1)
    }
}

/// A pot width someone typed (cm, or inches when Format isn't metric), in cm.
pub fn pot_cm(typed: i32, metric: bool) -> i32 {
    if metric {
        typed
    } else {
        round(f64::from(typed) * 2.54) as i32
    }
}

/// A pot's width in words ("18 cm" or "7 in").
pub fn pot(cm: i32, metric: bool) -> String {
    format!(
        "{} {}",
        pot_number(cm, metric),
        if metric { "cm" } else { "in" }
    )
}

/// Water for one watering (kept in ml) as the number shown: ml, or US fluid ounces (never 0).
pub fn water_number(ml: i32, metric: bool) -> i32 {
    if metric {
        ml
    } else {
        (round(f64::from(ml) / 29.5735) as i32).max(1)
    }
}

/// "About 250 ml each time" or "About 8 fl oz each time".
pub fn water(ml: i32, metric: bool) -> String {
    if metric {
        format!("About {} ml each time", water_number(ml, metric))
    } else {
        format!("About {} fl oz each time", water_number(ml, metric))
    }
}

/// A progress measurement (kept in cm, one decimal) as shown: "82 cm", "82.5 cm", or inches with one decimal.
pub fn length(cm: f64, metric: bool) -> String {
    if metric {
        format!("{} cm", one_decimal(cm))
    } else {
        format!("{} in", one_decimal(cm / 2.54))
    }
}

/// A change in a measurement ("+24 cm", "−3.5 cm", "+0 cm").
pub fn change(cm: f64, metric: bool) -> String {
    let shown = if metric { cm } else { cm / 2.54 };
    let sign = if shown < -0.04 { "−" } else { "+" };
    format!(
        "{sign}{} {}",
        one_decimal(shown.abs()),
        if metric { "cm" } else { "in" }
    )
}

/// A measurement someone typed (cm, or inches when Format isn't metric), in cm with one decimal.
pub fn typed_cm(typed: f64, metric: bool) -> f64 {
    let cm = if metric { typed } else { typed * 2.54 };
    (cm * 10.0).round() / 10.0
}

/// One decimal, without ".0" when whole.
pub fn one_decimal(f: f64) -> String {
    let r = (f * 10.0).round() / 10.0;
    if r.fract() == 0.0 {
        format!("{}", r as i64)
    } else {
        format!("{r:.1}")
    }
}

/// Light as shown: lux, or foot-candles when Format isn't metric ("1,800 lux", "167 fc").
pub fn light(lux: f64, metric: bool) -> String {
    if metric {
        format!("{} lux", thousands(round(lux)))
    } else {
        format!("{} fc", thousands(round(crate::model::foot_candles(lux))))
    }
}

fn thousands(n: i64) -> String {
    let s = n.abs().to_string();
    let mut out = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    if n < 0 {
        format!("-{out}")
    } else {
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // 0.20.4's Plants020Test.units
    #[test]
    fn temperatures_and_rain() {
        assert_eq!(deg(33.0, false), 33);
        assert_eq!(deg(33.0, true), 91);
        assert_eq!(deg(10.0, true), 50);
        assert_eq!(inches(6.0), "0.2");
        assert_eq!(inches(25.4), "1.0");
        assert_eq!(rain(14.0, true), "14 mm");
        assert_eq!(rain(6.0, false), "0.2 in");
    }

    // 0.20.4's Plants0201Test, every case
    #[test]
    fn pots_show_in_cm_or_whole_inches() {
        assert_eq!(pot_number(18, true), 18);
        assert_eq!(pot_number(18, false), 7);
        assert_eq!(pot_number(10, false), 4);
        assert_eq!(pot_number(50, false), 20);
        assert_eq!(pot_number(1, false), 1);
        assert_eq!(pot(18, false), "7 in");
    }

    #[test]
    fn typed_inches_are_kept_as_cm() {
        assert_eq!(pot_cm(18, true), 18);
        assert_eq!(pot_cm(7, false), 18);
        assert_eq!(pot_cm(12, false), 30);
        for inches in 2..=40 {
            assert_eq!(pot_number(pot_cm(inches, false), false), inches);
        }
    }

    #[test]
    fn water_shows_in_ml_or_fluid_ounces() {
        assert_eq!(water_number(250, true), 250);
        assert_eq!(water_number(250, false), 8);
        assert_eq!(water_number(10, false), 1);
        assert_eq!(water(250, true), "About 250 ml each time");
    }

    #[test]
    fn progress_measurements() {
        assert_eq!(length(82.0, true), "82 cm");
        assert_eq!(length(82.5, true), "82.5 cm");
        assert_eq!(length(25.4, false), "10 in");
        assert_eq!(change(24.0, true), "+24 cm");
        assert_eq!(change(-3.5, true), "−3.5 cm");
        assert_eq!(typed_cm(10.0, false), 25.4);
        assert_eq!(light(1800.0, true), "1,800 lux");
        assert_eq!(light(1800.0, false), "167 fc");
    }
}
