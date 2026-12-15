//! What Plants' logic asks of the phone. On Android the app answers through Plenty Core's shell; in tests, [`Fake`]
//! answers and remembers what was asked. Everything has a harmless default.
//!
//! [`Fake`]: crate::fake::Fake

use std::cell::Cell;
use std::path::PathBuf;

use sha2::{Digest, Sha256};

/// The phone, as Plants' logic sees it.
pub trait Phone {
    /// Now, in ms since 1970.
    fn now(&self) -> i64;
    /// The phone's time zone (an IANA name, "Australia/Brisbane").
    fn zone(&self) -> String;
    /// Random bytes for new ids (the shell's random source; tests give fixed ones).
    fn seed(&self) -> Vec<u8>;
    /// The app's own folder (holding 0.20.4's `files/` and `shared_prefs/`), or None on a computer.
    fn app_dir(&self) -> Option<PathBuf>;
    /// Where the Rust app keeps its store (`files/rust` in the app's folder).
    fn data_dir(&self) -> Option<PathBuf> {
        self.app_dir().map(|d| d.join("files").join("rust"))
    }
    /// Where photos are (0.20.4's `files/photos`, kept where they are).
    fn photos_dir(&self) -> Option<PathBuf> {
        self.app_dir().map(|d| d.join("files").join("photos"))
    }
    /// Keeps a secret sealed on this phone (Plenty Core's `secret`): a key, an address, the sources people added.
    /// Never in a settings file, Transfer, an export or the server.
    fn keep_secret(&self, _name: &str, _value: &str) {}
    /// A secret kept with [`Phone::keep_secret`].
    fn secret(&self, _name: &str) -> Option<String> {
        None
    }
    /// Draws the Today's care widget again.
    fn widgets_changed(&self) {}
    /// Sets the icon's shortcuts.
    fn set_shortcuts(&self, _list: &[plenty_shell::shortcut::Shortcut]) {}
    /// Shows a notification (the daily reminder, shown now), with its buttons.
    fn show(&self, _notice: &crate::remind::Notice) {}
    /// Takes a notification away.
    fn hide(&self, _id: i32) {}
    /// Whether Plants may show notifications at all.
    fn notifications_allowed(&self) -> bool {
        true
    }
    /// Plans the reminders (the shell sets each with Android's alarms and shows it when it comes).
    fn plan_reminders(&self, _list: &[plenty_shell::remind::Reminder]) {}
    /// Runs a background job in `secs` seconds.
    fn run_later(&self, _job: &str, _secs: i64) {}
    /// Runs a background job every `minutes` (0: stops it).
    fn every(&self, _job: &str, _minutes: i64) {}
    /// The phone's country ("AU").
    fn country(&self) -> String {
        "AU".into()
    }
    /// The network (None on a computer without one, and in tests that don't give one).
    fn http(&self) -> Option<std::sync::Arc<dyn plenty_sync::http::Http>> {
        None
    }
    /// One of the app's own files inside the APK (the identifier's model).
    fn asset(&self, _name: &str) -> Option<Vec<u8>> {
        None
    }
    /// Runs a background job soon (a sync after a change), on a network when `network`.
    fn run_job(&self, _job: &str, _network: bool) {}
    /// A line in the phone's log: ids and counts only, never a plant's name or words.
    fn log(&self, _line: &str) {}
}

/// The phone's time zone, as jiff knows it (UTC when the name isn't known).
pub fn tz(phone: &dyn Phone) -> jiff::tz::TimeZone {
    jiff::tz::TimeZone::get(&phone.zone()).unwrap_or(jiff::tz::TimeZone::UTC)
}

static RUN: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// New ids (UUIDs, as 0.20.4's) from the phone's random source: each the SHA-256 of the seed, the moment and a count,
/// so two are never the same.
pub struct Ids {
    seed: Vec<u8>,
    now: i64,
    n: Cell<u64>,
}

impl Ids {
    /// Ids for this moment.
    pub fn new(phone: &dyn Phone) -> Ids {
        Ids {
            seed: phone.seed(),
            now: phone.now(),
            n: Cell::new(0),
        }
    }

    /// The next id, as a version-4 UUID.
    pub fn next(&self) -> String {
        let n = self.n.get();
        self.n.set(n + 1);
        // a count for the whole run too, so ids made in the same millisecond from the same seed still differ
        let run = RUN.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let mut h = Sha256::new();
        h.update(&self.seed);
        h.update(self.now.to_le_bytes());
        h.update(n.to_le_bytes());
        h.update(run.to_le_bytes());
        let mut b: [u8; 16] = [0; 16];
        b.copy_from_slice(h.finalize().get(..16).unwrap_or(&[0; 16]));
        b[6] = (b[6] & 0x0F) | 0x40;
        b[8] = (b[8] & 0x3F) | 0x80;
        let hex: String = b.iter().map(|x| format!("{x:02x}")).collect();
        format!(
            "{}-{}-{}-{}-{}",
            hex.get(0..8).unwrap_or(""),
            hex.get(8..12).unwrap_or(""),
            hex.get(12..16).unwrap_or(""),
            hex.get(16..20).unwrap_or(""),
            hex.get(20..32).unwrap_or("")
        )
    }

    /// A closure handing out ids (for the engine's readers).
    pub fn maker(&self) -> impl FnMut() -> String + '_ {
        move || self.next()
    }
}

/// Today on the phone.
pub fn today(phone: &dyn Phone) -> jiff::civil::Date {
    jiff::Timestamp::from_millisecond(phone.now())
        .map(|t| t.to_zoned(tz(phone)).date())
        .unwrap_or_default()
}

/// Minutes after midnight now, on the phone.
pub fn minutes(phone: &dyn Phone) -> i64 {
    jiff::Timestamp::from_millisecond(phone.now())
        .map(|t| {
            let z = t.to_zoned(tz(phone));
            i64::from(z.hour()) * 60 + i64::from(z.minute())
        })
        .unwrap_or(0)
}

/// The background jobs.
pub mod jobs {
    /// Plenty Connect's sync (soon after a change, and every so often).
    pub const SYNC: &str = "sync";
    /// A scheduled backup.
    pub const BACKUP: &str = "backup";
    /// Sync with your other devices and the folder.
    pub const OTHER: &str = "other_sync";
    /// The weather and sensors fetched before the daily reminder.
    pub const MORNING: &str = "morning";
}
