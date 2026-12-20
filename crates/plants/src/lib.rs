//! Plenty Plants' engine: the rules and the data, with no screens and no phone calls (design handover §8 and §9).
//!
//! It keeps 0.20.4's facts exactly: homes, spots and plants in its shapes (unknown fields kept), the care schedule
//! (seasons by climate, rain skips, hot days, soil sensors, snooze, skip, away), the care journal's 300 newest
//! entries, the care library and the tools' data, light bands and the climate guess, units by Format, identification
//! answers combined from every source in order, the takeover of 0.20.4's files, Plenty Connect's records
//! (`planthomes`, `plants`) and other-device sync's, the recycle bin's kinds, the app's own zip and Send once
//! (`PLENTYPLANTS1:`), pot labels (`plentyplants:plant?id=…&r=…`), and the settings with their rules. It adds the
//! rewrite's new rules (handover §6): progress updates with photos and measurements (in a new plant field,
//! `progress`, that 0.20.4 phones leave alone), the progress reminder (`progress`), the report's numbers, and CSV.
//! 0.20.4's own tests (`ModelTest`, `Plants020Test`, `Plants0201Test`) are Rust tests with the same inputs and
//! answers.
//!
//! ```
//! use plants::model::{Climate, Light};
//! assert_eq!(Climate::guess(-16.9), Climate::Tropical); // Cairns
//! assert_eq!(Light::of_lux(1800), Light::Medium);
//! ```

#![cfg_attr(
    test,
    allow(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::panic,
        clippy::indexing_slicing
    )
)]

pub mod bin;
pub mod care;
pub mod dates;
pub mod diagnose;
pub mod export;
pub mod identify;
pub mod json;
pub mod labels;
pub mod library;
pub mod model;
pub mod progress;
pub mod settings;
pub mod sync;
pub mod takeover;
pub mod tools;
pub mod units;
pub mod weather;
