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
    /// Runs a background job soon (a sync after a change), on a network when `network`.
    fn run_job(&self, _job: &str, _network: bool) {}
    /// A line in the phone's log: ids and counts only, never a plant's name or words.
    fn log(&self, _line: &str) {}
}

/// The phone's time zone, as jiff knows it (UTC when the name isn't known).
pub fn tz(phone: &dyn Phone) -> jiff::tz::TimeZone {
    jiff::tz::TimeZone::get(&phone.zone()).unwrap_or(jiff::tz::TimeZone::UTC)
}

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
        let mut h = Sha256::new();
        h.update(&self.seed);
        h.update(self.now.to_le_bytes());
        h.update(n.to_le_bytes());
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
