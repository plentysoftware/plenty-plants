//! Plenty Plants' app logic, with no screens: what the Slint app (`crates/app`) and the shell's hooks (the daily
//! reminder and its buttons, the widget, background work) use, all testable on a computer through the Phone trait.
//!
//! - [`phone::Phone`]: everything the logic asks of the phone (the shell on Android, `fake` in tests).
//! - [`keep`]: what's kept in Plenty Core's store, and the app's own state beside it (`plants-app.json`);
//!   [`photos`]: photos in 0.20.4's `files/photos`.
//! - [`takeover`]: 0.20.4's files read once and moved in; the old files are only read.
//! - [`act`]: the changes people make (homes, spots, plants, care, progress, supplies, Away mode).
//! - [`views`]: what each screen shows, in words.
//! - [`sources`]: the sources per area, the keys sealed on this phone, the AI set-up; [`net`]: every web request.
//! - [`identify`]: Identify (the Iris identifier through `plenty-ml`, Pl@ntNet, the server, added sources) and
//!   Diagnose (the checker, the online checks, the AI write-up), kept as recent scans.
//! - [`outside`]: each home's weather, the town search, the soil sensors, Wikipedia and GBIF.
//! - [`remind`]: the daily reminder with All done and Snooze till tomorrow.
//! - [`connect`]: one round with Plenty Connect, photos by hash, leaving.
//! - [`devices`]: Sync with another device and through a folder (Plenty Core's runner).
//! - [`data`]: Your data (the zip both ways, CSVs, Send once), Backups, the settings file, What's stored.
//! - [`pdf`]: pot labels and the Progress report.
//! - [`pages`]: Plants' own Settings pages; [`widgets`]: the widget, shortcuts and tile.

#![cfg_attr(
    test,
    allow(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::panic,
        clippy::indexing_slicing
    )
)]

pub mod act;
pub mod connect;
pub mod data;
pub mod devices;
pub mod fake;
pub mod identify;
pub mod keep;
pub mod net;
pub mod outside;
pub mod pages;
pub mod pdf;
pub mod phone;
pub mod photos;
pub mod remind;
pub mod sources;
pub mod takeover;
pub mod views;
pub mod widgets;

/// The app colour (handover §3).
pub const BAR: u32 = 0x2D6A45;
/// The accent.
pub const ACCENT: u32 = 0xB04F2C;
/// The app's name in backups and the Keystore key.
pub const APP: &str = "plants";
/// The app's ID.
pub const APP_ID: &str = "org.plentysoftware.plants";
/// The version.
pub const VERSION: &str = "0.21.0";

/// A word: Plants' own names, else Plenty Core's (`words/core.json`).
pub fn w(key: &str) -> String {
    match key {
        "app_name" | "app_launcher_name" => "Plenty Plants".into(),
        "app_home_name" => "Plants".into(),
        _ => plenty_ui::words::word(key).to_string(),
    }
}

/// A word with its blanks filled (`%s`, `%1$s`, `%d`).
pub fn fill(key: &str, args: &[&str]) -> String {
    let mut s = w(key);
    for (i, a) in args.iter().enumerate() {
        s = s
            .replace(&format!("%{}$s", i + 1), a)
            .replace(&format!("%{}$d", i + 1), a);
    }
    for a in args {
        if let Some(at) = s.find("%s").or_else(|| s.find("%d")) {
            s.replace_range(at..at + 2, a);
        }
    }
    s
}
