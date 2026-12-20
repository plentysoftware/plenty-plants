//! The things Plenty Plants keeps, in 0.20.4's shapes (its `Model.kt`): homes and their spots, plants with their care
//! journal, supplies and recent scans, plus the rewrite's progress updates (handover §9.3: a new plant field,
//! `progress`, that 0.20.4 never touches). Field names, kinds and defaults are 0.20.4's; every record keeps the fields
//! it doesn't know and writes them back. Times are milliseconds since 1970, as 0.20.4 kept them.

use serde_json::{json, Map, Value};

use crate::json::{self, Obj};

/// How much light a spot gets (or a plant needs), from dark to full sun (`key`, and its lux band).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Light {
    /// 50–800 lux.
    Low,
    /// 800–2,500 lux.
    Medium,
    /// 2,500–10,000 lux.
    Bright,
    /// 10,000 lux and more.
    Sun,
}

impl Light {
    /// Every band, darkest first.
    pub const ALL: [Light; 4] = [Light::Low, Light::Medium, Light::Bright, Light::Sun];

    /// The key kept in files (`low`, `medium`, `bright`, `sun`).
    pub fn key(self) -> &'static str {
        match self {
            Light::Low => "low",
            Light::Medium => "medium",
            Light::Bright => "bright",
            Light::Sun => "sun",
        }
    }

    /// The band's lux, lowest and highest.
    pub fn lux(self) -> (u32, u32) {
        match self {
            Light::Low => (50, 800),
            Light::Medium => (800, 2_500),
            Light::Bright => (2_500, 10_000),
            Light::Sun => (10_000, 120_000),
        }
    }

    /// The band for a key, None for anything else.
    pub fn of(key: &str) -> Option<Light> {
        Light::ALL.into_iter().find(|l| l.key() == key)
    }

    /// The band a light meter reading falls in.
    pub fn of_lux(lux: u32) -> Light {
        match lux {
            0..=799 => Light::Low,
            800..=2_499 => Light::Medium,
            2_500..=9_999 => Light::Bright,
            _ => Light::Sun,
        }
    }
}

/// Lux in foot-candles (shown when Format isn't metric): lux ÷ 10.764.
pub fn foot_candles(lux: f64) -> f64 {
    lux / 10.764
}

/// A home's climate: how watering changes through the year.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Climate {
    /// Hot all year, a wet and a dry season.
    Tropical,
    /// Warm, mild winters.
    Subtropical,
    /// Four seasons (the default).
    Temperate,
    /// Dry (picked by hand).
    Arid,
    /// Cold winters.
    Cool,
}

impl Climate {
    /// Every climate, in 0.20.4's order.
    pub const ALL: [Climate; 5] = [
        Climate::Tropical,
        Climate::Subtropical,
        Climate::Temperate,
        Climate::Arid,
        Climate::Cool,
    ];

    /// The key kept in files.
    pub fn key(self) -> &'static str {
        match self {
            Climate::Tropical => "tropical",
            Climate::Subtropical => "subtropical",
            Climate::Temperate => "temperate",
            Climate::Arid => "arid",
            Climate::Cool => "cool",
        }
    }

    /// The climate for a key; anything else is temperate (as 0.20.4).
    pub fn of(key: &str) -> Climate {
        Climate::ALL
            .into_iter()
            .find(|c| c.key() == key)
            .unwrap_or(Climate::Temperate)
    }

    /// A first guess from the latitude (people change it; arid only by hand): under 20° tropical, under 30°
    /// subtropical, under 42° temperate, else cool.
    pub fn guess(lat: f64) -> Climate {
        let a = lat.abs();
        if a < 20.0 {
            Climate::Tropical
        } else if a < 30.0 {
            Climate::Subtropical
        } else if a < 42.0 {
            Climate::Temperate
        } else {
            Climate::Cool
        }
    }
}

/// A place inside a home: a room, the patio, a garden bed.
#[derive(Debug, Clone, PartialEq)]
pub struct Spot {
    /// Its id.
    pub id: String,
    /// Its name.
    pub name: String,
    /// The light it gets (a [`Light`] key).
    pub light: String,
    /// Outside (rain and hot days count).
    pub outdoors: bool,
    /// The last light meter reading saved here (average lux), and when.
    pub lux: i32,
    /// When that reading was saved.
    pub lux_at: i64,
    /// Fields this version doesn't know.
    pub extra: Obj,
}

const SPOT_FIELDS: &[&str] = &["id", "name", "light", "outdoors", "lux", "luxAt"];

impl Spot {
    /// A new spot.
    pub fn new(id: &str, name: &str) -> Spot {
        Spot {
            id: id.into(),
            name: name.into(),
            light: Light::Medium.key().into(),
            outdoors: false,
            lux: 0,
            lux_at: 0,
            extra: Obj::new(),
        }
    }

    /// From 0.20.4's JSON (a spot with no id gets `new_id`).
    pub fn from_json(o: &Obj, new_id: &mut dyn FnMut() -> String) -> Spot {
        let id = json::text(o, "id");
        Spot {
            id: if id.is_empty() { new_id() } else { id },
            name: json::text(o, "name"),
            light: json::text_or(o, "light", Light::Medium.key()),
            outdoors: json::boolean(o, "outdoors"),
            lux: json::int(o, "lux"),
            lux_at: json::long(o, "luxAt"),
            extra: json::rest(o, SPOT_FIELDS),
        }
    }

    /// As 0.20.4 writes it.
    pub fn to_json(&self) -> Obj {
        let mut o = Obj::new();
        o.insert("id".into(), json!(self.id));
        o.insert("name".into(), json!(self.name));
        o.insert("light".into(), json!(self.light));
        o.insert("outdoors".into(), json!(self.outdoors));
        o.insert("lux".into(), json!(self.lux));
        o.insert("luxAt".into(), json!(self.lux_at));
        extend(&mut o, &self.extra);
        o
    }
}

/// Plenty Connect's bookkeeping on a home or plant (kept on this phone only, never in a record).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Remote {
    /// Its record id on the server ("" until it's there, or for this phone's own).
    pub remote: String,
    /// The server's revision of it.
    pub rev: i64,
    /// Changed here since it last went up.
    pub dirty: bool,
    /// Whose it is ("" yours; otherwise the owner's name as shown).
    pub owner: String,
    /// Who it's shared with on the server ("household", "private", or people).
    pub share: String,
}

/// The fields only this phone knows (left out of every record and Send once).
pub const LOCAL_FIELDS: &[&str] = &["remote", "rev", "dirty", "owner", "share", "viewOnly"];

impl Remote {
    fn read(o: &Obj) -> Remote {
        Remote {
            remote: json::text(o, "remote"),
            rev: json::long(o, "rev"),
            dirty: json::boolean(o, "dirty"),
            owner: json::text(o, "owner"),
            share: json::text(o, "share"),
        }
    }

    fn write(&self, o: &mut Obj) {
        o.insert("remote".into(), json!(self.remote));
        o.insert("rev".into(), json!(self.rev));
        o.insert("dirty".into(), json!(self.dirty));
        o.insert("owner".into(), json!(self.owner));
        o.insert("share".into(), json!(self.share));
    }

    /// This phone's own (no owner given).
    pub fn is_mine(&self) -> bool {
        self.owner.is_empty()
    }
}

/// A home: your own place, a family member's, a work desk. Each has its own weather and climate.
#[derive(Debug, Clone, PartialEq)]
pub struct Home {
    /// Its id.
    pub id: String,
    /// Its name.
    pub name: String,
    /// The town it's in, as picked from the place search ("Canberra, Australian Capital Territory").
    pub place: String,
    /// Latitude (0 with `lon` 0: no town yet).
    pub lat: f64,
    /// Longitude.
    pub lon: f64,
    /// Its [`Climate`] key.
    pub climate: String,
    /// Its spots.
    pub spots: Vec<Spot>,
    /// When it was made.
    pub created: i64,
    /// When it last changed (the last change wins between your phones).
    pub changed: i64,
    /// Plenty Connect's bookkeeping.
    pub remote: Remote,
    /// Fields this version doesn't know.
    pub extra: Obj,
}

const HOME_FIELDS: &[&str] = &[
    "id", "name", "place", "lat", "lon", "climate", "spots", "created", "changed", "remote", "rev",
    "dirty", "owner", "share",
];

impl Home {
    /// A new home made `now`.
    pub fn new(id: &str, name: &str, now: i64) -> Home {
        Home {
            id: id.into(),
            name: name.into(),
            place: String::new(),
            lat: 0.0,
            lon: 0.0,
            climate: Climate::Temperate.key().into(),
            spots: Vec::new(),
            created: now,
            changed: now,
            remote: Remote::default(),
            extra: Obj::new(),
        }
    }

    /// Whether a town has been picked.
    pub fn has_place(&self) -> bool {
        self.lat != 0.0 || self.lon != 0.0
    }

    /// One of its spots.
    pub fn spot(&self, id: &str) -> Option<&Spot> {
        self.spots.iter().find(|s| s.id == id)
    }

    /// From 0.20.4's JSON. `now` stands in for a missing `created`; a missing `changed` takes `created` (as 0.20.4).
    pub fn from_json(o: &Obj, now: i64, new_id: &mut dyn FnMut() -> String) -> Home {
        let id = json::text(o, "id");
        let created = json::long_or(o, "created", now);
        let changed = json::long(o, "changed");
        Home {
            id: if id.is_empty() { new_id() } else { id },
            name: json::text(o, "name"),
            place: json::text(o, "place"),
            lat: json::double_or(o, "lat", 0.0),
            lon: json::double_or(o, "lon", 0.0),
            climate: json::text_or(o, "climate", Climate::Temperate.key()),
            spots: json::objects(o, "spots")
                .map(|s| Spot::from_json(s, new_id))
                .collect(),
            created,
            changed: if changed > 0 { changed } else { created },
            remote: Remote::read(o),
            extra: json::rest(o, HOME_FIELDS),
        }
    }

    /// As 0.20.4 writes it (its bookkeeping included: the phone's own file).
    pub fn to_json(&self) -> Obj {
        let mut o = Obj::new();
        o.insert("id".into(), json!(self.id));
        o.insert("name".into(), json!(self.name));
        o.insert("place".into(), json!(self.place));
        o.insert("lat".into(), json!(self.lat));
        o.insert("lon".into(), json!(self.lon));
        o.insert("climate".into(), json!(self.climate));
        o.insert(
            "spots".into(),
            Value::Array(
                self.spots
                    .iter()
                    .map(|s| Value::Object(s.to_json()))
                    .collect(),
            ),
        );
        o.insert("created".into(), json!(self.created));
        o.insert("changed".into(), json!(self.changed));
        self.remote.write(&mut o);
        extend(&mut o, &self.extra);
        o
    }
}

/// The kinds of care a plant gets on a schedule (0.20.4's six, and the rewrite's progress update).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Task {
    /// Water.
    Water,
    /// Feed.
    Fertilise,
    /// Mist.
    Mist,
    /// Turn.
    Rotate,
    /// Repot.
    Repot,
    /// A Diagnose follow-up.
    Check,
    /// A progress update (new; key `progress`, handover §6.5).
    Progress,
}

impl Task {
    /// Every task, in the order Today lists them.
    pub const ALL: [Task; 7] = [
        Task::Water,
        Task::Fertilise,
        Task::Mist,
        Task::Rotate,
        Task::Repot,
        Task::Check,
        Task::Progress,
    ];

    /// The key kept in `every`, `last`, `snoozed` and the journal.
    pub fn key(self) -> &'static str {
        match self {
            Task::Water => "water",
            Task::Fertilise => "fertilise",
            Task::Mist => "mist",
            Task::Rotate => "rotate",
            Task::Repot => "repot",
            Task::Check => "check",
            Task::Progress => "progress",
        }
    }

    /// The task for a key.
    pub fn of(key: &str) -> Option<Task> {
        Task::ALL.into_iter().find(|t| t.key() == key)
    }

    /// Its name on Today and the care schedule.
    pub fn name(self) -> &'static str {
        match self {
            Task::Water => "Water",
            Task::Fertilise => "Feed",
            Task::Mist => "Mist",
            Task::Rotate => "Turn",
            Task::Repot => "Repot",
            Task::Check => "Check",
            Task::Progress => "Progress update",
        }
    }
}

/// The journal's kinds of entry (0.20.4's `LogEntry` kinds).
pub mod kind {
    /// Watered.
    pub const WATER: &str = "water";
    /// Fed.
    pub const FERTILISE: &str = "fertilise";
    /// Misted.
    pub const MIST: &str = "mist";
    /// Turned.
    pub const ROTATE: &str = "rotate";
    /// Repotted.
    pub const REPOT: &str = "repot";
    /// A follow-up checked.
    pub const CHECK: &str = "check";
    /// A note.
    pub const NOTE: &str = "note";
    /// A photo.
    pub const PHOTO: &str = "photo";
    /// A Diagnose.
    pub const DIAGNOSE: &str = "diagnose";
    /// Identified.
    pub const IDENTIFY: &str = "identify";
    /// Light measured.
    pub const LIGHT: &str = "light";
    /// Moved.
    pub const MOVED: &str = "moved";
    /// A task skipped this time.
    pub const SKIPPED: &str = "skipped";
    /// Added.
    pub const ADDED: &str = "added";

    /// What the journal says for a kind ("Watered", "Fed"); anything unknown reads "Added", as 0.20.4.
    pub fn done_name(kind: &str) -> &'static str {
        match kind {
            WATER => "Watered",
            FERTILISE => "Fed",
            MIST => "Misted",
            ROTATE => "Turned",
            REPOT => "Repotted",
            CHECK => "Checked",
            NOTE => "Note",
            PHOTO => "Photo",
            DIAGNOSE => "Diagnosed",
            IDENTIFY => "Identified",
            LIGHT => "Light measured",
            MOVED => "Moved",
            SKIPPED => "Skipped",
            "progress" => "Progress update",
            _ => "Added",
        }
    }
}

/// One thing that happened to a plant: watered, fed, moved, a photo, a diagnosis.
#[derive(Debug, Clone, PartialEq)]
pub struct LogEntry {
    /// Its id.
    pub id: String,
    /// What it was ([`kind`]).
    pub kind: String,
    /// When.
    pub at: i64,
    /// Who did it ("" is you; a name came from someone else in the household).
    pub by: String,
    /// Words with it.
    pub text: String,
    /// A photo file ("" for none).
    pub photo: String,
    /// Fields this version doesn't know.
    pub extra: Obj,
}

const LOG_FIELDS: &[&str] = &["id", "kind", "at", "by", "text", "photo"];

impl LogEntry {
    /// A new entry.
    pub fn new(id: &str, kind: &str, at: i64, by: &str, text: &str) -> LogEntry {
        LogEntry {
            id: id.into(),
            kind: kind.into(),
            at,
            by: by.into(),
            text: text.into(),
            photo: String::new(),
            extra: Obj::new(),
        }
    }

    /// From 0.20.4's JSON.
    pub fn from_json(o: &Obj, new_id: &mut dyn FnMut() -> String) -> LogEntry {
        let id = json::text(o, "id");
        LogEntry {
            id: if id.is_empty() { new_id() } else { id },
            kind: json::text(o, "kind"),
            at: json::long(o, "at"),
            by: json::text(o, "by"),
            text: json::text(o, "text"),
            photo: json::text(o, "photo"),
            extra: json::rest(o, LOG_FIELDS),
        }
    }

    /// As 0.20.4 writes it.
    pub fn to_json(&self) -> Obj {
        let mut o = Obj::new();
        o.insert("id".into(), json!(self.id));
        o.insert("kind".into(), json!(self.kind));
        o.insert("at".into(), json!(self.at));
        o.insert("by".into(), json!(self.by));
        o.insert("text".into(), json!(self.text));
        o.insert("photo".into(), json!(self.photo));
        extend(&mut o, &self.extra);
        o
    }
}

/// How a plant is doing, in a progress update.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Health {
    /// Thriving.
    Thriving,
    /// Doing OK.
    Ok,
    /// Struggling.
    Struggling,
}

impl Health {
    /// The key kept in records.
    pub fn key(self) -> &'static str {
        match self {
            Health::Thriving => "thriving",
            Health::Ok => "ok",
            Health::Struggling => "struggling",
        }
    }

    /// The health for a key.
    pub fn of(key: &str) -> Option<Health> {
        [Health::Thriving, Health::Ok, Health::Struggling]
            .into_iter()
            .find(|h| h.key() == key)
    }

    /// Its word.
    pub fn word(self) -> &'static str {
        match self {
            Health::Thriving => "Thriving",
            Health::Ok => "Doing OK",
            Health::Struggling => "Struggling",
        }
    }
}

/// A progress update (handover §6.5 and §9.3): photos, measurements (cm, one decimal; counts), how it's doing and a
/// note. Any of them may be missing.
#[derive(Debug, Clone, PartialEq)]
pub struct Progress {
    /// Its id.
    pub id: String,
    /// The day it's for.
    pub at: i64,
    /// Who added it ("" you).
    pub by: String,
    /// Photo files (up to 5).
    pub photos: Vec<String>,
    /// Height, cm.
    pub height: Option<f64>,
    /// Spread, cm.
    pub spread: Option<f64>,
    /// Leaves, a count.
    pub leaves: Option<f64>,
    /// Flowers or fruit, a count.
    pub flowers: Option<f64>,
    /// How it's doing ([`Health`] key, "" none).
    pub health: String,
    /// A note.
    pub note: String,
    /// When it last changed.
    pub changed: i64,
    /// Fields this version doesn't know.
    pub extra: Obj,
}

const PROGRESS_FIELDS: &[&str] = &[
    "id", "at", "by", "photos", "height", "spread", "leaves", "flowers", "health", "note",
    "changed",
];

impl Progress {
    /// From its record JSON.
    pub fn from_json(o: &Obj, new_id: &mut dyn FnMut() -> String) -> Progress {
        let id = json::text(o, "id");
        let at = json::long(o, "at");
        Progress {
            id: if id.is_empty() { new_id() } else { id },
            at,
            by: json::text(o, "by"),
            photos: json::words(o, "photos"),
            height: json::maybe_double(o, "height"),
            spread: json::maybe_double(o, "spread"),
            leaves: json::maybe_double(o, "leaves"),
            flowers: json::maybe_double(o, "flowers"),
            health: json::text(o, "health"),
            note: json::text(o, "note"),
            changed: json::long_or(o, "changed", at),
            extra: json::rest(o, PROGRESS_FIELDS),
        }
    }

    /// As the record writes it (a missing measurement is `null`).
    pub fn to_json(&self) -> Obj {
        let num = |v: Option<f64>| v.map(|f| json!(tidy(f))).unwrap_or(Value::Null);
        let mut o = Obj::new();
        o.insert("id".into(), json!(self.id));
        o.insert("at".into(), json!(self.at));
        o.insert("by".into(), json!(self.by));
        o.insert("photos".into(), json!(self.photos));
        o.insert("height".into(), num(self.height));
        o.insert("spread".into(), num(self.spread));
        o.insert("leaves".into(), num(self.leaves));
        o.insert("flowers".into(), num(self.flowers));
        o.insert(
            "health".into(),
            if self.health.is_empty() {
                Value::Null
            } else {
                json!(self.health)
            },
        );
        o.insert("note".into(), json!(self.note));
        o.insert("changed".into(), json!(self.changed));
        extend(&mut o, &self.extra);
        o
    }
}

/// A whole number written without ".0" (counts, and cm that happen to be whole).
fn tidy(f: f64) -> Value {
    if f.fract() == 0.0 && f.abs() < 1e15 {
        json!(f as i64)
    } else {
        json!(f)
    }
}

/// A plant's status.
pub mod status {
    /// Growing (the default).
    pub const GROWING: &str = "growing";
    /// On the wishlist.
    pub const WISHLIST: &str = "wishlist";
    /// A cutting or pup on the go.
    pub const PROPAGATING: &str = "propagating";
    /// Gone.
    pub const GONE: &str = "gone";
}

/// A plant's pet safety.
pub mod toxicity {
    /// Toxic to pets.
    pub const TOXIC: &str = "toxic";
    /// Not known to be toxic.
    pub const SAFE: &str = "safe";
}

/// A plant you look after (or one you'd like, or a cutting on the go).
#[derive(Debug, Clone, PartialEq)]
pub struct Plant {
    /// Its id.
    pub id: String,
    /// Its name.
    pub name: String,
    /// Its scientific name.
    pub scientific: String,
    /// Its family.
    pub family: String,
    /// The home it's in ("" none).
    pub home_id: String,
    /// The spot in that home ("" none).
    pub spot_id: String,
    /// Its [`status`].
    pub status: String,
    /// The care library entry it follows (its key), or "" for one set by hand.
    pub care_key: String,
    /// Days between each kind of care (0 or missing: not on a schedule), by task key. Unknown keys are kept.
    pub every: Vec<(String, i32)>,
    /// When each kind of care was last done, by task key.
    pub last: Vec<(String, i64)>,
    /// A task put off until then (Snooze), by task key.
    pub snoozed: Vec<(String, i64)>,
    /// [`toxicity`] or "" (not known).
    pub toxicity: String,
    /// Why it's toxic.
    pub toxic_note: String,
    /// The light it needs (a [`Light`] key, or "").
    pub light_need: String,
    /// Its pot, cm across (0 not set).
    pub pot_cm: i32,
    /// Notes.
    pub notes: String,
    /// Photo files, oldest first (the last is the one shown).
    pub photos: Vec<String>,
    /// The journal, oldest first (the newest 300 kept).
    pub log: Vec<LogEntry>,
    /// Progress updates (new in 0.21.0), oldest first; kept whole, outside the journal's 300.
    pub progress: Vec<Progress>,
    /// A cutting's or pup's parent plant.
    pub parent_id: String,
    /// A Home Assistant soil moisture sensor (entity id).
    pub sensor: String,
    /// Below this % the soil needs water.
    pub dry_below: i32,
    /// A Diagnose follow-up: check again then (0 none).
    pub check_at: i64,
    /// And why.
    pub check_why: String,
    /// When it was made.
    pub created: i64,
    /// When it last changed.
    pub changed: i64,
    /// Plenty Connect's bookkeeping.
    pub remote: Remote,
    /// Someone else's that you may only look at.
    pub view_only: bool,
    /// Fields this version doesn't know.
    pub extra: Obj,
}

const PLANT_FIELDS: &[&str] = &[
    "id",
    "name",
    "scientific",
    "family",
    "homeId",
    "spotId",
    "status",
    "careKey",
    "every",
    "last",
    "snoozed",
    "toxicity",
    "toxicNote",
    "lightNeed",
    "potCm",
    "notes",
    "photos",
    "log",
    "progress",
    "parentId",
    "sensor",
    "dryBelow",
    "checkAt",
    "checkWhy",
    "created",
    "changed",
    "remote",
    "rev",
    "dirty",
    "owner",
    "share",
    "viewOnly",
];

/// The newest journal entries a plant keeps (progress updates don't count).
pub const MAX_LOG: usize = 300;

/// A soil sensor's "needs water below" when none is set.
pub const DRY_BELOW: i32 = 25;

impl Plant {
    /// A new plant made `now`, growing, with no schedule.
    pub fn new(id: &str, name: &str, now: i64) -> Plant {
        Plant {
            id: id.into(),
            name: name.into(),
            scientific: String::new(),
            family: String::new(),
            home_id: String::new(),
            spot_id: String::new(),
            status: status::GROWING.into(),
            care_key: String::new(),
            every: Vec::new(),
            last: Vec::new(),
            snoozed: Vec::new(),
            toxicity: String::new(),
            toxic_note: String::new(),
            light_need: String::new(),
            pot_cm: 0,
            notes: String::new(),
            photos: Vec::new(),
            log: Vec::new(),
            progress: Vec::new(),
            parent_id: String::new(),
            sensor: String::new(),
            dry_below: DRY_BELOW,
            check_at: 0,
            check_why: String::new(),
            created: now,
            changed: now,
            remote: Remote::default(),
            view_only: false,
            extra: Obj::new(),
        }
    }

    /// The photo shown (the newest).
    pub fn photo(&self) -> &str {
        self.photos.last().map(String::as_str).unwrap_or("")
    }

    /// Growing or propagating (the ones with care due).
    pub fn is_growing(&self) -> bool {
        self.status == status::GROWING || self.status == status::PROPAGATING
    }

    /// Toxic to pets.
    pub fn is_toxic(&self) -> bool {
        self.toxicity == toxicity::TOXIC
    }

    /// Days between a task (0: not on a schedule).
    pub fn every(&self, t: Task) -> i32 {
        get(&self.every, t.key()).unwrap_or(0)
    }

    /// When a task was last done (0 never).
    pub fn last(&self, t: Task) -> i64 {
        get(&self.last, t.key()).unwrap_or(0)
    }

    /// When a task is snoozed until (0 not).
    pub fn snoozed(&self, t: Task) -> i64 {
        get(&self.snoozed, t.key()).unwrap_or(0)
    }

    /// Sets how often a task comes round (0 takes it off the schedule but keeps the key, as 0.20.4's map would).
    pub fn set_every(&mut self, t: Task, days: i32) {
        put(&mut self.every, t.key(), days);
    }

    /// Sets when a task was last done.
    pub fn set_last(&mut self, t: Task, at: i64) {
        put(&mut self.last, t.key(), at);
    }

    /// Snoozes a task until then.
    pub fn set_snoozed(&mut self, t: Task, until: i64) {
        put(&mut self.snoozed, t.key(), until);
    }

    /// Takes a task's snooze away.
    pub fn clear_snooze(&mut self, t: Task) {
        self.snoozed.retain(|(k, _)| k != t.key());
    }

    /// The words search looks through (name, scientific name, family, notes and status), lower case.
    pub fn search_text(&self) -> String {
        [
            &self.name,
            &self.scientific,
            &self.family,
            &self.notes,
            &self.status,
        ]
        .map(|s| s.as_str())
        .join(" ")
        .to_lowercase()
    }

    /// Every photo it names: its photos, its journal's and its progress updates'.
    pub fn all_photos(&self) -> Vec<String> {
        let mut out: Vec<String> = Vec::new();
        let names = self
            .photos
            .iter()
            .chain(self.log.iter().map(|e| &e.photo))
            .chain(self.progress.iter().flat_map(|p| p.photos.iter()));
        for n in names {
            if !n.is_empty() && !out.contains(n) {
                out.push(n.clone());
            }
        }
        out
    }

    /// From 0.20.4's JSON (or the rewrite's, with `progress`).
    pub fn from_json(o: &Obj, now: i64, new_id: &mut dyn FnMut() -> String) -> Plant {
        let id = json::text(o, "id");
        let st = json::text_or(o, "status", status::GROWING);
        Plant {
            id: if id.is_empty() { new_id() } else { id },
            name: json::text(o, "name"),
            scientific: json::text(o, "scientific"),
            family: json::text(o, "family"),
            home_id: json::text(o, "homeId"),
            spot_id: json::text(o, "spotId"),
            status: if st.is_empty() {
                status::GROWING.into()
            } else {
                st
            },
            care_key: json::text(o, "careKey"),
            every: map(o, "every", json::int),
            last: map(o, "last", json::long),
            snoozed: map(o, "snoozed", json::long),
            toxicity: json::text(o, "toxicity"),
            toxic_note: json::text(o, "toxicNote"),
            light_need: json::text(o, "lightNeed"),
            pot_cm: json::int(o, "potCm"),
            notes: json::text(o, "notes"),
            photos: json::words(o, "photos"),
            log: json::objects(o, "log")
                .map(|e| LogEntry::from_json(e, new_id))
                .collect(),
            progress: json::objects(o, "progress")
                .map(|e| Progress::from_json(e, new_id))
                .collect(),
            parent_id: json::text(o, "parentId"),
            sensor: json::text(o, "sensor"),
            dry_below: json::int_or(o, "dryBelow", DRY_BELOW),
            check_at: json::long(o, "checkAt"),
            check_why: json::text(o, "checkWhy"),
            created: json::long_or(o, "created", now),
            changed: json::long_or(o, "changed", now),
            remote: Remote::read(o),
            view_only: json::boolean(o, "viewOnly"),
            extra: json::rest(o, PLANT_FIELDS),
        }
    }

    /// As 0.20.4 writes it, with `progress` after the journal (0.20.4 reads past it). Its bookkeeping is included:
    /// the phone's own file.
    pub fn to_json(&self) -> Obj {
        let mut o = Obj::new();
        o.insert("id".into(), json!(self.id));
        o.insert("name".into(), json!(self.name));
        o.insert("scientific".into(), json!(self.scientific));
        o.insert("family".into(), json!(self.family));
        o.insert("homeId".into(), json!(self.home_id));
        o.insert("spotId".into(), json!(self.spot_id));
        o.insert("status".into(), json!(self.status));
        o.insert("careKey".into(), json!(self.care_key));
        o.insert("every".into(), pairs(&self.every));
        o.insert("last".into(), pairs(&self.last));
        o.insert("snoozed".into(), pairs(&self.snoozed));
        o.insert("toxicity".into(), json!(self.toxicity));
        o.insert("toxicNote".into(), json!(self.toxic_note));
        o.insert("lightNeed".into(), json!(self.light_need));
        o.insert("potCm".into(), json!(self.pot_cm));
        o.insert("notes".into(), json!(self.notes));
        o.insert("photos".into(), json!(self.photos));
        o.insert(
            "log".into(),
            Value::Array(
                self.log
                    .iter()
                    .map(|e| Value::Object(e.to_json()))
                    .collect(),
            ),
        );
        o.insert(
            "progress".into(),
            Value::Array(
                self.progress
                    .iter()
                    .map(|e| Value::Object(e.to_json()))
                    .collect(),
            ),
        );
        o.insert("parentId".into(), json!(self.parent_id));
        o.insert("sensor".into(), json!(self.sensor));
        o.insert("dryBelow".into(), json!(self.dry_below));
        o.insert("checkAt".into(), json!(self.check_at));
        o.insert("checkWhy".into(), json!(self.check_why));
        o.insert("created".into(), json!(self.created));
        o.insert("changed".into(), json!(self.changed));
        self.remote.write(&mut o);
        o.insert("viewOnly".into(), json!(self.view_only));
        extend(&mut o, &self.extra);
        o
    }
}

fn get<T: Copy>(list: &[(String, T)], key: &str) -> Option<T> {
    list.iter().find(|(k, _)| k == key).map(|(_, v)| *v)
}

fn put<T>(list: &mut Vec<(String, T)>, key: &str, v: T) {
    if let Some(e) = list.iter_mut().find(|(k, _)| k == key) {
        e.1 = v;
    } else {
        list.push((key.into(), v));
    }
}

fn map<T>(o: &Obj, key: &str, read: impl Fn(&Obj, &str) -> T) -> Vec<(String, T)> {
    json::obj(o, key)
        .map(|m| m.keys().map(|k| (k.clone(), read(m, k))).collect())
        .unwrap_or_default()
}

fn pairs<T: Into<Value> + Copy>(list: &[(String, T)]) -> Value {
    let mut m = Map::new();
    for (k, v) in list {
        m.insert(k.clone(), (*v).into());
    }
    Value::Object(m)
}

fn extend(o: &mut Obj, extra: &Obj) {
    for (k, v) in extra {
        if !o.contains_key(k) {
            o.insert(k.clone(), v.clone());
        }
    }
}

/// Something kept for the plants: fertiliser, potting mix, pots, neem oil.
#[derive(Debug, Clone, PartialEq)]
pub struct Supply {
    /// Its id.
    pub id: String,
    /// Its name.
    pub name: String,
    /// How much ("2 bags").
    pub amount: String,
    /// Running low.
    pub low: bool,
    /// A note.
    pub note: String,
    /// Fields this version doesn't know.
    pub extra: Obj,
}

const SUPPLY_FIELDS: &[&str] = &["id", "name", "amount", "low", "note"];

impl Supply {
    /// From 0.20.4's JSON.
    pub fn from_json(o: &Obj, new_id: &mut dyn FnMut() -> String) -> Supply {
        let id = json::text(o, "id");
        Supply {
            id: if id.is_empty() { new_id() } else { id },
            name: json::text(o, "name"),
            amount: json::text(o, "amount"),
            low: json::boolean(o, "low"),
            note: json::text(o, "note"),
            extra: json::rest(o, SUPPLY_FIELDS),
        }
    }

    /// As 0.20.4 writes it.
    pub fn to_json(&self) -> Obj {
        let mut o = Obj::new();
        o.insert("id".into(), json!(self.id));
        o.insert("name".into(), json!(self.name));
        o.insert("amount".into(), json!(self.amount));
        o.insert("low".into(), json!(self.low));
        o.insert("note".into(), json!(self.note));
        extend(&mut o, &self.extra);
        o
    }
}

/// A scan that's been looked at, kept for Recent scans (the newest 40).
#[derive(Debug, Clone, PartialEq)]
pub struct Scan {
    /// Its id.
    pub id: String,
    /// `identify` or `diagnose`.
    pub kind: String,
    /// When.
    pub at: i64,
    /// Its title ("Monstera").
    pub title: String,
    /// Its line ("91% · Monstera deliciosa").
    pub detail: String,
    /// The plant it was for ("" none).
    pub plant_id: String,
    /// Its photo.
    pub photo: String,
    /// The whole result, to open it again (JSON in words).
    pub data: String,
    /// Fields this version doesn't know.
    pub extra: Obj,
}

const SCAN_FIELDS: &[&str] = &[
    "id", "kind", "at", "title", "detail", "plantId", "photo", "data",
];

/// Recent scans kept.
pub const MAX_SCANS: usize = 40;

impl Scan {
    /// From 0.20.4's JSON.
    pub fn from_json(o: &Obj, new_id: &mut dyn FnMut() -> String) -> Scan {
        let id = json::text(o, "id");
        Scan {
            id: if id.is_empty() { new_id() } else { id },
            kind: json::text(o, "kind"),
            at: json::long(o, "at"),
            title: json::text(o, "title"),
            detail: json::text(o, "detail"),
            plant_id: json::text(o, "plantId"),
            photo: json::text(o, "photo"),
            data: json::text(o, "data"),
            extra: json::rest(o, SCAN_FIELDS),
        }
    }

    /// As 0.20.4 writes it.
    pub fn to_json(&self) -> Obj {
        let mut o = Obj::new();
        o.insert("id".into(), json!(self.id));
        o.insert("kind".into(), json!(self.kind));
        o.insert("at".into(), json!(self.at));
        o.insert("title".into(), json!(self.title));
        o.insert("detail".into(), json!(self.detail));
        o.insert("plantId".into(), json!(self.plant_id));
        o.insert("photo".into(), json!(self.photo));
        o.insert("data".into(), json!(self.data));
        extend(&mut o, &self.extra);
        o
    }
}

/// Adds a scan to the recent ones, keeping the newest [`MAX_SCANS`], newest first.
pub fn add_scan(scans: &mut Vec<Scan>, s: Scan) {
    scans.push(s);
    scans.sort_by_key(|s| std::cmp::Reverse(s.at));
    scans.truncate(MAX_SCANS);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn no_id() -> impl FnMut() -> String {
        let mut n = 0;
        move || {
            n += 1;
            format!("new{n}")
        }
    }

    // 0.20.4's ModelTest, each case a vector
    #[test]
    fn light_bands() {
        assert_eq!(Light::of_lux(0), Light::Low);
        assert_eq!(Light::of_lux(799), Light::Low);
        assert_eq!(Light::of_lux(800), Light::Medium);
        assert_eq!(Light::of_lux(2500), Light::Bright);
        assert_eq!(Light::of_lux(10_000), Light::Sun);
        assert_eq!(Light::of_lux(100_000), Light::Sun);
        assert_eq!(Light::of("nonsense"), None);
        assert!((foot_candles(1076.4) - 100.0).abs() < 1e-9);
    }

    #[test]
    fn climate_guess() {
        assert_eq!(Climate::guess(-16.9), Climate::Tropical); // Cairns
        assert_eq!(Climate::guess(-27.5), Climate::Subtropical); // Brisbane
        assert_eq!(Climate::guess(-37.8), Climate::Temperate); // Melbourne
        assert_eq!(Climate::guess(-42.9), Climate::Cool); // Hobart
        assert_eq!(Climate::of("nonsense"), Climate::Temperate);
    }

    #[test]
    fn plant_round_trip() {
        let mut p = Plant::new("p1", "Monstera", 5);
        p.scientific = "Monstera deliciosa".into();
        p.home_id = "h".into();
        p.spot_id = "s".into();
        p.set_every(Task::Water, 7);
        p.set_every(Task::Fertilise, 28);
        p.set_last(Task::Water, 1234);
        p.toxicity = toxicity::TOXIC.into();
        p.photos = vec!["a.jpg".into(), "b.jpg".into()];
        p.log = vec![LogEntry::new("l", kind::WATER, 99, "Declan", "")];
        p.sensor = "sensor.x".into();
        p.dry_below = 30;
        let text = serde_json::to_string(&p.to_json()).unwrap();
        let back = Plant::from_json(&json::object(&text).unwrap(), 0, &mut no_id());
        assert_eq!(back, p);
        assert_eq!(back.every(Task::Water), 7);
        assert_eq!(back.every(Task::Fertilise), 28);
        assert_eq!(back.last(Task::Water), 1234);
        assert_eq!(back.photo(), "b.jpg");
        assert_eq!(back.log[0].by, "Declan");
        assert!(back.is_toxic() && back.is_growing());
    }

    #[test]
    fn home_round_trip() {
        let mut h = Home::new("h", "Home", 1);
        h.place = "Canberra".into();
        h.lat = -35.3;
        h.lon = 149.1;
        h.climate = Climate::Tropical.key().into();
        let mut lounge = Spot::new("s1", "Lounge");
        lounge.lux = 1800;
        let mut out = Spot::new("s2", "Outside");
        out.light = Light::Sun.key().into();
        out.outdoors = true;
        h.spots = vec![lounge, out];
        let back = Home::from_json(&h.to_json(), 0, &mut no_id());
        assert!(back.has_place());
        assert_eq!(back.spots.len(), 2);
        assert_eq!(back.spots[0].lux, 1800);
        assert!(back.spots[1].outdoors);
        assert_eq!(back.spot("s2"), Some(&back.spots[1]));
        assert!(!Home::new("x", "x", 0).has_place());
    }

    // 0.20.4's Plants020Test.homeKeepsChanged
    #[test]
    fn home_keeps_changed() {
        let mut h = Home::new("d", "Desk", 10);
        h.changed = 20;
        assert_eq!(Home::from_json(&h.to_json(), 0, &mut no_id()).changed, 20);
        let mut old = h.to_json();
        old.remove("changed");
        assert_eq!(Home::from_json(&old, 0, &mut no_id()).changed, 10);
    }

    #[test]
    fn a_file_from_0204_reads_as_0204_reads_it() {
        // written the way Android's org.json lays out 0.20.4's plants.json entries, with a field from the future
        let text = r#"{"id":"","name":"Fern","status":"","every":{"water":"5","future":3},"last":{"water":1.7E12},
            "photos":["x.jpg",""],"log":[{"kind":"water","at":"100"}],"dryBelow":"20","viewOnly":"true","new":{"a":1}}"#;
        let p = Plant::from_json(&json::object(text).unwrap(), 42, &mut no_id());
        assert_eq!(p.id, "new1");
        assert_eq!(p.status, status::GROWING);
        assert_eq!(p.every(Task::Water), 5);
        assert_eq!(p.every.len(), 2); // "future" kept
        assert_eq!(p.last(Task::Water), 1_700_000_000_000);
        assert_eq!(p.photos, vec!["x.jpg"]);
        assert_eq!(p.log[0].at, 100);
        assert_eq!(p.dry_below, 20);
        assert!(p.view_only);
        assert_eq!(p.created, 42);
        assert_eq!(p.to_json().get("new"), Some(&json!({"a": 1})));
    }

    #[test]
    fn progress_round_trip() {
        let text = r#"{"id":"u1","at":10,"by":"","photos":["a.jpg"],"height":82.5,"spread":null,"leaves":14,"health":"thriving","note":"n","future":true}"#;
        let u = Progress::from_json(&json::object(text).unwrap(), &mut no_id());
        assert_eq!(u.height, Some(82.5));
        assert_eq!(u.spread, None);
        assert_eq!(u.leaves, Some(14.0));
        assert_eq!(u.changed, 10);
        let o = u.to_json();
        assert_eq!(o.get("leaves"), Some(&json!(14)));
        assert_eq!(o.get("spread"), Some(&Value::Null));
        assert_eq!(o.get("flowers"), Some(&Value::Null));
        assert_eq!(o.get("future"), Some(&json!(true)));
        assert_eq!(Health::of("ok").map(Health::word), Some("Doing OK"));
    }

    #[test]
    fn scans_keep_the_newest_forty() {
        let mut list = Vec::new();
        for i in 0..45 {
            let o =
                json::object(&format!(r#"{{"id":"s{i}","kind":"identify","at":{i}}}"#)).unwrap();
            add_scan(&mut list, Scan::from_json(&o, &mut no_id()));
        }
        assert_eq!(list.len(), 40);
        assert_eq!(list[0].at, 44);
        assert_eq!(list[39].at, 5);
    }

    #[test]
    fn all_photos_once_each() {
        let mut p = Plant::new("p", "P", 0);
        p.photos = vec!["a.jpg".into(), "b.jpg".into()];
        let mut e = LogEntry::new("l", kind::PHOTO, 1, "", "");
        e.photo = "b.jpg".into();
        p.log.push(e);
        let o = json::object(r#"{"id":"u","at":1,"photos":["c.jpg","a.jpg"]}"#).unwrap();
        p.progress.push(Progress::from_json(&o, &mut no_id()));
        assert_eq!(p.all_photos(), vec!["a.jpg", "b.jpg", "c.jpg"]);
    }
}
