//! Two tools' maths, as 0.20.4 worked them out (`ToolActivity.water()` and `repot()`): the water calculator (how much
//! and how often for a pot, a kind of plant and its light) and the repot checker (the signs, the verdict, the next
//! pot size).

use crate::model::Light;

/// The water calculator's pot sizes (cm across the top), as 0.20.4 offered them.
pub const POT_SIZES: [i32; 10] = [10, 12, 15, 18, 20, 25, 30, 35, 40, 50];

/// The water calculator's kinds of plant: (key, words), as 0.20.4 offered them.
pub const THIRSTS: [(&str, &str); 3] = [
    ("dry", "Succulent or cactus"),
    ("average", "Most leafy plants"),
    ("thirsty", "Thirsty (ferns, calatheas)"),
];

/// The repot checker's signs: (key, words). Roots out, circling and pushed up count twice.
pub const REPOT_SIGNS: [(&str, &str); 8] = [
    ("roots_out", "Roots out of the holes"),
    ("circling", "Roots circling the pot"),
    ("runs_through", "Water runs straight through"),
    ("dries_fast", "Dries out in a day or two"),
    ("tips", "Top-heavy, tips over"),
    ("slow", "Stopped growing in the growing season"),
    ("crust", "White crust on the mix"),
    ("pushed_up", "Pushing itself up out of the pot"),
];

/// The new pot sizes offered by "I've repotted it" (0: the same pot, fresh mix).
pub const NEW_POT_SIZES: [i32; 10] = [0, 12, 15, 18, 20, 25, 30, 35, 40, 50];

/// How much water (ml, to the nearest 10) and how often (days, 2 to 30) for a pot `pot_cm` across, a kind of plant
/// (`dry`, `average`, `thirsty`), its light and the season.
pub fn water(pot_cm: i32, thirst: &str, light: Option<Light>, warm: bool) -> (i32, i32) {
    // a pot about as tall as it is wide, a little narrower at the bottom
    let r = f64::from(pot_cm) / 2.0;
    let litres = std::f64::consts::PI * r * r * f64::from(pot_cm) * 0.8 / 1000.0;
    let share = match thirst {
        "dry" => 0.15,
        "thirsty" => 0.3,
        _ => 0.22,
    };
    let ml = (litres * 1000.0 * share / 10.0).round() as i32 * 10;
    let mut days: f64 = match thirst {
        "dry" => 14.0,
        "thirsty" => 4.0,
        _ => 7.0,
    };
    days *= match light {
        Some(Light::Low) => 1.5,
        Some(Light::Medium) => 1.2,
        Some(Light::Sun) => 0.8,
        _ => 1.0,
    };
    days *= if pot_cm <= 12 {
        0.8
    } else if pot_cm >= 30 {
        1.3
    } else {
        1.0
    };
    if !warm {
        days *= if thirst == "dry" { 2.0 } else { 1.5 };
    }
    (ml, (days.round() as i32).clamp(2, 30))
}

/// "Use for a plant": the plant's own (warm-season) watering days from the calculator's answer, putting back what
/// the cool season stretched.
pub fn water_base(every: i32, thirst: &str, warm: bool) -> i32 {
    if warm {
        every
    } else {
        let stretch = if thirst == "dry" { 2.0 } else { 1.5 };
        ((f64::from(every) / stretch).round() as i32).max(2)
    }
}

/// The repot checker's verdict.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Repot {
    /// "Not yet: it's happy in its pot".
    NotYet,
    /// "Soon: worth checking the roots".
    Soon,
    /// "Time to repot".
    Now,
}

impl Repot {
    /// Its words, as 0.20.4's.
    pub fn words(self) -> &'static str {
        match self {
            Repot::NotYet => "Not yet: it's happy in its pot",
            Repot::Soon => "Soon: worth checking the roots",
            Repot::Now => "Time to repot",
        }
    }
}

/// The verdict from the signs seen and the years in the same mix (two years or more count as a sign worth two).
pub fn repot(signs: &[&str], years: f64) -> Repot {
    let mut score: i32 = signs
        .iter()
        .map(|s| {
            if matches!(*s, "roots_out" | "circling" | "pushed_up") {
                2
            } else {
                1
            }
        })
        .sum();
    if years >= 2.0 {
        score += 2;
    }
    match score {
        s if s >= 3 => Repot::Now,
        s if s >= 1 => Repot::Soon,
        _ => Repot::NotYet,
    }
}

/// The next pot, about this many cm across: 2 cm up from a small pot, 5 cm from one 20 cm or more.
pub fn next_pot(now_cm: i32) -> i32 {
    now_cm + if now_cm < 20 { 2 } else { 5 }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn water_as_0204_worked_it_out() {
        // 18 cm, most leafy plants, medium light, warm: π·9²·18·0.8 = 3.664 l · 0.22 → 810 ml; 7 · 1.2 = 8.4 → 8
        assert_eq!(water(18, "average", Some(Light::Medium), true), (810, 8));
        // cool season stretches by half again
        assert_eq!(water(18, "average", Some(Light::Medium), false), (810, 13));
        // a small pot of a succulent in the sun: 14 · 0.8 · 0.8 = 8.96 → 9; cool doubles → 18
        assert_eq!(water(10, "dry", Some(Light::Sun), true).1, 9);
        assert_eq!(water(10, "dry", Some(Light::Sun), false).1, 18);
        // thirsty in a big pot: 4 · 1.3 = 5.2 → 5; never under 2 or over 30
        assert_eq!(water(30, "thirsty", Some(Light::Bright), true).1, 5);
        assert_eq!(water(12, "thirsty", Some(Light::Sun), true).1, 3);
        assert_eq!(water(50, "dry", Some(Light::Low), false).1, 30);
        assert_eq!(water(10, "thirsty", Some(Light::Sun), true).1, 3);
    }

    #[test]
    fn use_for_a_plant_keeps_warm_season_days() {
        assert_eq!(water_base(8, "average", true), 8);
        assert_eq!(water_base(13, "average", false), 9);
        assert_eq!(water_base(18, "dry", false), 9);
        assert_eq!(water_base(2, "average", false), 2);
    }

    #[test]
    fn repot_verdicts() {
        assert_eq!(repot(&[], 0.5), Repot::NotYet);
        assert_eq!(repot(&["crust"], 0.5), Repot::Soon);
        assert_eq!(repot(&["roots_out"], 0.5), Repot::Soon);
        assert_eq!(repot(&["roots_out", "tips"], 0.5), Repot::Now);
        assert_eq!(repot(&[], 2.1), Repot::Soon);
        assert_eq!(repot(&["slow"], 2.0), Repot::Now);
        assert_eq!(next_pot(15), 17);
        assert_eq!(next_pot(20), 25);
    }
}
