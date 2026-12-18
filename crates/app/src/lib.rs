//! Plenty Plants in Rust (design handover 1.0.0): the screens wired to Plants' logic (`plants-logic`), the engine
//! (`plants`) and Plenty Core's pieces (`plenty-ui`, `plenty-shell`, `plenty-sync`, `plenty-ml`, `plenty-pdf`). What's
//! kept is shared with the shell's hooks (`kept`); the phone is reached only through [`AppPhone`].
//!
//! - this file: the phone, what's on screen, going back, Settings, the dialogs, Plenty Connect, App lock and the start;
//! - [`screens`]: Today, Plants, Scan, Tools, Switch to and a plant's screen;
//! - [`forms`]: every form as a full screen (a plant, a home, a spot, a supply, a progress update, Identify, Diagnose,
//!   a source, the AI set-up), one pinned Save that asks "Save your changes?";
//! - [`pages`]: Plants' own pages drawn from rows (the tools, results, Homes and spots, the report), the pickers, the
//!   light meter and Compare.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::{Arc, Mutex, OnceLock};

use plants::library::Library;
use plants_logic::keep::Kept;
use plants_logic::phone::{jobs, Phone};
use plants_logic::{fill, w, ACCENT, BAR};
use plenty_ui::settings::{ids, Page, Row, SyncNow, Value};
use plenty_ui::shared::{Ctx, Nav, Tapped};
use slint::{ComponentHandle, ModelRc, SharedString, VecModel};

// Slint's generated code isn't held to Plants' lints (it indexes and unwraps its own layout caches)
#[allow(
    clippy::all,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::panic,
    missing_docs
)]
mod ui {
    slint::include_modules!();
}
pub use ui::*;

plenty_ui::slint_glue!(PlantsWindow, app_icon);
plenty_ui::colour_glue!(PlantsWindow, 6);
plenty_ui::lock_glue!(PlantsWindow);
// Join Plenty Connect, the one join flow (Plenty Core 0.33.0): `join_open`, `join_back`, `join_close`
plenty_ui::join_glue!(PlantsWindow);

#[cfg(target_os = "android")]
mod android;
mod forms;
pub mod kept;
mod othersync;
mod pages;
mod screens;

/// The care library, read once.
pub fn lib() -> &'static Library {
    static LIB: OnceLock<Library> = OnceLock::new();
    LIB.get_or_init(Library::built_in)
}

/// Plants' own icons (`ui/icons`, converted from 0.20.4's drawings), by name.
pub(crate) fn app_icon(name: &str) -> Option<&'static [u8]> {
    Some(match name {
        "pl-ai" => include_bytes!("../ui/icons/pl-ai.svg"),
        "pl-away" => include_bytes!("../ui/icons/pl-away.svg"),
        "pl-box" => include_bytes!("../ui/icons/pl-box.svg"),
        "pl-bug" => include_bytes!("../ui/icons/pl-bug.svg"),
        "pl-calendar" => include_bytes!("../ui/icons/pl-calendar.svg"),
        "pl-cutting" => include_bytes!("../ui/icons/pl-cutting.svg"),
        "pl-diagnose" => include_bytes!("../ui/icons/pl-diagnose.svg"),
        "pl-family" => include_bytes!("../ui/icons/pl-family.svg"),
        "pl-feed" => include_bytes!("../ui/icons/pl-feed.svg"),
        "pl-heart-leaf" => include_bytes!("../ui/icons/pl-heart-leaf.svg"),
        "pl-home" => include_bytes!("../ui/icons/pl-home.svg"),
        "pl-identify" => include_bytes!("../ui/icons/pl-identify.svg"),
        "pl-mist" => include_bytes!("../ui/icons/pl-mist.svg"),
        "pl-note" => include_bytes!("../ui/icons/pl-note.svg"),
        "pl-photo" => include_bytes!("../ui/icons/pl-photo.svg"),
        "pl-plants" => include_bytes!("../ui/icons/pl-plants.svg"),
        "pl-pot" => include_bytes!("../ui/icons/pl-pot.svg"),
        "pl-qr" => include_bytes!("../ui/icons/pl-qr.svg"),
        "pl-rain" => include_bytes!("../ui/icons/pl-rain.svg"),
        "pl-rotate" => include_bytes!("../ui/icons/pl-rotate.svg"),
        "pl-ruler" => include_bytes!("../ui/icons/pl-ruler.svg"),
        "pl-scan" => include_bytes!("../ui/icons/pl-scan.svg"),
        "pl-sensor" => include_bytes!("../ui/icons/pl-sensor.svg"),
        "pl-shield" => include_bytes!("../ui/icons/pl-shield.svg"),
        "pl-sources" => include_bytes!("../ui/icons/pl-sources.svg"),
        "pl-sun" => include_bytes!("../ui/icons/pl-sun.svg"),
        "pl-today" => include_bytes!("../ui/icons/pl-today.svg"),
        "pl-tools" => include_bytes!("../ui/icons/pl-tools.svg"),
        "pl-water" => include_bytes!("../ui/icons/pl-water.svg"),
        "pl-weather" => include_bytes!("../ui/icons/pl-weather.svg"),
        "pl-weed" => include_bytes!("../ui/icons/pl-weed.svg"),
        "pl-wishlist" => include_bytes!("../ui/icons/pl-wishlist.svg"),
        _ => return None,
    })
}

/// An icon (Plants' own, else Plenty Core's) as Slint shows it.
pub(crate) fn icon(name: &str) -> slint::Image {
    app_icon(name)
        .or_else(|| plenty_ui::icons::svg(name))
        .and_then(|b| slint::Image::load_from_svg_data(b).ok())
        .unwrap_or_default()
}

/// The app's own icon, for the Settings main page's header card.
const APP_ICON: &[u8] = include_bytes!("../../../docs/icon.svg");

/// A file picked or handed in: its bytes, its name and its type.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Picked {
    /// What's in it.
    pub bytes: Vec<u8>,
    /// Its name ("plants.zip"), or "".
    pub name: String,
    /// Its type, or "".
    pub mime: String,
}

/// A picked address or scanned code, or None.
pub type GotText = Box<dyn FnOnce(Option<String>) + Send>;

/// What the screens need from the phone besides what Plants' logic needs (the shell on Android).
pub trait AppPhone: Phone {
    /// Opens a link (the privacy policy, feedback, Help, Wikipedia, the ASPCA list).
    fn open_link(&self, _url: &str) {}
    /// Is this app genuine? From how it's signed (None: the phone didn't say).
    fn genuine(&self) -> Option<bool> {
        None
    }
    /// Join Plenty Connect's phone side (Plenty Core 0.33.0's `ShellJoin`): `join` is the app's own join, given a
    /// link and whether to join straight away; `syncs` what the app syncs. None off a phone.
    fn join_host(
        &self,
        _syncs: Vec<String>,
        _join: Box<dyn Fn(plenty_sync::link::JoinLink, bool) -> Result<(), String>>,
    ) -> Option<Rc<dyn plenty_ui::join_start::Host>> {
        None
    }
    /// Send feedback's details: the app's version, Android's and the phone's model, as the form shows them.
    fn feedback_details(&self) -> String {
        String::new()
    }
    /// Asks Android to add the Identify tile: Some(true) added or there, Some(false) not, None can't ask (Android 12
    /// and older: say how).
    fn request_tile(&self, then: Box<dyn FnOnce(Option<bool>) + Send>) {
        then(None)
    }
    /// One of Android's own settings pages (`notifications`, `app`, `accessibility`).
    fn open_system(&self, _page: &str) {}
    /// Hide from screenshots.
    fn secure_screen(&self, _on: bool) {}
    /// Starts noticing screenshot tries.
    fn watch_screenshots(&self) {}
    /// A screenshot was tried since last asked.
    fn screenshot_tried(&self) -> bool {
        false
    }
    /// The phone can say when a screenshot is tried.
    fn can_notice_screenshots(&self) -> bool {
        false
    }
    /// The first day of the week from the phone's calendar.
    fn first_day(&self, _country: Option<&str>) -> Option<i32> {
        None
    }
    /// The 24-hour clock on the phone.
    fn phone_24(&self) -> Option<bool> {
        None
    }
    /// Android's version, for feedback.
    fn android(&self) -> String {
        String::new()
    }
    /// Copies text.
    fn copy(&self, _text: &str) {}
    /// Android's share sheet with words.
    fn share_text(&self, _title: &str, _words: &str) {}
    /// Android's share sheet with files: (name, type, bytes) each.
    fn share_files(&self, _files: &[(String, String, Vec<u8>)]) -> Result<(), String> {
        Err(w("plenty_move_failed"))
    }
    /// A PDF to print, save or send (the share sheet).
    fn print_pdf(&self, _name: &str, _bytes: &[u8]) -> Result<(), String> {
        Err(w("plenty_move_failed"))
    }
    /// Saves a file where the person picks; `then` hears whether it was written.
    fn save_file(
        &self,
        _name: &str,
        _mime: &str,
        _bytes: Vec<u8>,
        then: Box<dyn FnOnce(bool) + Send>,
    ) {
        then(false);
    }
    /// Opens one file the person picks, of this type.
    fn pick_file(&self, _mime: &str, then: Box<dyn FnOnce(Option<Picked>) + Send>) {
        then(None);
    }
    /// A photo from the phone's camera app (Take a photo): its bytes.
    fn take_photo(&self, then: Box<dyn FnOnce(Option<Vec<u8>>) + Send>) {
        then(None);
    }
    /// Up to five photos from the phone (Your photos).
    fn take_photos(&self, then: Box<dyn FnOnce(Vec<Vec<u8>>) + Send>) {
        then(Vec::new());
    }
    /// Picks a folder (kept across restarts): its address.
    fn pick_folder(&self, then: GotText) {
        then(None);
    }
    /// Scans a QR code with the camera.
    fn scan_code(&self, _prompt: &str, then: GotText) {
        then(None);
    }
    /// Android's fingerprint prompt for App lock: 1 recognised, 0 cancelled, -1 none set up.
    fn ask_fingerprint(&self, then: Box<dyn FnOnce(i32) + Send>) {
        then(-1);
    }
    /// Asks for a permission (`notifications`, `camera`).
    fn ask(&self, _permission: &str) {}
    /// Whether the camera is allowed.
    fn camera_allowed(&self) -> bool {
        false
    }
    /// Asks the home screen to place the widget; false when it can't.
    fn add_widget(&self) -> bool {
        false
    }
    /// The light sensor: None when the phone has none; on, its latest reading (lux) when it has one; off, stops it.
    fn light(&self, _on: bool) -> Option<Option<f32>> {
        None
    }
    /// Android handed the open app a new intent (a shortcut) since this was last asked.
    fn new_opening(&self) -> Option<Option<String>> {
        None
    }
    /// The backup password is set.
    fn has_backup_password(&self) -> bool {
        false
    }
    /// Sets (or with None clears) the backup password.
    fn set_backup_password(&self, _password: Option<&str>) -> Result<(), String> {
        Err(w("plenty_move_failed"))
    }
    /// A backup into a picked folder: the newest `keep` stay.
    fn backup_into(
        &self,
        _tree: &str,
        _bytes: &[u8],
        _name: &str,
        _local: &str,
        _keep: usize,
    ) -> Result<(), String> {
        Err(w("plenty_backups_nowhere"))
    }
    /// This phone's Wi-Fi address and the app's package, for sending over the Wi-Fi.
    fn nearby(&self) -> Option<(String, String)> {
        None
    }
    /// This phone's name ("Pixel 9a").
    fn device_name(&self) -> String {
        "Phone".into()
    }
    /// Plenty Connect's client (None on a computer).
    fn client(&self) -> Option<Arc<plenty_sync::Client>> {
        None
    }
    /// Another Plenty app on this phone that's joined: its package and what it says.
    fn joined_here(&self) -> Option<(String, plenty_sync::family::Status)> {
        None
    }
    /// A join link for Plants from another joined Plenty app on this phone.
    fn code_from(&self, _package: &str) -> Result<plenty_sync::link::JoinLink, String> {
        Err(w("plenty_connect_bad_link"))
    }
    /// Other ways to sync's place; None on a computer.
    fn sync_keep(&self) -> Option<Arc<plenty_sync::phone::keep::Keep>> {
        None
    }
    /// One sync with your other devices and the folder, away from the screen.
    fn other_sync(
        &self,
        _listen_ms: i64,
        _manual: bool,
        then: Box<dyn FnOnce(plenty_sync::phone::runner::Ran) + Send>,
    ) {
        then(plenty_sync::phone::runner::Ran::default());
    }
    /// Pairs with another device.
    fn pair(
        &self,
        _scanned: Option<String>,
        _show: Box<dyn Fn(String) + Send + Sync>,
        _check: Box<dyn Fn(String, String) -> bool + Send + Sync>,
        _stop: Arc<std::sync::atomic::AtomicBool>,
        then: Box<dyn FnOnce(Result<String, plenty_sync::phone::runner::PairProblem>) + Send>,
    ) {
        then(Err(plenty_sync::phone::runner::PairProblem::NoWifi));
    }
    /// Pairings in Plants' sister apps on this phone that this one hasn't got.
    fn pair_offers(
        &self,
        _mine: Vec<String>,
        then: Box<dyn FnOnce(Vec<plenty_sync::family::PairOffer>) + Send>,
    ) {
        then(Vec::new());
    }
    /// The other Plenty apps here that use the pairing `id`.
    fn pair_used_by(&self, _id: String, then: Box<dyn FnOnce(Vec<String>) + Send>) {
        then(Vec::new());
    }
    /// Unpairs `id` in every Plenty app here.
    fn unpair_everywhere(&self, _id: String) {}
    /// Stops syncing through the folder.
    fn stop_folder(&self) {}
    /// Another app's name on the screen, from its package.
    fn app_label(&self, _package: &str) -> Option<String> {
        None
    }
}

/// Shows a QR code to scan (pairing), with Done to close it.
fn show_code(win: &PlantsWindow, title: &str, link: &str, hint: &str) {
    win.set_so_title(title.into());
    let qr = plenty_ui::qr::rgba(link, 6);
    win.set_so_has_code(qr.is_some());
    if let Some((wd, ht, px)) = qr {
        let buf = slint::SharedPixelBuffer::<slint::Rgba8Pixel>::clone_from_slice(&px, wd, ht);
        win.set_so_code(slint::Image::from_rgba8(buf));
    }
    win.set_so_code_label(w("plenty_sync_pair_title").into());
    win.set_so_line(hint.into());
    win.set_so_another(w("plenty_done").into());
    win.set_so_done(w("cancel").into());
    win.set_dialog(13);
}

/// Where Back goes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Place {
    /// The tabs.
    Tabs,
    /// A plant's screen.
    Plant(String),
    /// One of Plants' pages.
    Page(String),
    /// Settings.
    Settings,
}

/// What Undo brings back: (collection, id) from the bin.
pub(crate) type Undo = Vec<(String, String)>;

/// What's on screen besides what's kept.
pub(crate) struct Ui {
    pub(crate) k: Arc<Mutex<Kept>>,
    pub(crate) nav: Nav,
    pub(crate) places: Vec<Place>,
    pub(crate) here: Place,
    /// The search on Today and Plants, and each tab's chip.
    pub(crate) query: String,
    pub(crate) spot_chip: usize,
    pub(crate) plant_chip: usize,
    /// Today's tasks and cards as shown, and Plants' tiles.
    pub(crate) shown_tasks: Vec<(String, plants::model::Task)>,
    pub(crate) shown_cards: Vec<String>,
    pub(crate) shown_done: Vec<String>,
    pub(crate) shown_tiles: Vec<String>,
    pub(crate) shown_scans: Vec<String>,
    pub(crate) spot_ids: Vec<String>,
    /// The plant on screen, and what its sections hold.
    pub(crate) plant: String,
    pub(crate) plant_photos: Vec<String>,
    pub(crate) strip: Vec<String>,
    pub(crate) journal: Vec<(String, bool)>,
    pub(crate) family: Vec<String>,
    pub(crate) care: Vec<plants::model::Task>,
    pub(crate) chart: usize,
    pub(crate) compare: (usize, usize),
    pub(crate) form: Option<forms::Form>,
    pub(crate) page: Option<pages::Open>,
    pub(crate) picking: Option<pages::Picking>,
    pub(crate) light: pages::Meter,
    pub(crate) viewer: Vec<String>,
    pub(crate) viewer_at: usize,
    pub(crate) undo: Option<Undo>,
    pub(crate) choosing: Option<(String, Vec<String>)>,
    pub(crate) confirming: Option<String>,
    pub(crate) text_for: String,
    pub(crate) menu_for: String,
    pub(crate) menu_values: Vec<String>,
    pub(crate) country: String,
    pub(crate) ss_back: i32,
    pub(crate) pdate: plenty_ui::pick::Date,
    pub(crate) ptime: plenty_ui::pick::Time,
    pub(crate) date_for: String,
    pub(crate) join_link: Option<plenty_sync::link::JoinLink>,
    pub(crate) pass_for: String,
    pub(crate) sync_now: SyncNow,
    pub(crate) welcome: Option<(String, plenty_sync::family::Status)>,
    pub(crate) first_day: std::cell::Cell<Option<i32>>,
    /// Is this app genuine? (About), asked once at the start.
    pub(crate) genuine: Option<bool>,
    /// The plant page's own web pages ("Read on …"), their addresses.
    pub(crate) links: Vec<String>,
    pub(crate) thumbs: HashMap<String, slint::Image>,
    /// Identify's and Diagnose's last answers (for the results' buttons).
    pub(crate) found: Option<plants_logic::identify::Found>,
    pub(crate) found_photos: Vec<String>,
    pub(crate) diagnosed: Option<(plants::diagnose::Report, Option<String>, String)>,
}

impl Ui {
    pub(crate) fn t(&self) -> std::sync::MutexGuard<'_, Kept> {
        kept::lock(&self.k)
    }

    pub(crate) fn region(&self, phone: &dyn AppPhone) -> plenty_ui::region::Region {
        let r = plenty_ui::region::Region::new(
            self.t().state.shared.region.clone(),
            &self.country,
            None,
            phone.phone_24(),
        );
        let day = if r.follows_phone() {
            phone.first_day(None)
        } else {
            phone.first_day(Some(r.country()))
        };
        let r = r.with_phone_first_day(day);
        self.first_day.set(Some(r.defaults().first_day));
        r
    }

    pub(crate) fn joined(phone: &dyn AppPhone) -> bool {
        phone.client().is_some_and(|c| c.is_joined())
    }

    /// Your name in the journal.
    pub(crate) fn me(&self, phone: &dyn AppPhone) -> String {
        let name = phone
            .client()
            .filter(|c| c.is_joined())
            .and_then(|c| c.person_name());
        plants_logic::act::my_name(&self.t(), name)
    }

    fn ctx(&self, phone: &dyn AppPhone) -> Ctx {
        let t = self.t();
        Ctx {
            app: plants_logic::pages::app(),
            bar: BAR,
            accent: ACCENT,
            phone_country: self.country.clone(),
            today: today(),
            licence: "GPL-3.0".into(),
            credits: plants_logic::pages::credits(),
            internet: true,
            your_data: plants_logic::pages::your_data(),
            lock: (t.state.lock.on, t.state.lock.after_ms),
            online: plants_logic::pages::online(&t, phone),
            phone_first_day: self.first_day.get(),
            privacy: self.privacy(phone),
        }
    }

    /// The privacy round's pieces Plants turns on, Is this app genuine? and What this app sent (Plenty Core 0.33.0's
    /// `privacy_round`).
    fn privacy(&self, _phone: &dyn AppPhone) -> plenty_ui::privacy::Privacy {
        privacy_now(self.genuine, now_ms(), 0)
    }

    /// A photo as a small picture for a list (kept while the app's open).
    pub(crate) fn thumb(&mut self, name: &str) -> Option<slint::Image> {
        if name.is_empty() {
            return None;
        }
        if let Some(i) = self.thumbs.get(name) {
            return Some(i.clone());
        }
        let bytes = self.t().photo_bytes(name)?;
        let img = picture_image(&bytes, 320)?;
        if self.thumbs.len() > 400 {
            self.thumbs.clear();
        }
        self.thumbs.insert(name.to_string(), img.clone());
        Some(img)
    }

    /// A photo as a big picture.
    pub(crate) fn picture(&self, name: &str) -> Option<slint::Image> {
        let bytes = self.t().photo_bytes(name)?;
        picture_image(&bytes, 1600)
    }
}

#[cfg(target_os = "android")]
fn privacy_now(genuine: Option<bool>, now: i64, offset: i64) -> plenty_ui::privacy::Privacy {
    plenty_shell::privacy_round::privacy(plants_logic::pages::pieces(), genuine, now, offset)
}

#[cfg(not(target_os = "android"))]
fn privacy_now(genuine: Option<bool>, now: i64, offset: i64) -> plenty_ui::privacy::Privacy {
    plenty_ui::privacy::Privacy {
        pieces: plants_logic::pages::pieces(),
        genuine,
        sent: Vec::new(),
        now: (now, offset),
    }
}

/// The privacy round's switches for the whole app (Plenty Core 0.33.0's `privacy_round`): offline mode and the proxy
/// (the identifier online, the weather, the care sources), What this app sent, Share privately and plain names
/// (Plenty Core's `share_files` applies them). At the start, when they change, and before a job run without the app
/// open. A proxy that can't be used is refused and its problem given back.
#[cfg(target_os = "android")]
pub(crate) fn apply_privacy(
    shared: &plenty_ui::shared::Shared,
    dir: Option<&std::path::Path>,
) -> Option<String> {
    plenty_shell::privacy_round::start(
        dir.map(std::path::Path::to_path_buf),
        plants_logic::pages::pieces(),
    );
    plenty_shell::privacy_round::apply(shared)
}

#[cfg(not(target_os = "android"))]
pub(crate) fn apply_privacy(
    shared: &plenty_ui::shared::Shared,
    _dir: Option<&std::path::Path>,
) -> Option<String> {
    plenty_sync::outside::set(shared.offline, &shared.proxy)
        .err()
        .map(|e| e.to_string())
}

/// What this app sent's Clear this list, answered by Plenty Core's privacy round: true when it was that.
#[cfg(target_os = "android")]
fn privacy_action(id: &str) -> bool {
    plenty_shell::privacy_round::action(id)
}

#[cfg(not(target_os = "android"))]
fn privacy_action(_id: &str) -> bool {
    false
}

/// The app's window, state and phone, for the join flow's answers (they come later, from Plenty Core's page).
type AppParts = (slint::Weak<PlantsWindow>, Rc<RefCell<Ui>>, Rc<dyn AppPhone>);

thread_local! {
    static APP: RefCell<Option<AppParts>> = const { RefCell::new(None) };
}

/// Runs `f` with the window, the state and the phone (when the app is open and the state isn't busy).
pub(crate) fn with_app(f: impl FnOnce(&PlantsWindow, &mut Ui, &dyn AppPhone) + 'static) {
    let parts = APP.with(|a| a.borrow().clone());
    let Some((weak, st, phone)) = parts else {
        return;
    };
    let Some(win) = weak.upgrade() else { return };
    let Ok(mut s) = st.try_borrow_mut() else {
        return;
    };
    f(&win, &mut s, phone.as_ref());
}

/// Join Plenty Connect (Plenty Core 0.33.0's one join flow), from first open and Settings › Plenty Connect: "Use
/// Plenty Connect?" when another Plenty app here is joined, else Scan the QR code and Paste a join link. A scanned or
/// pasted link comes to Plants' join screen; "Yes, use Plenty Connect" joins straight away.
pub(crate) fn open_join(win: &PlantsWindow, phone: &dyn AppPhone) {
    let syncs = vec![
        "Homes and spots".to_string(),
        "Plants and their care".into(),
        "Plants' settings".into(),
    ];
    let join_fn: Box<dyn Fn(plenty_sync::link::JoinLink, bool) -> Result<(), String>> =
        Box::new(|link, now| {
            let _ = slint::invoke_from_event_loop(move || {
                with_app(move |win, st, phone| {
                    if now {
                        let first = !st.t().state.welcomed;
                        st.join_link = Some(link.clone());
                        join(win, phone, link, None, first);
                    } else {
                        start_link(win, st, phone, link);
                    }
                });
            });
            Ok(())
        });
    if let Some(host) = phone.join_host(syncs, join_fn) {
        join_open(win, host);
    }
}

/// Help's screen and Send feedback's (Plenty Core 0.33.0's HelpScreen and FeedbackScreen).
const HELP_SCREEN: i32 = 19;
const FEEDBACK_SCREEN: i32 = 20;

/// Help: Plants' questions, then the family's (Plenty Core 0.33.0's HelpScreen).
fn open_help(win: &PlantsWindow) {
    let own = vec![
        (
            "How does Plants know when to water?".to_string(),
            "From the plant's care (the care library, or what you set), the season, rain where the home is, a hot day, and a soil sensor if you have one. Done, Skip and Snooze move it on.".to_string(),
        ),
        (
            "How does Identify a plant work?".to_string(),
            "A picture is checked on the phone first (no internet needed). If you've added Pl@ntNet, Plant.id or your own server in Sources and AI, Plants can ask them too, and says which answered.".to_string(),
        ),
        (
            "Is my plant safe for pets and kids?".to_string(),
            "A plant's page says if it's toxic, and Tools › Pet and kid safety lists what to watch for, with the Poisons Information Centre's number (13 11 26). In an emergency, call 000.".to_string(),
        ),
    ];
    let items: Vec<HelpItem> = plenty_ui::help::items(&own)
        .into_iter()
        .map(|(q, a)| HelpItem {
            question: q.into(),
            answer: a.into(),
        })
        .collect();
    win.set_help_items(ModelRc::new(VecModel::from(items)));
    win.set_screen(HELP_SCREEN);
}

pub(crate) fn now_ms() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

/// The phone's time zone name, noted at start (`run`): jiff's own "system" zone is UTC on Android.
static ZONE: OnceLock<String> = OnceLock::new();

fn today() -> (i32, u32, u32) {
    let d = today_date();
    (i32::from(d.year()), d.month() as u32, d.day() as u32)
}

/// Today on the phone.
pub(crate) fn today_date() -> jiff::civil::Date {
    let tz = ZONE
        .get()
        .and_then(|z| jiff::tz::TimeZone::get(z).ok())
        .unwrap_or_else(jiff::tz::TimeZone::system);
    jiff::Timestamp::from_millisecond(now_ms())
        .map(|t| t.to_zoned(tz).date())
        .unwrap_or_default()
}

pub(crate) fn strings(v: Vec<String>) -> ModelRc<SharedString> {
    ModelRc::new(VecModel::from(
        v.into_iter().map(SharedString::from).collect::<Vec<_>>(),
    ))
}

/// A message at the foot (no Undo).
pub(crate) fn say(win: &PlantsWindow, text: Option<String>) {
    if let Some(t) = text.filter(|t| !t.is_empty()) {
        win.set_can_undo(false);
        win.set_message(t.into());
    }
}

/// A message with Undo (something went in the bin).
pub(crate) fn say_undo(win: &PlantsWindow, st: &mut Ui, text: &str, undo: Undo) {
    st.undo = Some(undo);
    win.set_can_undo(true);
    win.set_message(text.into());
}

/// Opens a menu of (words, value, red) for `what`.
pub(crate) fn menu(
    win: &PlantsWindow,
    st: &mut Ui,
    what: &str,
    items: Vec<(String, String, bool)>,
) {
    let m: Vec<MenuItem> = items
        .iter()
        .map(|(t, _, danger)| MenuItem {
            title: t.clone().into(),
            line: SharedString::new(),
            ticked: false,
            danger: *danger,
        })
        .collect();
    st.menu_for = what.into();
    st.menu_values = items.into_iter().map(|(_, v, _)| v).collect();
    win.set_menu_items(ModelRc::new(VecModel::from(m)));
    win.set_menu_at_action(false);
    win.set_menu(1);
}

/// A choice dialog of (value, words) for `what`, with `now` chosen.
pub(crate) fn choose(
    win: &PlantsWindow,
    st: &mut Ui,
    what: &str,
    title: &str,
    options: Vec<(String, String)>,
    now: &str,
) {
    win.set_choice_title(title.into());
    win.set_choice_index(options.iter().position(|(v, _)| v == now).unwrap_or(0) as i32);
    win.set_choice_options(strings(options.iter().map(|(_, n)| n.clone()).collect()));
    st.choosing = Some((what.into(), options.into_iter().map(|(v, _)| v).collect()));
    win.set_dialog(1);
}

/// "Are you sure?" with the main button's words.
#[allow(clippy::too_many_arguments)]
pub(crate) fn confirm(
    win: &PlantsWindow,
    st: &mut Ui,
    what: &str,
    title: &str,
    body: &str,
    button: &str,
    cancel: &str,
    danger: bool,
) {
    st.confirming = Some(what.into());
    win.set_confirm_title(title.into());
    win.set_confirm_body(body.into());
    win.set_confirm_button(button.into());
    win.set_confirm_cancel(cancel.into());
    win.set_confirm_danger(danger);
    win.set_dialog(5);
}

/// A line of words (or a number, with `decimal`) asked for in a Plenty dialog.
#[allow(clippy::too_many_arguments)]
pub(crate) fn ask_text(
    win: &PlantsWindow,
    st: &mut Ui,
    what: &str,
    title: &str,
    body: &str,
    label: &str,
    now: &str,
    main: &str,
    decimal: bool,
) {
    st.text_for = what.into();
    win.set_text_title(title.into());
    win.set_text_body(body.into());
    win.set_text_label(label.into());
    win.set_text_hint(SharedString::new());
    win.set_text_text(now.into());
    win.set_text_problem(SharedString::new());
    win.set_text_main(main.into());
    win.set_text_cancel(w("cancel").into());
    win.set_text_decimal(decimal);
    win.set_dialog(22);
}

/// Opens the date picker at `ms` for `what`.
pub(crate) fn ask_date(
    win: &PlantsWindow,
    st: &mut Ui,
    phone: &dyn AppPhone,
    what: &str,
    ms: i64,
    title: &str,
) {
    let d = jiff::Timestamp::from_millisecond(ms)
        .map(|t| t.to_zoned(plants_logic::phone::tz(phone)).date())
        .unwrap_or_else(|_| today_date());
    st.pdate = plenty_ui::pick::Date::new(i32::from(d.year()), d.month() as u32, d.day() as u32);
    st.date_for = what.into();
    win.set_dp_title(title.into());
    let order = plenty_ui::pick::date_order(&st.region(phone).date_format());
    win.set_dp_order(ModelRc::new(VecModel::from(order.to_vec())));
    show_date(win, st);
    win.set_dialog(21);
}

/// The date picked, as ms at noon on that day (the phone's zone).
pub(crate) fn picked_ms(st: &Ui, phone: &dyn AppPhone) -> i64 {
    jiff::civil::date(
        st.pdate.year as i16,
        st.pdate.month as i8,
        st.pdate.day as i8,
    )
    .at(12, 0, 0, 0)
    .to_zoned(plants_logic::phone::tz(phone))
    .map(|z| z.timestamp().as_millisecond())
    .unwrap_or_else(|_| phone.now())
}

/// A picture as Slint shows it.
pub(crate) fn picture_image(bytes: &[u8], max_side: u32) -> Option<slint::Image> {
    let p = plenty_ui::picture::decode(
        bytes,
        &plenty_ui::picture::Read {
            max_side,
            upright: true,
        },
    )
    .ok()?;
    let rgba = p.to_rgba();
    let buf =
        slint::SharedPixelBuffer::<slint::Rgba8Pixel>::clone_from_slice(&rgba, p.width, p.height);
    Some(slint::Image::from_rgba8(buf))
}

// ---------------------------------------------------------------- going back

/// Opens a screen from where we are (Back comes here).
pub(crate) fn push(st: &mut Ui, next: Place) {
    let here = std::mem::replace(&mut st.here, next);
    st.places.push(here);
}

/// Back to where we came from.
pub(crate) fn go_back(win: &PlantsWindow, st: &mut Ui, phone: &dyn AppPhone) {
    let place = st.places.pop().unwrap_or(Place::Tabs);
    show_place(win, st, phone, place);
}

/// Shows a place (forgetting what was in front).
pub(crate) fn show_place(win: &PlantsWindow, st: &mut Ui, phone: &dyn AppPhone, place: Place) {
    st.here = place.clone();
    st.form = None;
    match place {
        Place::Tabs => {
            st.places.clear();
            screens::show_main(win, st, phone);
            win.set_screen(0);
        }
        Place::Plant(id) => {
            if st.t().plant(&id).is_some() {
                screens::open_plant_here(win, st, phone, &id);
            } else {
                go_back(win, st, phone);
            }
        }
        Place::Page(key) => pages::show_key(win, st, phone, &key),
        Place::Settings => {
            show_settings(win, st, phone);
            win.set_screen(1);
        }
    }
}

/// Back to the tabs, on `tab`.
pub(crate) fn to_tabs(win: &PlantsWindow, st: &mut Ui, phone: &dyn AppPhone, tab: i32) {
    st.places.clear();
    st.here = Place::Tabs;
    st.form = None;
    win.set_tab(tab);
    screens::show_main(win, st, phone);
    win.set_screen(0);
}

// ---------------------------------------------------------------- Settings

fn allowed(phone: &dyn AppPhone) -> plants_logic::pages::Allowed {
    plants_logic::pages::Allowed {
        notifications: phone.notifications_allowed(),
        camera: phone.camera_allowed(),
    }
}

/// The pages Plants fills, or None for Plenty Core to build.
fn own_page(st: &Ui, phone: &dyn AppPhone, id: &str) -> Option<Page> {
    let client = phone.client();
    let joined = client.as_ref().is_some_and(|c| c.is_joined());
    let r = st.region(phone);
    {
        let t = st.t();
        if let Some(p) =
            plants_logic::pages::page(&t, phone, id, allowed(phone), r.metric(), r.fahrenheit())
        {
            return Some(p);
        }
    }
    if let Some(p) = othersync::page(st, phone, id) {
        return Some(p);
    }
    let t = st.t();
    match id {
        ids::BACKUPS => Some(plants_logic::data::backups_page(
            &t,
            phone.has_backup_password(),
            joined,
            phone.now(),
        )),
        ids::CONNECT => {
            let c = client.as_ref();
            let welcome = if joined {
                None
            } else {
                st.welcome.as_ref().map(|(_, s)| {
                    (
                        s.person.clone().unwrap_or_default(),
                        s.house.clone().unwrap_or_default(),
                    )
                })
            };
            Some(plenty_ui::settings::connect(
                &plenty_ui::settings::Connect {
                    description: None,
                    note: plants_logic::connect::note(&t, joined),
                    joined,
                    needs_rejoin: c.is_some_and(|c| c.needs_rejoin()),
                    server: c.and_then(|c| c.server_name()),
                    person: c.and_then(|c| c.person_name()),
                    device: c.and_then(|c| c.device_name()),
                    home: c.and_then(|c| c.home()),
                    away: c.and_then(|c| c.away()),
                    encrypted: match c {
                        Some(c) if c.needs_rejoin() => plenty_ui::settings::Encrypted::Rejoin,
                        Some(c) if c.is_key_checked() => plenty_ui::settings::Encrypted::Yes,
                        Some(c) if c.is_encrypted() => plenty_ui::settings::Encrypted::Unchecked,
                        _ => plenty_ui::settings::Encrypted::No,
                    },
                    last_sync: t.state.own.last_sync,
                    now: phone.now(),
                    last_problem: t.state.own.last_problem.clone(),
                    sync_now: st.sync_now.clone(),
                    waiting_for: None,
                    every: t.state.own.sync_minutes,
                    kinds: plants_logic::pages::kinds(&t),
                    stays_here: Vec::new(),
                    welcome_back: welcome,
                },
            ))
        }
        _ => None,
    }
}

pub(crate) fn show_settings(win: &PlantsWindow, st: &Ui, phone: &dyn AppPhone) {
    let _ = st.region(phone);
    let cx = st.ctx(phone);
    let (page, ic) = {
        let s = st.t().state.shared.clone();
        let own = |id: &str| own_page(st, phone, id);
        (
            st.nav.page(&s, &cx, &own),
            st.nav.header_icon(&s, &cx, &own),
        )
    };
    win.set_settings_title(page.title.clone().into());
    win.set_settings_header(
        if st.nav.query.trim().is_empty() {
            if st.nav.stack.is_empty() {
                "Plenty Plants".to_string()
            } else {
                page.title.clone()
            }
        } else {
            String::new()
        }
        .into(),
    );
    win.set_settings_line(page.description.clone().into());
    let (img, has, is_app) = settings_header_icon(&ic, APP_ICON);
    win.set_settings_header_icon(img);
    win.set_settings_has_header_icon(has);
    win.set_settings_header_is_app(is_app);
    win.set_settings_sections(settings_sections(&page));
}

fn show_bin(win: &PlantsWindow, st: &Ui, phone: &dyn AppPhone) {
    let now = phone.now();
    let r = st.region(phone);
    let offset = plants_logic::phone::tz(phone)
        .to_offset(jiff::Timestamp::from_millisecond(now).unwrap_or(jiff::Timestamp::UNIX_EPOCH))
        .seconds()
        / 60;
    let t = st.t();
    let items: Vec<BinItem> = t
        .bin_rows()
        .iter()
        .map(|(_, _, title, kind, at)| BinItem {
            title: if title.is_empty() {
                kind.clone()
            } else {
                format!("{title} · {kind}")
            }
            .into(),
            line: plenty_ui::bin::line(
                *at,
                now,
                i64::from(offset),
                &r.date_format(),
                r.use_24_hour(),
            )
            .into(),
        })
        .collect();
    win.set_bin_items(ModelRc::new(VecModel::from(items)));
    let bw = plenty_ui::bin::words();
    win.set_bin_title(bw.title.into());
    win.set_bin_explain(bw.explain.into());
    win.set_bin_nothing(bw.nothing.into());
    win.set_bin_empty_label(bw.empty.into());
    win.set_bin_restore(bw.restore.into());
    win.set_bin_use(t.state.shared.use_bin);
    win.set_bin_use_label(bw.use_label.into());
    win.set_bin_use_info(bw.use_info.into());
    win.set_bin_export_label(bw.export.into());
}

pub(crate) fn apply_look(win: &PlantsWindow, st: &Ui) {
    let t = st.t();
    let c = &t.state.shared.choices;
    apply_theme(win, c, true, BAR, ACCENT);
    win.set_long_messages(c.long_messages);
    win.set_tab_labels(c.tab_labels == 0);
}

/// A Settings value: What this app sends, Plenty Connect's or Backups' choices, Plants' own, or a shared one.
fn set_value(
    win: &PlantsWindow,
    st: &mut Ui,
    phone: &dyn AppPhone,
    key: &str,
    v: &Value,
    row: Option<&Row>,
) {
    if let Some(kind) = row.and_then(Row::sends_kind) {
        let mut t = st.t();
        let on = matches!(v, Value::Bool(true));
        match kind {
            "settings" => t.state.own.send_settings = on,
            "homes" => t.state.own.send_homes = on,
            _ => t.state.own.send_plants = on,
        }
        if on {
            t.state.own.since.clear();
            t.state.own.sent.clear();
        }
        let _ = t.save_state();
        phone.run_job(jobs::SYNC, true);
        return;
    }
    {
        let mut t = st.t();
        let o = &mut t.state.own;
        let mut done = true;
        match (key, v) {
            ("sync_minutes", Value::Int(m)) => {
                o.sync_minutes = *m;
                phone.every(jobs::SYNC, *m);
            }
            ("every", Value::Text(e)) => {
                o.backup_every = e.clone();
                phone.every(jobs::BACKUP, if e == "OFF" { 0 } else { 360 });
            }
            ("keep", Value::Int(n)) => o.backup_keep = usize::try_from(*n).ok(),
            ("to_connect", Value::Bool(on)) => o.backup_to_connect = *on,
            ("unlock_timeout_duration_ms", Value::Int(ms)) => t.state.lock.after_ms = (*ms).max(0),
            _ => done = false,
        }
        if done {
            let _ = t.save_state();
            return;
        }
    }
    if key == "plenty_backup_password" {
        if matches!(v, Value::Bool(true)) {
            st.pass_for = "backup_password".into();
            ask_password(
                win,
                &w("plenty_backup_password"),
                &w("plenty_backup_password_info"),
                &w("ok"),
            );
        } else {
            let _ = phone.set_backup_password(None);
        }
        return;
    }
    // a source people added, on an area's page
    if key.starts_with("added_") {
        let area = st
            .nav
            .stack
            .last()
            .and_then(|p| p.strip_prefix(plants_logic::pages::AREA))
            .unwrap_or("")
            .to_string();
        let mut t = st.t();
        let _ = plants_logic::pages::set_added(
            &mut t,
            phone,
            &area,
            key,
            matches!(v, Value::Bool(true)),
        );
        return;
    }
    let mine = {
        let mut t = st.t();
        plants_logic::pages::set(&mut t, phone, key, v).unwrap_or(false)
    };
    if mine {
        if key == "remind" && matches!(v, Value::Bool(true)) && !phone.notifications_allowed() {
            phone.ask("notifications");
        }
        if key == "on_weather-openmeteo" && matches!(v, Value::Bool(true)) {
            refresh_outside(win, st, phone);
        }
        let t = st.t();
        plants_logic::remind::plan(&t, phone, lib());
        drop(t);
        plants_logic::widgets::changed(phone);
        phone.run_job(jobs::SYNC, true);
        return;
    }
    let changed = {
        let mut t = st.t();
        let c = t.state.shared.set(key, v);
        if c && key == "plenty_secure_screen" {
            t.state.shared.screenshots_asked = true;
        }
        if c {
            let _ = t.save_state();
        }
        c
    };
    if changed {
        if key == "plenty_secure_screen" {
            phone.secure_screen(st.t().state.shared.hide_screens);
        }
        if key == "plenty_offline"
            || key == "plenty_proxy"
            || key == "plenty_share_privately"
            || key == "plenty_plain_names"
        {
            let problem = {
                let t = st.t();
                apply_privacy(&t.state.shared, phone.data_dir().as_deref())
            };
            if problem.is_some() {
                say(win, problem);
            }
        }
        if key == "plenty_widget_style" || key == "plenty_bar_color" || key == "plenty_accent_color"
        {
            phone.widgets_changed();
        }
        apply_look(win, st);
    }
}

/// The weather (and sensors), fetched away from the screen, then shown.
pub(crate) fn refresh_outside(win: &PlantsWindow, st: &Ui, phone: &dyn AppPhone) {
    let k = st.k.clone();
    let zone = phone.zone();
    let http = phone.http();
    let client = phone.client().filter(|c| c.is_joined());
    let weak = win.as_weak();
    std::thread::spawn(move || {
        let ph = Outside { zone, http };
        let changed = {
            let mut t = kept::lock(&k);
            let a = plants_logic::outside::fetch_weather(&mut t, &ph, false);
            let b = client.as_ref().is_some_and(|c| {
                t.plants.iter().any(|p| !p.sensor.is_empty())
                    && plants_logic::outside::fetch_sensors(
                        &mut t,
                        &ph,
                        &kept::ClientServer(c),
                        false,
                    )
                    .is_none()
            });
            a || b
        };
        if changed {
            let _ = slint::invoke_from_event_loop(move || {
                if let Some(win) = weak.upgrade() {
                    win.invoke_tick();
                }
            });
        }
    });
}

/// A phone for fetching away from the screen: the time, the zone and the network.
pub(crate) struct Outside {
    pub(crate) zone: String,
    pub(crate) http: Option<Arc<dyn plenty_sync::http::Http>>,
}

impl Phone for Outside {
    fn now(&self) -> i64 {
        now_ms()
    }
    fn zone(&self) -> String {
        self.zone.clone()
    }
    fn seed(&self) -> Vec<u8> {
        now_ms().to_le_bytes().to_vec()
    }
    fn app_dir(&self) -> Option<std::path::PathBuf> {
        None
    }
    fn http(&self) -> Option<Arc<dyn plenty_sync::http::Http>> {
        self.http.clone()
    }
}

thread_local! {
    /// Files handed back from a picker, for `file_in`.
    static FILE_IN: RefCell<Vec<Picked>> = const { RefCell::new(Vec::new()) };
}

/// Hands files back to the screen's thread, then `file_in(tag)` takes them.
pub(crate) fn hand_in(win: &slint::Weak<PlantsWindow>, tag: &str, got: Vec<Picked>) {
    let w3 = win.clone();
    let tag = tag.to_string();
    let _ = slint::invoke_from_event_loop(move || {
        if let Some(win) = w3.upgrade() {
            FILE_IN.with(|f| *f.borrow_mut() = got);
            win.invoke_file_in(tag.into());
        }
    });
}

/// The files handed back for `file_in`.
pub(crate) fn taken_in() -> Vec<Picked> {
    FILE_IN.with(|f| std::mem::take(&mut *f.borrow_mut()))
}

pub(crate) fn ask_password(win: &PlantsWindow, title: &str, body: &str, main: &str) {
    win.set_pw_title(title.into());
    win.set_pw_body(body.into());
    win.set_pw_label(w("plenty_protect_password").into());
    win.set_pw_problem(SharedString::new());
    win.set_pw_main(main.into());
    win.set_pw_cancel(w("cancel").into());
    win.set_pw_text(SharedString::new());
    win.set_dialog(14);
}

fn local_stamp(phone: &dyn Phone) -> String {
    let d = jiff::Timestamp::from_millisecond(phone.now())
        .map(|t| t.to_zoned(plants_logic::phone::tz(phone)).datetime())
        .unwrap_or_default();
    format!(
        "{:04}-{:02}-{:02}-{:02}{:02}",
        d.year(),
        d.month(),
        d.day(),
        d.hour(),
        d.minute()
    )
}

/// Writes a backup into a folder: (folder, bytes, name, local time, how many to keep).
pub type BackupInto<'a> = dyn Fn(&str, &[u8], &str, &str, usize) -> Result<(), String> + 'a;

/// What the app does as it's left (false) and comes back (true).
type Life = RefCell<Option<Box<dyn Fn(bool)>>>;

/// Back up now (and the scheduled one): Plants' zip to the folder, and a copy on Plenty Connect when that's on and
/// it's 8 MB or less.
pub fn back_up(
    phone: &dyn Phone,
    client: Option<Arc<plenty_sync::Client>>,
    into: &BackupInto<'_>,
    k: &Arc<Mutex<Kept>>,
) -> Result<(), String> {
    let (made, folder, keep, to_connect) = {
        let mut t = kept::lock(k);
        (
            plants_logic::data::export_zip(&mut t, phone),
            t.state.own.backup_folder.clone(),
            plants_logic::data::keep(&t),
            t.state.own.backup_to_connect,
        )
    };
    let (name, bytes) = made?;
    let client = client.filter(|c| c.is_joined());
    if folder.is_none() && !(to_connect && client.is_some()) {
        return Err(w("plenty_backups_nowhere"));
    }
    let mut result = Ok(());
    if let Some(tree) = &folder {
        result = into(tree, &bytes, &name, &local_stamp(phone), keep);
    }
    if let (true, Some(c)) = (to_connect, client) {
        if bytes.len() <= plants_logic::data::CONNECT_MAX {
            if let Err(e) = c.upload(
                &format!("/api/v1/backups?app=plants&name={name}"),
                &bytes,
                "application/zip",
            ) {
                if result.is_ok() && folder.is_none() {
                    result = Err(e.message);
                }
            }
        } else if folder.is_none() {
            result = Err("This backup is over 8 MB, so it can't go to Plenty Connect. Choose a folder for it.".into());
        }
    }
    let mut t = kept::lock(k);
    plants_logic::data::noted(&mut t, &result, phone.now());
    result
}

// ---------------------------------------------------------------- Plenty Connect

fn show_join(
    win: &PlantsWindow,
    link: &plenty_sync::link::JoinLink,
    person: Option<&str>,
    state: &plenty_ui::join::State,
) {
    let v = plenty_ui::join::view(
        link.home.as_deref(),
        link.away.as_deref(),
        link.fingerprint.is_some(),
        person,
        state,
    );
    win.set_j_bar(w("plenty_connect").into());
    win.set_j_title(v.title.into());
    win.set_j_house(v.house.into());
    win.set_j_text(v.text.into());
    win.set_j_home_label(v.home.0.into());
    win.set_j_home(v.home.1.into());
    win.set_j_away_label(v.away.0.into());
    win.set_j_away(v.away.1.into());
    win.set_j_checked(v.checked_line.into());
    win.set_j_hint(v.name_hint.into());
    win.set_j_note(v.name_note.into());
    win.set_j_locked(v.locked_name.is_some());
    if let Some(n) = v.locked_name {
        win.set_j_name(n.into());
    }
    win.set_j_show_name(v.show_name);
    win.set_j_button(v.button.into());
    win.set_j_enabled(v.enabled);
    win.set_j_busy(matches!(
        state,
        plenty_ui::join::State::Joining | plenty_ui::join::State::Checking
    ));
    win.set_j_status(v.status.into());
}

/// A join link scanned or pasted: the join screen, with the household's name fetched away from the screen.
fn start_join(win: &PlantsWindow, st: &mut Ui, phone: &dyn AppPhone, text: &str) {
    // a pasted message with words round the link reads too (Plenty Core 0.33.0's JoinLink::read)
    let Some(link) = plenty_sync::link::JoinLink::read(text) else {
        say(win, Some(w("plenty_connect_bad_link")));
        return;
    };
    start_link(win, st, phone, link);
}

/// The join screen for a link (scanned, pasted, or opened from outside).
fn start_link(
    win: &PlantsWindow,
    st: &mut Ui,
    phone: &dyn AppPhone,
    link: plenty_sync::link::JoinLink,
) {
    st.join_link = Some(link.clone());
    show_join(win, &link, None, &plenty_ui::join::State::Checking);
    win.set_screen(7);
    let Some(c) = phone.client() else { return };
    let weak = win.as_weak();
    std::thread::spawn(move || {
        let preview = c.preview(&link).ok().flatten();
        let _ = slint::invoke_from_event_loop(move || {
            if let Some(win) = weak.upgrade() {
                let person = preview.as_ref().and_then(|v| v.person.clone());
                show_join(
                    &win,
                    &link,
                    person.as_deref(),
                    &plenty_ui::join::State::Ready {
                        house: preview.map(|v| v.house),
                    },
                );
            }
        });
    });
}

/// Joins with the link, then the first sync runs.
fn join(
    win: &PlantsWindow,
    phone: &dyn AppPhone,
    link: plenty_sync::link::JoinLink,
    name: Option<String>,
    first_open: bool,
) {
    let Some(c) = phone.client() else {
        say(win, Some(w("plenty_move_failed")));
        return;
    };
    let device = phone.device_name();
    let weak = win.as_weak();
    let shown_link = link.clone();
    std::thread::spawn(move || {
        let result = c
            .join(&link, &device, name.as_deref())
            .and_then(|_| c.hello())
            .map(|_| c.server_name().unwrap_or_default())
            .map_err(|e| e.message);
        let _ = slint::invoke_from_event_loop(move || {
            if let Some(win) = weak.upgrade() {
                let state = match result {
                    Ok(house) => {
                        win.invoke_synced();
                        plenty_ui::join::State::Joined { house }
                    }
                    Err(e) => plenty_ui::join::State::Failed(e),
                };
                if first_open {
                    win.set_screen(7);
                }
                show_join(&win, &shown_link, None, &state);
            }
        });
    });
}

// ---------------------------------------------------------------- start

/// Wires a callback: the window, what's on screen (borrowed only if it's free: a callback that comes while another
/// is still running does nothing, rather than crash), and the phone.
macro_rules! on {
    ($win:ident, $st:ident, $phone:ident, $set:ident, || $body:block) => {
        on!($win, $st, $phone, $set, | | $body)
    };
    ($win:ident, $st:ident, $phone:ident, $set:ident, |$($arg:pat_param),*| $body:block) => {{
        let w2 = $win.as_weak();
        let $st = $st.clone();
        let $phone = $phone.clone();
        $win.$set(move |$($arg),*| {
            let Some($win) = w2.upgrade() else { return };
            let _ = (&$win, &$st, &$phone);
            $body
        });
    }};
}
pub(crate) use on;

/// Borrows what's on screen for a callback, or returns (it's busy in another callback).
macro_rules! take {
    ($st:ident) => {
        match $st.try_borrow_mut() {
            Ok(s) => s,
            Err(_) => return,
        }
    };
}
pub(crate) use take;

thread_local! {
    static LIFE: Life = const { RefCell::new(None) };
    static AFTER_CAMERA: AfterCamera = const { RefCell::new(None) };
}

/// A step that needs the camera.
pub(crate) type CameraStep = Box<dyn FnOnce(&dyn AppPhone)>;
type AfterCamera = RefCell<Option<CameraStep>>;

/// Runs `go` with the camera: now when it's allowed; otherwise Android asks first, and `go` runs when the person
/// comes back having allowed it.
pub(crate) fn with_camera(phone: &dyn AppPhone, go: CameraStep) {
    if phone.camera_allowed() {
        go(phone);
        return;
    }
    AFTER_CAMERA.with(|a| *a.borrow_mut() = Some(go));
    phone.ask("camera");
}

fn camera_answered(phone: &dyn AppPhone) {
    let Some(go) = AFTER_CAMERA.with(|a| a.borrow_mut().take()) else {
        return;
    };
    if phone.camera_allowed() {
        go(phone);
    }
}

/// Android's Stop (false) and Start (true), from the app's start-up (android.rs).
#[cfg_attr(not(target_os = "android"), allow(dead_code))]
pub(crate) fn lifecycle(back: bool) {
    LIFE.with(|l| {
        if let Ok(l) = l.try_borrow() {
            if let Some(f) = l.as_ref() {
                f(back);
            }
        }
    });
}

/// Where Android's app-settings button opens the app.
pub const SETTINGS_PLACE: &str = "settings";
/// Where a `plentyconnect://join` link opens the app: this, then the link.
pub const JOIN_PLACE: &str = "join_link:";
/// Where a pot label (`plentyplants:plant?id=…`) opens the app: this, then the label.
pub const LABEL_PLACE: &str = "label:";

/// Where the app was asked to open: a shortcut or the tile (`identify`, `diagnose`, `today`), the reminder (`today`),
/// a widget's row (`plant:<id>`), a tab (`plenty_tab`'s `today`, `plants`, `scan`, `tools`), Settings, a label.
fn open_at(win: &PlantsWindow, st: &mut Ui, phone: &dyn AppPhone, place: &str) {
    match place {
        "identify" => {
            to_tabs(win, st, phone, 2);
            forms::open_identify(win, st, phone, Vec::new());
        }
        "diagnose" => {
            to_tabs(win, st, phone, 2);
            forms::open_diagnose(win, st, phone, "");
        }
        "today" => to_tabs(win, st, phone, 0),
        "plants" => to_tabs(win, st, phone, 1),
        "scan" => to_tabs(win, st, phone, 2),
        "tools" => to_tabs(win, st, phone, 3),
        SETTINGS_PLACE => {
            st.nav = Nav::default();
            push(st, Place::Settings);
            show_settings(win, st, phone);
            win.set_screen(1);
        }
        _ => {
            if let Some(id) = place.strip_prefix(plants_logic::widgets::PLANT) {
                to_tabs(win, st, phone, 0);
                screens::open_plant(win, st, phone, id);
            } else if let Some(label) = place.strip_prefix(LABEL_PLACE) {
                screens::label_scanned(win, st, phone, label);
            }
        }
    }
}

/// Runs the app in `win`, opened at `opened_at`.
pub fn run(win: &PlantsWindow, phone: Rc<dyn AppPhone>, opened_at: Option<String>) {
    phone.log("start");
    let _ = ZONE.set(phone.zone());
    let k = kept::kept(phone.as_ref());
    let _ = apply_privacy(&kept::lock(&k).state.shared, phone.data_dir().as_deref());
    let st = Rc::new(RefCell::new(Ui {
        k: k.clone(),
        nav: Nav::default(),
        places: Vec::new(),
        here: Place::Tabs,
        query: String::new(),
        spot_chip: 0,
        plant_chip: 0,
        shown_tasks: Vec::new(),
        shown_cards: Vec::new(),
        shown_done: Vec::new(),
        shown_tiles: Vec::new(),
        shown_scans: Vec::new(),
        spot_ids: Vec::new(),
        plant: String::new(),
        plant_photos: Vec::new(),
        strip: Vec::new(),
        journal: Vec::new(),
        family: Vec::new(),
        care: Vec::new(),
        chart: 0,
        compare: (0, 0),
        form: None,
        page: None,
        picking: None,
        light: pages::Meter::default(),
        viewer: Vec::new(),
        viewer_at: 0,
        undo: None,
        choosing: None,
        confirming: None,
        text_for: String::new(),
        menu_for: String::new(),
        menu_values: Vec::new(),
        country: phone.country(),
        ss_back: 0,
        pdate: plenty_ui::pick::Date::new(2026, 12, 15),
        ptime: plenty_ui::pick::Time::new(7, 0),
        date_for: String::new(),
        join_link: None,
        pass_for: String::new(),
        sync_now: SyncNow::Idle,
        welcome: None,
        first_day: std::cell::Cell::new(None),
        genuine: phone.genuine(),
        links: Vec::new(),
        thumbs: HashMap::new(),
        found: None,
        found_photos: Vec::new(),
        diagnosed: None,
    }));
    {
        let mut t = kept::lock(&k);
        t.tidy_bin(phone.now());
        plants_logic::remind::plan(&t, phone.as_ref(), lib());
    }
    plants_logic::widgets::changed(phone.as_ref());
    let first = {
        let t = kept::lock(&k);
        !t.state.welcomed && t.plants.is_empty() && t.homes.is_empty()
    };
    {
        let s = st.borrow();
        apply_look(win, &s);
        if Ui::joined(phone.as_ref()) {
            phone.every(jobs::SYNC, s.t().state.own.sync_minutes);
            phone.run_job(jobs::SYNC, true);
        }
        if s.t().state.own.backup_every != "OFF" {
            phone.every(jobs::BACKUP, 360);
        }
        phone.every(jobs::MORNING, 360);
        refresh_outside(win, &s, phone.as_ref());
    }
    words(win);
    phone.watch_screenshots();
    if st.borrow().t().state.shared.hide_screens {
        phone.secure_screen(true);
    }
    welcome_words(win);
    if first {
        // Use Plenty Connect? when another Plenty app here is joined is Plenty Core's join flow (0.33.0)
        win.set_screen(2);
    } else {
        let mut s = st.borrow_mut();
        {
            let mut t = s.t();
            if !t.state.welcomed {
                t.state.welcomed = true;
                let _ = t.save_state();
            }
        }
        to_tabs(win, &mut s, phone.as_ref(), 0);
    }
    APP.with(|a| *a.borrow_mut() = Some((win.as_weak(), st.clone(), phone.clone())));
    wire(win, &st, &phone);
    othersync::set_screen(win, &st, &phone);
    othersync::schedule(phone.as_ref(), st.borrow().t().state.own.sync_minutes);
    handle_opened(
        win,
        &mut st.borrow_mut(),
        phone.as_ref(),
        opened_at.as_deref(),
        first,
    );
    let lock = st.borrow().t().state.lock.clone();
    if lock.locks(now_ms()) {
        open_lock(win, plenty_ui::lock::Purpose::Open, &lock);
    }
}

/// First open's one screen (handover §5.7).
fn welcome_words(win: &PlantsWindow) {
    let fo = plenty_ui::first_open::one_screen_join(
        "Plenty Plants",
        "Your plants, homes and photos stay on this phone. Online sources and the weather stay off until you switch them on, and nothing goes to a server unless you join Plenty Connect. No ads, no tracking.",
    );
    win.set_fo_title(fo.title.into());
    win.set_fo_body(fo.body.into());
    win.set_fo_tagline(SharedString::new());
    win.set_fo_main("Start fresh".into());
    win.set_fo_second(fo.second.into());
    win.set_fo_third(fo.third.into());
    win.set_fo_link(fo.link.into());
}

/// What the app was opened with: a join link or a place (`open_at`).
fn handle_opened(
    win: &PlantsWindow,
    st: &mut Ui,
    phone: &dyn AppPhone,
    opened_at: Option<&str>,
    first: bool,
) {
    if let Some(link) = opened_at.and_then(|p| p.strip_prefix(JOIN_PLACE)) {
        start_join(win, st, phone, link);
    } else if !first {
        if let Some(place) = opened_at {
            open_at(win, st, phone, place);
        }
    }
}

/// Back in front with something new from Android (a shortcut while Plants was open): handled as at start.
fn opened_again(win: &PlantsWindow, st: &Rc<RefCell<Ui>>, phone: &Rc<dyn AppPhone>) {
    let Some(opened) = phone.new_opening() else {
        return;
    };
    let Ok(mut s) = st.try_borrow_mut() else {
        return;
    };
    let first = !s.t().state.welcomed;
    handle_opened(win, &mut s, phone.as_ref(), opened.as_deref(), first);
}

fn words(win: &PlantsWindow) {
    win.set_w_settings("Settings".into());
    win.set_w_more("More options".into());
    win.set_w_back(w("plenty_core_back").into());
    win.set_w_use(w("plenty_sync_offer_use").into());
    let (save_title, save, _, dont) = plenty_ui::form::save_changes();
    win.set_w_save_title(save_title.into());
    win.set_w_save(save.into());
    win.set_w_dont_save(dont.into());
    win.set_w_cancel(w("cancel").into());
    win.set_confirm_cancel(w("cancel").into());
    win.set_qr_done(w("plenty_done").into());
    win.set_ss_title(w("plenty_core_screenshots_blocked_title").into());
    win.set_ss_body(fill("plenty_core_screenshots_blocked_body", &["Plenty Plants"]).into());
    win.set_ss_question(fill("plenty_core_screenshots_allow_title", &["Plenty Plants"]).into());
    win.set_ss_question_body(w("plenty_core_screenshots_allow_body").into());
    win.set_ss_allow(w("plenty_core_screenshots_allow").into());
    win.set_ss_keep_off(w("plenty_core_screenshots_keep_off").into());
    let tabs: Vec<Tab> = [
        ("Today", "pl-today"),
        ("Plants", "pl-plants"),
        ("Scan", "pl-scan"),
        ("Tools", "pl-tools"),
    ]
    .iter()
    .map(|(label, i)| Tab {
        label: (*label).into(),
        icon: icon(i),
        action: false,
    })
    .collect();
    win.set_tabs(ModelRc::new(VecModel::from(tabs)));
    screens::words(win);
}

/// Shows whatever's on screen again (after a hook, a sync, coming back).
pub(crate) fn refresh(win: &PlantsWindow, st: &mut Ui, phone: &dyn AppPhone) {
    match win.get_screen() {
        0 => screens::show_main(win, st, phone),
        12 => {
            let id = st.plant.clone();
            if st.t().plant(&id).is_some() {
                screens::show_plant(win, st, phone);
            }
        }
        11 => {
            if let Place::Page(key) = st.here.clone() {
                pages::show_key(win, st, phone, &key);
            }
        }
        1 => show_settings(win, st, phone),
        _ => {}
    }
}

fn wire(win: &PlantsWindow, st: &Rc<RefCell<Ui>>, phone: &Rc<dyn AppPhone>) {
    screens::wire(win, st, phone);
    forms::wire(win, st, phone);
    pages::wire(win, st, phone);
    wire_dialogs(win, st, phone);
    wire_settings(win, st, phone);
    wire_start(win, st, phone);
    {
        let w2 = win.as_weak();
        let st2 = st.clone();
        let phone2 = phone.clone();
        kept::on_hooked(Box::new(move || {
            let Some(win) = w2.upgrade() else { return };
            let Ok(mut s) = st2.try_borrow_mut() else {
                return;
            };
            if s.sync_now == SyncNow::Syncing {
                let problem = s.t().state.own.last_problem.clone();
                s.sync_now = match problem {
                    Some(p) => SyncNow::Failed(p),
                    None => SyncNow::Synced,
                };
            }
            if win.get_dialog() == 0 && win.get_menu() == 0 && !win.get_f_asking() {
                refresh(&win, &mut s, phone2.as_ref());
            }
        }));
    }
}

/// Send once: words in a QR code; too big, over the Wi-Fi; else Android's share sheet.
pub(crate) fn send_once(win: &PlantsWindow, phone: &dyn AppPhone, title: &str, text: &str) {
    let nearby = phone.nearby();
    let body = text.to_string();
    let t2 = title.to_string();
    let plan = plenty_ui::send_once::plan(title, text, move || {
        let (host, package) = nearby?;
        let (offer, sender) =
            plenty_backup::lan::send(&host, &package, &t2, body.into_bytes()).ok()?;
        std::thread::spawn(move || {
            let _ = sender.join();
        });
        Some(offer.link())
    });
    win.set_so_title(plan.title.into());
    win.set_so_has_code(plan.qr.is_some());
    if let Some((wd, ht, px)) = plan.qr.as_deref().and_then(|q| plenty_ui::qr::rgba(q, 6)) {
        let buf = slint::SharedPixelBuffer::<slint::Rgba8Pixel>::clone_from_slice(&px, wd, ht);
        win.set_so_code(slint::Image::from_rgba8(buf));
    }
    win.set_so_code_label(plan.qr_label.into());
    win.set_so_line(plan.line.into());
    win.set_so_another(plan.another_way.into());
    win.set_so_done(plan.done.into());
    win.set_dialog(13);
}

fn wire_dialogs(win: &PlantsWindow, st: &Rc<RefCell<Ui>>, phone: &Rc<dyn AppPhone>) {
    on!(win, st, phone, on_dialog_back, || {
        let d = win.get_dialog();
        if d == 13 {
            othersync::code_closed();
        }
        if let Ok(mut s) = st.try_borrow_mut() {
            if d == 5 {
                let was = s.confirming.take();
                othersync::cancelled(was.as_deref());
            }
            if d == 1 {
                s.choosing = None;
            }
        }
        win.set_dialog(0);
    });
    on!(win, st, phone, on_menu_picked, |i| {
        win.set_menu(0);
        let mut s = take!(st);
        let what = std::mem::take(&mut s.menu_for);
        let values = std::mem::take(&mut s.menu_values);
        let Some(v) = usize::try_from(i).ok().and_then(|i| values.get(i)).cloned() else {
            return;
        };
        if !screens::menu_picked(&win, &mut s, phone.as_ref(), &what, &v)
            && !forms::menu_picked(&win, &mut s, phone.as_ref(), &what, &v)
        {
            pages::menu_picked(&win, &mut s, phone.as_ref(), &what, &v);
        }
    });
    on!(win, st, phone, on_chose, |i| {
        let mut s = take!(st);
        if let Some((what, values)) = s.choosing.take() {
            let Some(v) = usize::try_from(i).ok().and_then(|i| values.get(i)).cloned() else {
                return;
            };
            chose_own(&win, &mut s, phone.as_ref(), &what, &v);
            return;
        }
        let picked = s.nav.chose(usize::try_from(i).ok());
        if let Some((key, v)) = picked {
            set_value(&win, &mut s, phone.as_ref(), &key, &v, None);
            show_settings(&win, &s, phone.as_ref());
        }
    });
    on!(win, st, phone, on_confirmed, || {
        let mut s = take!(st);
        let what = s.confirming.take().unwrap_or_default();
        confirmed(&win, &mut s, phone.as_ref(), &what);
    });
    on!(win, st, phone, on_confirm_cancelled, || {
        let was = take!(st).confirming.take();
        othersync::cancelled(was.as_deref());
    });
    on!(win, st, phone, on_text_done, |text| {
        let mut s = take!(st);
        let what = std::mem::take(&mut s.text_for);
        text_done(&win, &mut s, phone.as_ref(), &what, &text);
    });
    on!(win, st, phone, on_text_cancelled, || {
        take!(st).text_for.clear();
    });
    on!(win, st, phone, on_tp_stepped, |p, by| {
        let mut s = take!(st);
        s.ptime.step(p, by);
        show_time(&win, &s, phone.as_ref());
    });
    on!(win, st, phone, on_tp_half, |pm| {
        let mut s = take!(st);
        s.ptime.set_pm(pm);
        show_time(&win, &s, phone.as_ref());
    });
    on!(win, st, phone, on_tp_use, || {});
    on!(win, st, phone, on_tp_other_pressed, || {});
    on!(win, st, phone, on_dp_stepped, |p, by| {
        let mut s = take!(st);
        s.pdate.step(p, by);
        show_date(&win, &s);
    });
    on!(win, st, phone, on_dp_use, || {
        let mut s = take!(st);
        let what = std::mem::take(&mut s.date_for);
        let ms = picked_ms(&s, phone.as_ref());
        if !forms::date_picked(&win, &mut s, phone.as_ref(), &what, ms) {
            pages::date_picked(&win, &mut s, phone.as_ref(), &what, ms);
        }
    });
    on!(win, st, phone, on_so_another_way, || {
        othersync::code_closed();
        win.set_dialog(0);
    });
    on!(win, st, phone, on_so_closed, || {
        othersync::code_closed();
    });
    on!(win, st, phone, on_pw_done, |text| {
        let mut s = take!(st);
        let what = s.pass_for.clone();
        if what == "folder_pw" {
            if text.trim().is_empty() {
                return;
            }
            win.set_dialog(0);
            othersync::folder_password(&win, &s, phone.as_ref(), &text);
        } else if what == "backup_password" {
            if text.trim().is_empty() {
                return;
            }
            win.set_dialog(0);
            let r = phone.set_backup_password(Some(&text));
            say(
                &win,
                Some(r.map(|_| w("plenty_settings_saved")).unwrap_or_else(|e| e)),
            );
            show_settings(&win, &s, phone.as_ref());
        } else if let Some(kind) = what.strip_prefix("copy:").map(str::to_string) {
            win.set_dialog(0);
            take_copy(
                &win,
                &mut s,
                phone.as_ref(),
                &kind,
                Some(text.to_string()).filter(|p| !p.is_empty()),
            );
        }
    });
    on!(win, st, phone, on_pw_cancelled, || {
        let mut s = take!(st);
        if let Some(kind) = s.pass_for.strip_prefix("copy:").map(str::to_string) {
            take_copy(&win, &mut s, phone.as_ref(), &kind, None);
        }
    });
    on!(win, st, phone, on_undo, || {
        let mut s = take!(st);
        let Some(list) = s.undo.take() else { return };
        {
            let mut t = s.t();
            for (c, id) in &list {
                let _ = plants_logic::act::bring_back(&mut t, phone.as_ref(), c, id);
            }
        }
        win.set_message(SharedString::new());
        refresh(&win, &mut s, phone.as_ref());
    });
}

fn show_time(win: &PlantsWindow, st: &Ui, phone: &dyn AppPhone) {
    let h24 = st.region(phone).use_24_hour();
    let shown = st.ptime.shown(h24);
    win.set_tp_hour(shown.hour.into());
    win.set_tp_minute(shown.minute.into());
    win.set_tp_pm(shown.pm);
    win.set_tp_h24(h24);
    win.set_tp_words(shown.words.into());
}

/// Transfer between devices' copy (Plants' zip): to a file, or through the share sheet; locked when a password was
/// given.
fn take_copy(
    win: &PlantsWindow,
    st: &mut Ui,
    phone: &dyn AppPhone,
    kind: &str,
    password: Option<String>,
) {
    let out = {
        let mut t = st.t();
        plants_logic::data::export_zip(&mut t, phone)
    };
    let Ok((mut name, plain)) = out else {
        say(win, Some(w("plenty_move_failed")));
        return;
    };
    let bytes = match password {
        Some(p) => match plenty_crypto::locked::lock(&p, &plain, plenty_crypto::locked::ROUNDS) {
            Ok(b) => {
                name.push_str(".locked");
                b
            }
            Err(_) => {
                say(win, Some(w("plenty_move_failed")));
                return;
            }
        },
        None => plain,
    };
    if kind == "move_share" {
        if let Err(e) = phone.share_files(&[(name, "application/zip".into(), bytes)]) {
            say(win, Some(e));
        }
    } else {
        save_then_say(
            win,
            phone,
            &name,
            "application/zip",
            bytes,
            &w("plenty_settings_saved"),
        );
    }
}

/// Saves a file where the person picks, then says `said`.
pub(crate) fn save_then_say(
    win: &PlantsWindow,
    phone: &dyn AppPhone,
    name: &str,
    mime: &str,
    bytes: Vec<u8>,
    said: &str,
) {
    let w3 = win.as_weak();
    let said = said.to_string();
    phone.save_file(
        name,
        mime,
        bytes,
        Box::new(move |ok| {
            let _ = slint::invoke_from_event_loop(move || {
                if let Some(win) = w3.upgrade() {
                    win.set_can_undo(false);
                    win.set_message(
                        if ok {
                            said
                        } else {
                            "That couldn't be saved.".to_string()
                        }
                        .into(),
                    );
                }
            });
        }),
    );
}

fn show_date(win: &PlantsWindow, st: &Ui) {
    let shown = st.pdate.shown();
    win.set_dp_day(shown.day.into());
    win.set_dp_month(shown.month.into());
    win.set_dp_year(shown.year.into());
    win.set_dp_words(shown.words.into());
}

/// A line of words given.
fn text_done(win: &PlantsWindow, st: &mut Ui, phone: &dyn AppPhone, what: &str, text: &str) {
    if what == "my_name" {
        win.set_dialog(0);
        let name: String = text.trim().chars().take(60).collect();
        {
            let mut t = st.t();
            let _ = t.set("my_name", serde_json::json!(name));
        }
        show_settings(win, st, phone);
        return;
    }
    win.set_dialog(0);
    if !screens::text_done(win, st, phone, what, text)
        && !forms::text_done(win, st, phone, what, text)
    {
        pages::text_done(win, st, phone, what, text);
    }
}

/// A choice made for something of Plants'.
fn chose_own(win: &PlantsWindow, st: &mut Ui, phone: &dyn AppPhone, what: &str, v: &str) {
    if othersync::chose(win, st, phone, what, v) {
        return;
    }
    if screens::chose(win, st, phone, what, v) || forms::chose(win, st, phone, what, v) {
        return;
    }
    pages::chose(win, st, phone, what, v);
}

fn confirmed(win: &PlantsWindow, st: &mut Ui, phone: &dyn AppPhone, what: &str) {
    if othersync::confirmed(win, st, phone, what) {
        return;
    }
    if screens::confirmed(win, st, phone, what)
        || forms::confirmed(win, st, phone, what)
        || pages::confirmed(win, st, phone, what)
    {
        return;
    }
    match what {
        "leave" | "leave_all" => {
            let Some(c) = phone.client() else { return };
            let all = what == "leave_all";
            let k = st.k.clone();
            let weak = win.as_weak();
            let zone = phone.zone();
            let now = phone.now();
            std::thread::spawn(move || {
                let r = c.leave(all).map_err(|e| e.message);
                if r.is_ok() {
                    let mut t = kept::lock(&k);
                    plants_logic::connect::left(&mut t, &kept::Quiet { zone, now });
                }
                let _ = slint::invoke_from_event_loop(move || {
                    if let Some(win) = weak.upgrade() {
                        win.set_message(
                            r.map(|_| w("plenty_connect_left_keep"))
                                .unwrap_or_else(|e| e)
                                .into(),
                        );
                        win.invoke_tick();
                    }
                });
            });
            phone.every(jobs::SYNC, 0);
        }
        "bin_off" => {
            let mut t = st.t();
            t.state.shared.use_bin = false;
            let _ = t.save_state();
            drop(t);
            show_bin(win, st, phone);
        }
        "empty_bin" => {
            st.t().empty_bin(phone.now());
            show_bin(win, st, phone);
        }
        "" => {}
        other => {
            let app = st.ctx(phone).app;
            if let Some(d) = plenty_ui::actions::action(other, &app, &phone.android()) {
                do_action(win, st, phone, d);
            }
        }
    }
}

fn do_action(win: &PlantsWindow, st: &mut Ui, phone: &dyn AppPhone, d: plenty_ui::actions::Do) {
    use plenty_ui::actions::{Do, System};
    match d {
        Do::Open(url) => phone.open_link(&url),
        Do::Copy(text) => {
            phone.copy(&text);
            say(win, Some(w("plenty_crash_copied")));
        }
        Do::System(s) => phone.open_system(match s {
            System::Accessibility => "accessibility",
            System::Notifications => "notifications",
            System::AppDetails => "app",
        }),
        Do::Confirm {
            title,
            body,
            button,
            danger,
            then,
        } => {
            confirm(win, st, &then, &title, &body, &button, &w("cancel"), danger);
        }
        // Help and Send feedback: Plenty Core 0.33.0's own pages
        Do::Help => open_help(win),
        Do::Feedback => {
            win.set_feedback_details(phone.feedback_details().into());
            win.set_feedback_from(win.get_screen());
            win.set_screen(FEEDBACK_SCREEN);
        }
        Do::ResetSettings => {
            {
                let mut t = st.t();
                let _ = plants_logic::act::reset_settings(&mut t);
            }
            apply_look(win, st);
            phone.secure_screen(st.t().state.shared.hide_screens);
            show_settings(win, st, phone);
        }
    }
}

fn settings_action(win: &PlantsWindow, st: &mut Ui, phone: &dyn AppPhone, id: &str) {
    if othersync::action(win, st, phone, id) || pages::settings_action(win, st, phone, id) {
        return;
    }
    match id {
        // Transfer between devices' Scan another device's code (joining is Plenty Core's join flow now)
        "move_scan" => {
            let w3 = win.as_weak();
            with_camera(
                phone,
                Box::new(move |phone: &dyn AppPhone| {
                    phone.scan_code(
                        &w("plenty_scan_receive_prompt"),
                        Box::new(move |code| {
                            let Some(code) = code else { return };
                            let _ = slint::invoke_from_event_loop(move || {
                                if let Some(win) = w3.upgrade() {
                                    win.invoke_file_in(format!("move:{code}").into());
                                }
                            });
                        }),
                    );
                }),
            );
        }
        // What this app sent's Clear this list (Plenty Core 0.33.0's privacy round)
        x if privacy_action(x) => {}
        "sync_now" => {
            st.sync_now = SyncNow::Syncing;
            phone.run_job(jobs::SYNC, true);
        }
        "leave" => confirm(
            win,
            st,
            "leave",
            &w("plenty_connect_leave"),
            &w("plenty_connect_leave_one_confirm").replace("%1$s", &w("plenty_connect")),
            &w("plenty_connect_leave"),
            &w("cancel"),
            true,
        ),
        "leave_all" => confirm(
            win,
            st,
            "leave_all",
            &w("plenty_connect_leave_all"),
            &w("plenty_connect_leave_all_info"),
            &w("plenty_connect_leave_all"),
            &w("cancel"),
            true,
        ),
        "move_save" | "move_share" => {
            st.pass_for = format!("copy:{id}");
            ask_password(
                win,
                &w("plenty_protect_title"),
                &w("plenty_protect_body"),
                &w("ok"),
            );
            win.set_pw_cancel(w("plenty_protect_skip").into());
        }
        "move_nearby" => {
            let Some((host, package)) = phone.nearby() else {
                say(win, Some(w("plenty_move_no_wifi")));
                return;
            };
            let out = {
                let mut t = st.t();
                plants_logic::data::export_zip(&mut t, phone)
            };
            let Ok((_, bytes)) = out else { return };
            match plenty_backup::lan::send(&host, &package, "Plenty Plants", bytes) {
                Ok((offer, sender)) => {
                    if let Some((wd, ht, px)) = plenty_ui::qr::rgba(&offer.link(), 6) {
                        let buf = slint::SharedPixelBuffer::<slint::Rgba8Pixel>::clone_from_slice(
                            &px, wd, ht,
                        );
                        win.set_qr(slint::Image::from_rgba8(buf));
                    }
                    win.set_qr_title(w("plenty_move_nearby").into());
                    win.set_qr_label(w("plenty_move_nearby_qr").into());
                    win.set_qr_hint(fill("plenty_move_nearby_hint", &["Plenty Plants"]).into());
                    win.set_dialog(9);
                    let w3 = win.as_weak();
                    std::thread::spawn(move || {
                        let sent = sender.join().unwrap_or(false);
                        let _ = slint::invoke_from_event_loop(move || {
                            if let Some(win) = w3.upgrade() {
                                if win.get_dialog() == 9 {
                                    win.set_dialog(0);
                                }
                                if sent {
                                    win.set_message(w("plenty_move_nearby_done").into());
                                }
                            }
                        });
                    });
                }
                Err(_) => say(win, Some(w("plenty_move_no_wifi"))),
            }
        }
        "whats_stored" => {
            // Plenty Core's words and sizes (0.32.0) with Plants' own counts between them
            let own: Vec<String> = plants_logic::data::whats_stored(&st.t())
                .lines()
                .map(str::to_string)
                .collect();
            let (title, body) =
                plenty_ui::transfer::whats_stored(phone.data_dir().as_deref(), &own);
            confirm(win, st, "", &title, &body, &w("ok"), "", false);
        }
        "backup_folder" => {
            let k = st.k.clone();
            let w3 = win.as_weak();
            phone.pick_folder(Box::new(move |tree| {
                let Some(tree) = tree else { return };
                {
                    let mut t = kept::lock(&k);
                    t.state.own.backup_folder = Some(tree);
                    if t.state.own.backup_every == "OFF" {
                        t.state.own.backup_every = "DAILY".into();
                    }
                    let _ = t.save_state();
                }
                let _ = slint::invoke_from_event_loop(move || {
                    if let Some(win) = w3.upgrade() {
                        win.invoke_tick();
                    }
                });
            }));
            phone.every(jobs::BACKUP, 360);
        }
        "backup_now" => {
            let r = back_up(
                phone,
                phone.client(),
                &|t, b, n, l, keep| phone.backup_into(t, b, n, l, keep),
                &st.k,
            );
            say(
                win,
                Some(r.map(|_| w("plenty_backups_done")).unwrap_or_else(|e| e)),
            );
        }
        "add_widget" => {
            if !phone.add_widget() {
                say(
                    win,
                    Some("Touch and hold the home screen, then Widgets, then Plants.".into()),
                );
            }
        }
        // asks Android to add the Identify tile (Android 13 and newer); older phones are told how (Plenty Core 0.33.0)
        "add_tile" => {
            let w3 = win.as_weak();
            phone.request_tile(Box::new(move |added| {
                let _ = slint::invoke_from_event_loop(move || {
                    if let Some(win) = w3.upgrade() {
                        match added {
                            Some(true) => say(&win, Some("The Identify tile is in Quick Settings.".into())),
                            Some(false) => {}
                            None => say(
                                &win,
                                Some(
                                    "Pull down Quick Settings, tap the pencil, and drag Identify a plant into place."
                                        .into(),
                                ),
                            ),
                        }
                    }
                });
            }));
        }
        "notifications" => {
            if phone.notifications_allowed() {
                phone.open_system("notifications");
            } else {
                phone.ask("notifications");
            }
        }
        "camera" => {
            if phone.camera_allowed() {
                phone.open_system("app");
            } else {
                phone.ask("camera");
            }
        }
        "android_permissions" => phone.open_system("app"),
        "app_lock" => {
            let lock = st.t().state.lock.clone();
            let purpose = if lock.on {
                plenty_ui::lock::Purpose::TurnOff
            } else {
                plenty_ui::lock::Purpose::TurnOn
            };
            open_lock(win, purpose, &lock);
        }
        "bin" => {
            show_bin(win, st, phone);
            win.set_screen(5);
        }
        other => {
            let app = st.ctx(phone).app;
            if let Some(d) = plenty_ui::actions::action(other, &app, &phone.android()) {
                do_action(win, st, phone, d);
            }
        }
    }
}

/// A page row tapped: Homes and spots opens Plants' own screen in place of a page.
fn opened_own_screen(win: &PlantsWindow, st: &mut Ui, phone: &dyn AppPhone) -> bool {
    let Some(top) = st.nav.stack.last().cloned() else {
        return false;
    };
    if top == plants_logic::pages::HOMES {
        st.nav.back();
        pages::open(win, st, phone, "homes");
        return true;
    }
    false
}

fn wire_settings(win: &PlantsWindow, st: &Rc<RefCell<Ui>>, phone: &Rc<dyn AppPhone>) {
    on!(win, st, phone, on_open_settings, || {
        let mut s = take!(st);
        s.nav = Nav::default();
        push(&mut s, Place::Settings);
        show_settings(&win, &s, phone.as_ref());
        win.set_screen(1);
    });
    on!(win, st, phone, on_settings_back, || {
        let mut s = take!(st);
        if s.nav.back() {
            show_settings(&win, &s, phone.as_ref());
        } else {
            go_back(&win, &mut s, phone.as_ref());
        }
    });
    on!(win, st, phone, on_settings_searched, |q| {
        let mut s = take!(st);
        s.nav.query = q.to_string();
        show_settings(&win, &s, phone.as_ref());
    });
    on!(win, st, phone, on_settings_toggled, |sec, r, _on| {
        let mut s = take!(st);
        let cx = s.ctx(phone.as_ref());
        let row = {
            let sh = s.t().state.shared.clone();
            let s2 = &*s;
            s2.nav.row(
                &sh,
                &cx,
                &|id| own_page(s2, phone.as_ref(), id),
                sec as usize,
                r as usize,
            )
        };
        if let Some(row) = row {
            if let Tapped::Set(k, v) = s.nav.tap(&row) {
                set_value(&win, &mut s, phone.as_ref(), &k, &v, Some(&row));
            }
        }
        show_settings(&win, &s, phone.as_ref());
    });
    on!(win, st, phone, on_settings_tapped, |sec, r| {
        let mut s = take!(st);
        let cx = s.ctx(phone.as_ref());
        let row = {
            let sh = s.t().state.shared.clone();
            let s2 = &*s;
            s2.nav.row(
                &sh,
                &cx,
                &|id| own_page(s2, phone.as_ref(), id),
                sec as usize,
                r as usize,
            )
        };
        let Some(row) = row else { return };
        match s.nav.tap(&row) {
            Tapped::Opened => {
                if opened_own_screen(&win, &mut s, phone.as_ref()) {
                    return;
                }
                let privacy = s.nav.stack.last().map(String::as_str) == Some(ids::PRIVACY);
                if privacy
                    && s.t().state.shared.ask_about_screenshots()
                    && !phone.can_notice_screenshots()
                {
                    s.ss_back = 1;
                    win.set_screen(9);
                }
            }
            Tapped::Choose {
                title,
                options,
                chosen,
            } => {
                win.set_choice_title(title.into());
                win.set_choice_index(chosen as i32);
                win.set_choice_options(strings(options));
                win.set_dialog(1);
            }
            Tapped::Set(k, v) => set_value(&win, &mut s, phone.as_ref(), &k, &v, Some(&row)),
            Tapped::Action(id) => {
                if !othersync::row_action(&win, &mut s, phone.as_ref(), &id, r as usize) {
                    settings_action(&win, &mut s, phone.as_ref(), &id)
                }
            }
            Tapped::Colour => {
                if let Row::Colour {
                    title,
                    key,
                    palette,
                    chosen,
                    ..
                } = row.base().clone()
                {
                    open_colour(&win, &title, key, &palette, chosen);
                }
            }
            // Transfer between devices' buttons and What's stored (Plenty Core 0.32.0)
            Tapped::Move(m) => settings_action(&win, &mut s, phone.as_ref(), m.id()),
            Tapped::Open(url) => phone.open_link(&url),
            // Settings › Plenty Connect's Join Plenty Connect: Plenty Core's one join flow (0.33.0)
            Tapped::Join => open_join(&win, phone.as_ref()),
            Tapped::Nothing => {}
        }
        if win.get_screen() == 1 {
            show_settings(&win, &s, phone.as_ref());
        }
    });
    {
        let w2 = win.as_weak();
        let st2 = st.clone();
        let phone2 = phone.clone();
        wire_colour(win, move |key, c| {
            if let Some(win) = w2.upgrade() {
                let Ok(mut s) = st2.try_borrow_mut() else {
                    return;
                };
                set_value(
                    &win,
                    &mut s,
                    phone2.as_ref(),
                    key,
                    &Value::Int(i64::from(c)),
                    None,
                );
                show_settings(&win, &s, phone2.as_ref());
            }
        });
    }
    on!(win, st, phone, on_bin_restored, |i| {
        let mut s = take!(st);
        let row = s
            .t()
            .bin_rows()
            .get(usize::try_from(i).unwrap_or(usize::MAX))
            .cloned();
        if let Some((c, id, _, _, _)) = row {
            let r = {
                let mut t = s.t();
                plants_logic::act::bring_back(&mut t, phone.as_ref(), &c, &id)
            };
            if !matches!(r, Ok(true)) {
                say(&win, Some(w("plenty_bin_restore_failed")));
            }
        }
        s.thumbs.clear();
        show_bin(&win, &s, phone.as_ref());
    });
    on!(win, st, phone, on_bin_emptied, || {
        let mut s = take!(st);
        confirm(
            &win,
            &mut s,
            "empty_bin",
            &w("plenty_bin_empty"),
            &w("plenty_bin_empty_sure"),
            &w("plenty_bin_empty"),
            &w("cancel"),
            true,
        );
    });
    on!(win, st, phone, on_bin_use_toggled, |on| {
        let mut s = take!(st);
        if on {
            let mut t = s.t();
            t.state.shared.use_bin = true;
            let _ = t.save_state();
            drop(t);
            show_bin(&win, &s, phone.as_ref());
        } else {
            let (title, body, button, cancel) = plenty_ui::bin::turn_off();
            confirm(
                &win, &mut s, "bin_off", &title, &body, &button, &cancel, true,
            );
            win.set_bin_use(true);
        }
    });
    on!(win, st, phone, on_bin_export, || {
        let s = take!(st);
        let text = serde_json::Value::Array(
            s.t()
                .bin_rows()
                .iter()
                .map(|(c, id, title, kind, at)| serde_json::json!({"collection": c, "id": id, "title": title, "kind": kind, "at": at}))
                .collect(),
        )
        .to_string();
        phone.save_file(
            "plenty-plants-bin.json",
            "application/json",
            text.into_bytes(),
            Box::new(|_| {}),
        );
    });
    // a file, photos or a code handed back from a picker
    on!(win, st, phone, on_file_in, |tag| {
        let mut s = take!(st);
        let tag = tag.to_string();
        if let Some(code) = tag.strip_prefix("move:").filter(|c| !c.is_empty()) {
            let r = {
                let mut t = s.t();
                plants_logic::data::received(&mut t, phone.as_ref(), code)
            };
            say(&win, Some(r.unwrap_or_else(|e| e)));
            return;
        }
        if !screens::file_in(&win, &mut s, phone.as_ref(), &tag)
            && !forms::file_in(&win, &mut s, phone.as_ref(), &tag)
        {
            pages::file_in(&win, &mut s, phone.as_ref(), &tag);
        }
    });
}

fn wire_start(win: &PlantsWindow, st: &Rc<RefCell<Ui>>, phone: &Rc<dyn AppPhone>) {
    on!(win, st, phone, on_fo_start, || {
        let mut s = take!(st);
        {
            let mut t = s.t();
            t.state.welcomed = true;
            let _ = t.save_state();
        }
        to_tabs(&win, &mut s, phone.as_ref(), 0);
    });
    on!(win, st, phone, on_fo_backup, || {
        let w3 = win.as_weak();
        phone.pick_file(
            "*/*",
            Box::new(move |got| {
                if let Some(got) = got {
                    hand_in(&w3, "first:", vec![got]);
                }
            }),
        );
    });
    on!(win, st, phone, on_fo_join, || {
        let _ = &st;
        open_join(&win, phone.as_ref());
    });
    // Help's More help on the web (the app's page on plentysoftware.org), and Send feedback's Email it and Report
    // on GitHub (Plenty Core 0.33.0)
    on!(win, st, phone, on_help_web, || {
        let app = st.borrow().ctx(phone.as_ref()).app;
        if let Some(plenty_ui::actions::Do::Open(url)) =
            plenty_ui::actions::action("help_web", &app, &phone.android())
        {
            phone.open_link(&url);
        }
    });
    on!(
        win,
        st,
        phone,
        on_feedback_send,
        |email, message, details| {
            let app = st.borrow().ctx(phone.as_ref()).app;
            let form = plenty_ui::feedback::Form::new(&app, &phone.feedback_details());
            let link = if email {
                form.email(message.as_str(), details)
            } else {
                form.github(message.as_str(), details)
            };
            match link {
                Some(l) => phone.open_link(&l),
                None => say(
                    &win,
                    Some(plenty_ui::words::word("plenty_core_feedback_empty").to_string()),
                ),
            }
        }
    );
    on!(win, st, phone, on_fo_link_pressed, || {
        phone.open_link(plenty_ui::first_open::PRIVACY_URL);
    });
    on!(win, st, phone, on_join_back, || {
        let mut s = take!(st);
        let welcomed = s.t().state.welcomed;
        if welcomed {
            s.nav = Nav::default();
            s.nav.open(ids::CONNECT);
            show_settings(&win, &s, phone.as_ref());
            win.set_screen(1);
        } else {
            win.set_screen(2);
        }
    });
    on!(win, st, phone, on_join_pressed, || {
        let mut s = take!(st);
        let Some(link) = s.join_link.clone() else {
            return;
        };
        if win.get_j_button() == plenty_ui::words::word("plenty_got_it") {
            let welcomed = s.t().state.welcomed;
            if welcomed {
                s.nav = Nav::default();
                s.nav.open(ids::CONNECT);
                show_settings(&win, &s, phone.as_ref());
                win.set_screen(1);
            } else {
                {
                    let mut t = s.t();
                    t.state.welcomed = true;
                    let _ = t.save_state();
                }
                to_tabs(&win, &mut s, phone.as_ref(), 0);
            }
            return;
        }
        let name = win.get_j_name().trim().to_string();
        let given = if win.get_j_locked() || name.is_empty() {
            None
        } else {
            Some(name)
        };
        show_join(&win, &link, None, &plenty_ui::join::State::Joining);
        join(&win, phone.as_ref(), link, given, false);
    });
    on!(win, st, phone, on_synced, || {
        let s = take!(st);
        let m = s.t().state.own.sync_minutes;
        phone.every(jobs::SYNC, m);
        phone.run_job(jobs::SYNC, true);
    });
    on!(win, st, phone, on_tick, || {
        if let Ok(mut s) = st.try_borrow_mut() {
            if win.get_menu() == 0 && win.get_dialog() == 0 && !win.get_f_asking() {
                refresh(&win, &mut s, phone.as_ref());
            }
        }
    });
    // App lock
    {
        let st_get = st.clone();
        let st_put = st.clone();
        let w2 = win.as_weak();
        let phone2 = phone.clone();
        let phone3 = phone.clone();
        wire_lock(
            win,
            move || {
                st_get
                    .try_borrow()
                    .map(|s| s.t().state.lock.clone())
                    .unwrap_or_default()
            },
            move |lock, outcome| {
                let Ok(s) = st_put.try_borrow() else { return };
                {
                    let mut t = s.t();
                    t.state.lock = lock;
                    let _ = t.save_state();
                }
                if let Some(win) = w2.upgrade() {
                    if let Some(plenty_ui::lock::Outcome::On(said)) = outcome {
                        win.set_message(said.as_str().into());
                    }
                    if win.get_screen() == 1 {
                        show_settings(&win, &s, phone3.as_ref());
                    }
                }
            },
            move |then| phone2.ask_fingerprint(Box::new(move |a| then(a == 1))),
        );
    }
    {
        let w2 = win.as_weak();
        let st_life = st.clone();
        let phone2 = phone.clone();
        LIFE.with(|l| {
            *l.borrow_mut() = Some(Box::new(move |back| {
                let Some(win) = w2.upgrade() else { return };
                let now = now_ms();
                let Ok(mut s) = st_life.try_borrow_mut() else {
                    return;
                };
                if back {
                    let lock = s.t().state.lock.clone();
                    if !win.get_lock_shown() && lock.locks(now) {
                        open_lock(&win, plenty_ui::lock::Purpose::Open, &lock);
                        return;
                    }
                    if win.get_dialog() == 0 && win.get_menu() == 0 && !win.get_f_asking() {
                        refresh(&win, &mut s, phone2.as_ref());
                    }
                    refresh_outside(&win, &s, phone2.as_ref());
                    drop(s);
                    camera_answered(phone2.as_ref());
                    opened_again(&win, &st_life, &phone2);
                } else {
                    pages::light_off(&mut s, phone2.as_ref());
                    if !win.get_lock_shown() {
                        let mut t = s.t();
                        t.state.lock.left(now);
                        let _ = t.save_state();
                    }
                }
            }));
        });
    }
    on!(win, st, phone, on_check_screenshot, || {
        let Ok(s) = st.try_borrow() else { return };
        let ask = s.t().state.shared.ask_about_screenshots();
        drop(s);
        if !ask || !phone.screenshot_tried() {
            return;
        }
        if let Ok(mut s) = st.try_borrow_mut() {
            s.ss_back = win.get_screen();
        }
        win.set_screen(9);
    });
    for allow in [true, false] {
        let w2 = win.as_weak();
        let st = st.clone();
        let phone = phone.clone();
        let answer = move || {
            let Some(win) = w2.upgrade() else { return };
            let Ok(s) = st.try_borrow() else { return };
            let hide = {
                let mut t = s.t();
                t.state.shared.answer_screenshots(allow);
                let _ = t.save_state();
                t.state.shared.hide_screens
            };
            phone.secure_screen(hide);
            win.set_screen(s.ss_back);
            if s.ss_back == 1 {
                show_settings(&win, &s, phone.as_ref());
            }
        };
        if allow {
            win.on_ss_allowed(answer);
        } else {
            win.on_ss_kept_off(answer);
        }
    }
    on!(win, st, phone, on_screen_back, || {
        let mut s = take!(st);
        go_back(&win, &mut s, phone.as_ref());
    });
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing
)]
mod tests {
    /// Every word the app asks Plenty Core for by name is there.
    #[test]
    fn every_core_word_asked_for_is_there() {
        let sources = [
            include_str!("lib.rs"),
            include_str!("screens.rs"),
            include_str!("forms.rs"),
            include_str!("pages.rs"),
            include_str!("othersync.rs"),
            include_str!("../../logic/src/pages.rs"),
        ];
        let mut missing = Vec::new();
        for s in sources {
            for call in ["w(\"", "fill(\"", "word(\""] {
                for (at, _) in s.match_indices(call) {
                    let before = s.get(..at).and_then(|b| b.chars().last());
                    if before.is_some_and(|c| c.is_ascii_alphanumeric() || c == '_') {
                        continue;
                    }
                    let part = s.get(at + call.len()..).unwrap_or("");
                    let key: String = part
                        .chars()
                        .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
                        .collect();
                    let known = plenty_ui::words::has(&key) || key.starts_with("app_");
                    if !key.is_empty() && !known {
                        missing.push(key);
                    }
                }
            }
        }
        missing.sort();
        missing.dedup();
        assert!(missing.is_empty(), "missing words: {missing:?}");
    }

    /// Plants' own icons are all there.
    #[test]
    fn icons() {
        for n in ["pl-water", "pl-identify", "pl-diagnose", "pl-tools"] {
            assert!(super::app_icon(n).is_some(), "{n}");
        }
    }
}
