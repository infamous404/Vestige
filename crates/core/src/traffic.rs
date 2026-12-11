//! Traffic on My computer (`docs/design/traffic.md`): what the programs of this computer did on
//! the internet while the person watches.
//!
//! Pure: readings in ([`Sample`]), a view out ([`TrafficView`]). Nothing here reads the system,
//! saves, logs or sends anything; the app keeps a [`Watch`] in memory while "Watching" is on and
//! drops it at stop.
//!
//! What is counted, honestly:
//! - **Linux**: bytes per TCP connection (the kernel's own counters), so bytes per program and
//!   per server. UDP is not counted. A connection that opens and closes between two readings is
//!   missed, so every byte figure is "about".
//! - **Windows**: no bytes per program without admin rights; activity comes from connections
//!   (open, new). The computer's total comes from the network adapter on both systems.

use std::collections::btree_map::Entry;
use std::collections::{BTreeMap, BTreeSet, HashMap, VecDeque};
use std::net::IpAddr;

use serde::{Deserialize, Serialize};

use crate::connections::{
    Country, KnownProgram, KnownSummary, Os, Place, Reach, Snapshot, Tag, TagNote, classify,
    known_summary, reach,
};

/// Seconds between two readings.
pub const SAMPLE_SECS: u64 = 2;
/// Watching stops by itself after this many minutes ("Start again" restarts it).
pub const MAX_MINUTES: u64 = 60;
/// Most programs and servers kept in one watch (memory stays bounded).
pub const MAX_PROGRAMS: usize = 200;
pub const MAX_SERVERS: usize = 2_000;
/// Sent this much in one watch (Linux), a program is "worth a look": a large upload is not bad
/// in itself (backups, video calls), but the person may want to know.
pub const LARGE_UPLOAD: u64 = 50 * 1_000_000;
/// Most servers per program in the view (the most recent first); the count says how many more.
pub const VIEW_SERVERS: usize = 50;
/// Bars of the computer's timeline in the view.
pub const VIEW_BARS: usize = 60;
/// "Get more detail" on Windows: Npcap's official download page. Opened only through the
/// two-step "this leaves Vestige" link flow, by this id; Vestige never downloads it.
pub const NPCAP_LINK_ID: &str = "npcap";
pub const NPCAP_URL: &str = "https://npcap.com/#download";
/// Events the view keeps (newest first).
pub const VIEW_EVENTS: usize = 50;
/// Ports listed per service.
pub const VIEW_PORTS: usize = 8;

/// Readings kept for the computer's timeline (one hour at one reading every two seconds).
const TIMELINE_POINTS: usize = (MAX_MINUTES * 60 / SAMPLE_SECS) as usize;
/// Readings used for a program's activity (the last 30 seconds).
const RECENT_TICKS: usize = 15;
/// Linux, bytes per second: at least this much is "active", this much more is "busy".
const ACTIVE_RATE: u64 = 1_000;
const BUSY_RATE: u64 = 100_000;
/// Windows, new connections in the last 30 seconds: at least this many is "busy".
const BUSY_NEW: u32 = 10;
/// Open internet connections: at least this many is "busy" (both systems).
const BUSY_OPEN: u32 = 20;

/// Bytes of one TCP connection since it opened (Linux).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct SocketBytes {
    /// Matches [`crate::connections::Connection::socket`].
    pub socket: u64,
    pub sent: u64,
    pub received: u64,
}

/// One network adapter's counters since the computer started (loopback left out). The name
/// stays in memory only.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Adapter {
    pub name: String,
    pub sent: u64,
    pub received: u64,
}

/// One reading of the system.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Sample {
    pub snapshot: Snapshot,
    /// Bytes per TCP connection (Linux); `None` where the system gives none without admin.
    pub bytes: Option<Vec<SocketBytes>>,
    pub adapters: Vec<Adapter>,
}

/// How busy a program is right now, from the last 30 seconds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Activity {
    /// No internet connection open and nothing in the last 30 seconds.
    Idle,
    /// Connections open, little or no data.
    Quiet,
    Active,
    Busy,
}

/// Bytes the computer sent and received since watching started.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Totals {
    pub sent: u64,
    pub received: u64,
}

/// One bar of the computer's timeline.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Point {
    /// Unix time of the bar's last reading.
    pub at: u64,
    /// Most internet connections open at once during the bar.
    pub connections: u32,
    /// New internet connections during the bar.
    pub new_connections: u32,
    /// Bytes the busiest adapter sent and received during the bar.
    pub sent: u64,
    pub received: u64,
}

/// One server a program talked to while watching.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ServerTraffic {
    pub address: IpAddr,
    pub port: u16,
    /// Offline country and network operator, approximate.
    pub place: Option<Place>,
    pub first_seen: u64,
    pub last_seen: u64,
    pub open_now: bool,
    /// Linux, or packet capture (expert mode).
    pub sent: Option<u64>,
    pub received: Option<u64>,
    /// The name a DNS answer gave this address while capturing (expert mode). Memory only.
    #[serde(default)]
    pub name: Option<String>,
}

/// One program in the view.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProgramTraffic {
    pub name: Option<String>,
    pub path: Option<String>,
    pub tag: Tag,
    pub note: Option<TagNote>,
    pub known: Option<KnownSummary>,
    pub activity: Activity,
    /// Internet connections open at the last reading.
    pub open_now: u32,
    /// New internet connections since watching started.
    pub new_connections: u32,
    /// Linux only: bytes since watching started (about).
    pub sent: Option<u64>,
    pub received: Option<u64>,
    /// First seen on the internet after watching started (this session only).
    pub first_time: bool,
    pub worth_a_look: bool,
    pub first_seen: u64,
    /// Last reading where it had a connection open or a new one.
    pub last_active: u64,
    /// Activity of the last minutes, one value per reading, oldest first (for a small chart).
    pub recent: Vec<Activity>,
    /// The most recent servers first, at most [`VIEW_SERVERS`].
    pub servers: Vec<ServerTraffic>,
    /// Every server this program talked to while watching.
    pub servers_total: u32,
}

/// Counts for the summary sentence (no name or address).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct TrafficOverview {
    pub os: Option<Os>,
    /// Readings so far (0 or 1: "Waiting for the first reading").
    pub readings: u32,
    /// Programs with an internet connection open now.
    pub active_now: u32,
    /// Programs seen on the internet since watching started.
    pub programs: u32,
    pub servers: u32,
    pub countries: u32,
    pub worth_a_look: u32,
    pub first_time: u32,
    /// The busiest program right now is "busy" (a calm note explains it).
    pub busy: u32,
    /// "First time" means first time Vestige ever saw the program (the opt-in memory is on),
    /// not just since watching started.
    #[serde(default)]
    pub remembers: bool,
}

/// What the Traffic tab shows.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TrafficView {
    pub os: Os,
    pub demo: bool,
    pub started_at: u64,
    pub last_at: u64,
    /// Bytes per program are known (Linux).
    pub bytes_per_program: bool,
    /// The computer's total since watching started; `None` until two readings.
    pub total: Option<Totals>,
    pub timeline: Vec<Point>,
    /// Seconds one timeline bar covers.
    pub bar_secs: u64,
    /// "Worth a look" first, then the busiest.
    pub programs: Vec<ProgramTraffic>,
    pub overview: TrafficOverview,
    /// A limit was reached; later programs or servers were not added.
    pub capped: bool,
    /// Packet capture (expert mode), while it is on.
    #[serde(default)]
    pub capture: Option<CaptureView>,
    /// Where the servers are, by country, the most servers first ("Where it goes").
    #[serde(default)]
    pub countries: Vec<CountryTraffic>,
    /// The servers by well-known service (their port), the most servers first.
    #[serde(default)]
    pub services: Vec<ServiceTraffic>,
    /// What happened while watching, newest first, at most [`VIEW_EVENTS`].
    #[serde(default)]
    pub events: Vec<TrafficEvent>,
}

/// The servers of one country while watching.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CountryTraffic {
    pub country: Country,
    pub servers: u32,
    pub programs: u32,
    /// Linux, or packet capture (expert mode).
    pub sent: Option<u64>,
    pub received: Option<u64>,
}

/// A well-known service, from the server's port (IANA's service name registry). A port says
/// what a server usually offers, not what it really did.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Service {
    SecureWeb,
    Web,
    Dns,
    SecureDns,
    Time,
    MailSend,
    MailRead,
    RemoteShell,
    Vpn,
    Calls,
    Other,
}

impl Service {
    #[must_use]
    pub fn of(port: u16) -> Self {
        match port {
            443 | 8443 => Self::SecureWeb,
            80 | 8080 => Self::Web,
            53 => Self::Dns,
            853 => Self::SecureDns,
            123 => Self::Time,
            25 | 465 | 587 => Self::MailSend,
            110 | 143 | 993 | 995 => Self::MailRead,
            22 => Self::RemoteShell,
            500 | 1194 | 1701 | 1723 | 4500 | 51820 => Self::Vpn,
            3478 | 3479 | 5349 => Self::Calls,
            _ => Self::Other,
        }
    }

    #[must_use]
    pub fn message_id(self) -> &'static str {
        match self {
            Self::SecureWeb => "service-secure-web",
            Self::Web => "service-web",
            Self::Dns => "service-dns",
            Self::SecureDns => "service-secure-dns",
            Self::Time => "service-time",
            Self::MailSend => "service-mail-send",
            Self::MailRead => "service-mail-read",
            Self::RemoteShell => "service-remote-shell",
            Self::Vpn => "service-vpn",
            Self::Calls => "service-calls",
            Self::Other => "service-other",
        }
    }
}

/// The servers of one service while watching.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ServiceTraffic {
    pub service: Service,
    /// The ports seen, lowest first (at most [`VIEW_PORTS`]).
    pub ports: Vec<u16>,
    pub servers: u32,
    pub programs: u32,
    /// Linux, or packet capture (expert mode).
    pub sent: Option<u64>,
    pub received: Option<u64>,
}

/// What an event says.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum EventKind {
    /// A program used the internet for the first time (this watch, or ever with the opt-in).
    FirstTime,
    /// The first server in a country not seen before in this watch.
    NewCountry,
    /// A program worth a look.
    WorthALook,
}

/// One line of the events timeline.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TrafficEvent {
    pub at: u64,
    pub kind: EventKind,
    /// The program's name (`None`: the system did not say).
    pub program: Option<String>,
    /// For [`EventKind::NewCountry`].
    pub country: Option<Country>,
}

/// Expert mode: where packet capture stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CaptureState {
    Starting,
    Running,
    /// The library could not be loaded.
    NotLoaded,
    /// The library lists no network adapter it can open.
    NoAdapter,
    /// The adapter could not be opened: usually missing admin (root) rights.
    NeedsRights,
    /// Reading stopped with an error.
    Failed,
}

/// Expert mode: what packet capture adds, as counts. Packet contents are never kept or shown.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct CaptureView {
    pub state: CaptureState,
    /// Packets read since capture started.
    pub packets: u64,
    /// Bytes sent and received by every program, UDP included (IP headers included).
    pub sent: u64,
    pub received: u64,
    /// Server addresses that got a name from a DNS answer.
    pub names: u32,
    /// Made-up packets (demo mode), not the real network.
    pub recorded: bool,
}

/// One program's summary for one day, saved only with the opt-in (design, section 3). Never
/// an address, port or time of day.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DayProgram {
    pub program: String,
    /// Linux only (bytes per program).
    pub sent: Option<u64>,
    pub received: Option<u64>,
    pub new_connections: u64,
    /// The most servers seen in one watch that day (servers are not saved, so watches cannot
    /// be added up without counting one server twice).
    pub servers: u32,
    /// Countries (code and name from the bundled database), sorted.
    pub countries: Vec<Country>,
}

impl DayProgram {
    /// Adds another watch of the same day.
    #[must_use]
    pub fn merged(mut self, other: &Self) -> Self {
        let add = |a: Option<u64>, b: Option<u64>| match (a, b) {
            (None, None) => None,
            (a, b) => Some(a.unwrap_or(0).saturating_add(b.unwrap_or(0))),
        };
        self.sent = add(self.sent, other.sent);
        self.received = add(self.received, other.received);
        self.new_connections = self.new_connections.saturating_add(other.new_connections);
        self.servers = self.servers.max(other.servers);
        self.countries.extend(other.countries.iter().cloned());
        self.countries.sort();
        self.countries.dedup();
        self
    }
}

/// Saved days, newest first, for the "Past days" list.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct SavedDay {
    /// `YYYY-MM-DD`, UTC like Past checks (no time-zone data is bundled).
    pub day: String,
    pub programs: Vec<DayProgram>,
}

#[derive(Debug, Clone, Copy, Default)]
struct Tick {
    open: u32,
    new: u32,
    bytes: u64,
}

#[derive(Debug, Clone)]
struct ServerState {
    place: Option<Place>,
    first_seen: u64,
    last_seen: u64,
    open_now: bool,
    sent: u64,
    received: u64,
}

#[derive(Debug, Clone)]
struct ProgramState {
    first_seen: u64,
    first_time: bool,
    last_active: u64,
    sent: u64,
    received: u64,
    new_connections: u32,
    open_now: u32,
    recent: VecDeque<Tick>,
    history: VecDeque<Activity>,
    servers: BTreeMap<(IpAddr, u16), ServerState>,
}

type Key = (Option<String>, Option<String>);

/// One watch: everything seen since "Start watching", in memory only.
#[derive(Debug, Clone)]
pub struct Watch {
    os: Os,
    started_at: u64,
    last_at: u64,
    readings: u32,
    /// Time of the first reading: what was already there then is not "new".
    first_at: u64,
    has_bytes: bool,
    programs: BTreeMap<Key, ProgramState>,
    servers: usize,
    /// Last bytes per open connection (the bytes are zero where the system gives none).
    sockets: HashMap<u64, (u64, u64)>,
    adapters: HashMap<String, (u64, u64)>,
    total: Totals,
    timeline: VecDeque<Point>,
    capped: bool,
    /// Program names remembered from earlier watches (opt-in), and whether that memory started
    /// empty (then the first reading only fills it).
    remembered: Option<(BTreeSet<String>, bool)>,
}

/// Activity from the last readings.
fn activity(recent: &VecDeque<Tick>, has_bytes: bool) -> Activity {
    let Some(last) = recent.back() else {
        return Activity::Idle;
    };
    let new: u32 = recent.iter().map(|t| t.new).sum();
    let bytes: u64 = recent.iter().map(|t| t.bytes).sum();
    let secs = (recent.len() as u64 * SAMPLE_SECS).max(1);
    let busy_open = last.open >= BUSY_OPEN;
    let level = if has_bytes {
        let rate = bytes / secs;
        if rate >= BUSY_RATE || busy_open {
            Activity::Busy
        } else if rate >= ACTIVE_RATE || new > 0 {
            Activity::Active
        } else {
            Activity::Quiet
        }
    } else if new >= BUSY_NEW || busy_open {
        Activity::Busy
    } else if new > 0 {
        Activity::Active
    } else {
        Activity::Quiet
    };
    if level == Activity::Quiet && last.open == 0 {
        Activity::Idle
    } else {
        level
    }
}

/// Bytes the busiest adapter moved since the last reading. Taking the busiest one, not the sum,
/// avoids counting a VPN's traffic twice (the tunnel and the real adapter). A counter that went
/// down (adapter restarted) counts as zero.
fn busiest(prev: &HashMap<String, (u64, u64)>, now: &[Adapter]) -> Option<(u64, u64)> {
    now.iter()
        .filter_map(|a| {
            prev.get(&a.name).map(|&(s, r)| {
                let ds = a.sent.saturating_sub(s);
                let dr = a.received.saturating_sub(r);
                (ds, dr)
            })
        })
        .max_by_key(|&(s, r)| s.saturating_add(r))
}

impl Watch {
    #[must_use]
    pub fn new(os: Os, started_at: u64) -> Self {
        Self {
            os,
            started_at,
            last_at: started_at,
            readings: 0,
            first_at: started_at,
            has_bytes: false,
            programs: BTreeMap::new(),
            servers: 0,
            sockets: HashMap::new(),
            adapters: HashMap::new(),
            total: Totals::default(),
            timeline: VecDeque::new(),
            capped: false,
            remembered: None,
        }
    }

    /// Uses the names remembered from earlier watches (opt-in): "first time" then means the
    /// first time Vestige ever sees the program on the internet.
    #[must_use]
    pub fn remembering(mut self, names: BTreeSet<String>) -> Self {
        let empty = names.is_empty();
        self.remembered = Some((names, empty));
        self
    }

    /// Every program name seen while watching (to remember them, opt-in).
    #[must_use]
    pub fn program_names(&self) -> BTreeSet<String> {
        self.programs
            .keys()
            .filter_map(|(n, _)| n.clone())
            .collect()
    }

    /// One summary per named program for today (to save, opt-in). Unnamed programs are left out.
    #[must_use]
    pub fn day_programs(&self) -> Vec<DayProgram> {
        let mut by_name: BTreeMap<String, DayProgram> = BTreeMap::new();
        for ((name, _), p) in &self.programs {
            let Some(name) = name else { continue };
            let mut countries: Vec<Country> = p
                .servers
                .values()
                .filter_map(|s| s.place.as_ref()?.country.clone())
                .collect();
            countries.sort();
            countries.dedup();
            let day = DayProgram {
                program: name.clone(),
                sent: self.has_bytes.then_some(p.sent),
                received: self.has_bytes.then_some(p.received),
                new_connections: u64::from(p.new_connections),
                servers: u32::try_from(p.servers.len()).unwrap_or(u32::MAX),
                countries,
            };
            // The same name in two folders is one line in the saved summary.
            let merged = match by_name.remove(name) {
                Some(before) => {
                    let servers = before.servers.saturating_add(day.servers);
                    DayProgram {
                        servers,
                        ..before.merged(&day)
                    }
                }
                None => day,
            };
            by_name.insert(name.clone(), merged);
        }
        by_name.into_values().collect()
    }

    #[must_use]
    pub fn started_at(&self) -> u64 {
        self.started_at
    }

    #[must_use]
    pub fn readings(&self) -> u32 {
        self.readings
    }

    /// Adds one reading. `locate` places a new internet server (offline database), once.
    pub fn add(&mut self, sample: &Sample, locate: &dyn Fn(IpAddr) -> Option<Place>) {
        let first = self.readings == 0;
        let at = sample.snapshot.taken_at;
        if first {
            self.first_at = at;
        }
        let bytes: Option<HashMap<u64, (u64, u64)>> = sample
            .bytes
            .as_ref()
            .map(|b| b.iter().map(|s| (s.socket, (s.sent, s.received))).collect());
        self.has_bytes |= bytes.is_some();

        let adapter_delta = busiest(&self.adapters, &sample.adapters);
        self.adapters = sample
            .adapters
            .iter()
            .map(|a| (a.name.clone(), (a.sent, a.received)))
            .collect();
        if let Some((s, r)) = adapter_delta.filter(|_| !first) {
            self.total.sent = self.total.sent.saturating_add(s);
            self.total.received = self.total.received.saturating_add(r);
        }

        for p in self.programs.values_mut() {
            p.open_now = 0;
            p.recent.push_back(Tick::default());
            for s in p.servers.values_mut() {
                s.open_now = false;
            }
        }
        let mut sockets = HashMap::new();
        let mut open_total = 0_u32;
        let mut new_total = 0_u32;
        for c in &sample.snapshot.connections {
            if reach(c.remote) != Reach::Internet {
                continue;
            }
            let now_bytes = bytes
                .as_ref()
                .and_then(|b| b.get(&c.socket).copied())
                .unwrap_or((0, 0));
            let before = self.sockets.get(&c.socket).copied();
            let is_new = !first && c.socket != 0 && before.is_none();
            // Bytes since the last reading; a connection opened since then counts from zero,
            // and the first reading only sets the starting point.
            let (ds, dr) = match before {
                _ if first || bytes.is_none() => (0, 0),
                Some((s, r)) => (now_bytes.0.saturating_sub(s), now_bytes.1.saturating_sub(r)),
                None => now_bytes,
            };
            if c.socket != 0 {
                sockets.insert(c.socket, now_bytes);
            }
            let key = (c.process.name.clone(), c.process.path.clone());
            if !self.programs.contains_key(&key) {
                if self.programs.len() >= MAX_PROGRAMS {
                    self.capped = true;
                    continue;
                }
                let mut recent = VecDeque::new();
                recent.push_back(Tick::default());
                self.programs.insert(
                    key.clone(),
                    ProgramState {
                        first_seen: at,
                        first_time: match (&self.remembered, &key.0) {
                            (Some((names, started_empty)), Some(name)) => {
                                !names.contains(name) && !(first && *started_empty)
                            }
                            _ => !first,
                        },
                        last_active: at,
                        sent: 0,
                        received: 0,
                        new_connections: 0,
                        open_now: 0,
                        recent,
                        history: VecDeque::new(),
                        servers: BTreeMap::new(),
                    },
                );
            }
            let Some(p) = self.programs.get_mut(&key) else {
                continue;
            };
            open_total += 1;
            p.open_now += 1;
            p.last_active = at;
            p.sent = p.sent.saturating_add(ds);
            p.received = p.received.saturating_add(dr);
            if let Some(t) = p.recent.back_mut() {
                t.open += 1;
                t.bytes = t.bytes.saturating_add(ds).saturating_add(dr);
                if is_new {
                    t.new += 1;
                }
            }
            if is_new {
                p.new_connections += 1;
                new_total += 1;
            }
            let server_key = (c.remote, c.remote_port);
            let s = match p.servers.entry(server_key) {
                Entry::Occupied(e) => e.into_mut(),
                Entry::Vacant(e) => {
                    if self.servers >= MAX_SERVERS {
                        self.capped = true;
                        continue;
                    }
                    self.servers += 1;
                    e.insert(ServerState {
                        place: locate(c.remote),
                        first_seen: at,
                        last_seen: at,
                        open_now: false,
                        sent: 0,
                        received: 0,
                    })
                }
            };
            s.last_seen = at;
            s.open_now = true;
            s.sent = s.sent.saturating_add(ds);
            s.received = s.received.saturating_add(dr);
        }
        let has_bytes = self.has_bytes;
        for p in self.programs.values_mut() {
            while p.recent.len() > RECENT_TICKS {
                p.recent.pop_front();
            }
            p.history.push_back(activity(&p.recent, has_bytes));
            while p.history.len() > VIEW_BARS {
                p.history.pop_front();
            }
        }
        self.sockets = sockets;
        let (sent, received) = adapter_delta.filter(|_| !first).unwrap_or((0, 0));
        self.timeline.push_back(Point {
            at,
            connections: open_total,
            new_connections: new_total,
            sent,
            received,
        });
        while self.timeline.len() > TIMELINE_POINTS {
            self.timeline.pop_front();
        }
        self.readings += 1;
        self.last_at = at;
    }

    /// The timeline in at most [`VIEW_BARS`] bars of whole readings, oldest first.
    fn bars(&self) -> (Vec<Point>, u64) {
        let per = self.timeline.len().div_ceil(VIEW_BARS).max(1);
        let bars = self
            .timeline
            .iter()
            .collect::<Vec<_>>()
            .chunks(per)
            .map(|chunk| {
                chunk.iter().fold(Point::default(), |acc, p| Point {
                    at: p.at,
                    connections: acc.connections.max(p.connections),
                    new_connections: acc.new_connections + p.new_connections,
                    sent: acc.sent.saturating_add(p.sent),
                    received: acc.received.saturating_add(p.received),
                })
            })
            .collect();
        (bars, per as u64 * SAMPLE_SECS)
    }

    /// What the page shows now. `list` is the reviewed list of known programs.
    #[must_use]
    pub fn view(&self, list: &[KnownProgram], demo: bool) -> TrafficView {
        let mut countries = BTreeSet::new();
        let mut overview = TrafficOverview {
            os: Some(self.os),
            readings: self.readings,
            remembers: self.remembered.is_some(),
            servers: u32::try_from(self.servers).unwrap_or(u32::MAX),
            ..TrafficOverview::default()
        };
        let mut programs: Vec<ProgramTraffic> = self
            .programs
            .iter()
            .map(|((name, path), p)| {
                let (tag, note, entry) = classify(name.as_deref(), path.as_deref(), self.os, list);
                let activity = p.history.back().copied().unwrap_or(Activity::Idle);
                let worth_a_look =
                    tag == Tag::TakeALook || (self.has_bytes && p.sent > LARGE_UPLOAD);
                for s in p.servers.values() {
                    if let Some(c) = s.place.as_ref().and_then(|pl| pl.country.as_ref()) {
                        countries.insert(c.code.clone());
                    }
                }
                let mut servers: Vec<ServerTraffic> = p
                    .servers
                    .iter()
                    .map(|(&(address, port), s)| ServerTraffic {
                        address,
                        port,
                        place: s.place.clone(),
                        first_seen: s.first_seen,
                        last_seen: s.last_seen,
                        open_now: s.open_now,
                        sent: self.has_bytes.then_some(s.sent),
                        received: self.has_bytes.then_some(s.received),
                        name: None,
                    })
                    .collect();
                servers.sort_by(|a, b| {
                    b.open_now
                        .cmp(&a.open_now)
                        .then(b.last_seen.cmp(&a.last_seen))
                        .then(a.address.cmp(&b.address))
                });
                servers.truncate(VIEW_SERVERS);
                ProgramTraffic {
                    name: name.clone(),
                    path: path.clone(),
                    tag,
                    note,
                    known: entry.map(known_summary),
                    activity,
                    open_now: p.open_now,
                    new_connections: p.new_connections,
                    sent: self.has_bytes.then_some(p.sent),
                    received: self.has_bytes.then_some(p.received),
                    first_time: p.first_time,
                    worth_a_look,
                    first_seen: p.first_seen,
                    last_active: p.last_active,
                    recent: p.history.iter().copied().collect(),
                    servers,
                    servers_total: u32::try_from(p.servers.len()).unwrap_or(u32::MAX),
                }
            })
            .collect();
        for p in &programs {
            overview.programs += 1;
            overview.active_now += u32::from(p.open_now > 0);
            overview.worth_a_look += u32::from(p.worth_a_look);
            overview.first_time += u32::from(p.first_time);
            overview.busy += u32::from(p.activity == Activity::Busy);
        }
        overview.countries = u32::try_from(countries.len()).unwrap_or(u32::MAX);
        programs.sort_by(|a, b| {
            b.worth_a_look
                .cmp(&a.worth_a_look)
                .then(b.activity.cmp(&a.activity))
                .then(
                    (b.sent.unwrap_or(0) + b.received.unwrap_or(0))
                        .cmp(&(a.sent.unwrap_or(0) + a.received.unwrap_or(0))),
                )
                .then(b.open_now.cmp(&a.open_now))
                .then(a.name.cmp(&b.name))
        });
        let (timeline, bar_secs) = self.bars();
        let events = self.events(&programs);
        TrafficView {
            os: self.os,
            demo,
            started_at: self.started_at,
            last_at: self.last_at,
            bytes_per_program: self.has_bytes,
            total: (self.readings >= 2).then_some(self.total),
            timeline,
            bar_secs,
            programs,
            overview,
            capped: self.capped,
            capture: None,
            countries: self.countries(),
            services: self.services(),
            events,
        }
    }

    /// Bytes as the view shows them: only when they are known.
    fn known(&self, sent: u64, received: u64) -> (Option<u64>, Option<u64>) {
        (
            self.has_bytes.then_some(sent),
            self.has_bytes.then_some(received),
        )
    }

    /// "Where it goes": every placed server, by country.
    fn countries(&self) -> Vec<CountryTraffic> {
        // code -> (country, servers, programs, sent, received)
        let mut by: BTreeMap<String, (Country, u32, u32, u64, u64)> = BTreeMap::new();
        for p in self.programs.values() {
            let mut counted = BTreeSet::new();
            for s in p.servers.values() {
                let Some(c) = s.place.as_ref().and_then(|pl| pl.country.as_ref()) else {
                    continue;
                };
                let e = by
                    .entry(c.code.clone())
                    .or_insert_with(|| (c.clone(), 0, 0, 0, 0));
                e.1 += 1;
                if counted.insert(c.code.clone()) {
                    e.2 += 1;
                }
                e.3 = e.3.saturating_add(s.sent);
                e.4 = e.4.saturating_add(s.received);
            }
        }
        let mut list: Vec<CountryTraffic> = by
            .into_values()
            .map(|(country, servers, programs, sent, received)| {
                let (sent, received) = self.known(sent, received);
                CountryTraffic {
                    country,
                    servers,
                    programs,
                    sent,
                    received,
                }
            })
            .collect();
        list.sort_by(|a, b| {
            let bytes = |c: &CountryTraffic| c.sent.unwrap_or(0) + c.received.unwrap_or(0);
            b.servers
                .cmp(&a.servers)
                .then(bytes(b).cmp(&bytes(a)))
                .then(a.country.code.cmp(&b.country.code))
        });
        list
    }

    /// Every server by its service (port).
    fn services(&self) -> Vec<ServiceTraffic> {
        // service -> (ports, servers, programs, sent, received)
        let mut by: BTreeMap<Service, (BTreeSet<u16>, u32, u32, u64, u64)> = BTreeMap::new();
        for p in self.programs.values() {
            let mut counted = BTreeSet::new();
            for (&(_, port), s) in &p.servers {
                let service = Service::of(port);
                let e = by.entry(service).or_default();
                e.0.insert(port);
                e.1 += 1;
                if counted.insert(service) {
                    e.2 += 1;
                }
                e.3 = e.3.saturating_add(s.sent);
                e.4 = e.4.saturating_add(s.received);
            }
        }
        let mut list: Vec<ServiceTraffic> = by
            .into_iter()
            .map(|(service, (ports, servers, programs, sent, received))| {
                let (sent, received) = self.known(sent, received);
                ServiceTraffic {
                    service,
                    ports: ports.into_iter().take(VIEW_PORTS).collect(),
                    servers,
                    programs,
                    sent,
                    received,
                }
            })
            .collect();
        // "Other ports" last, the others by servers.
        list.sort_by(|a, b| {
            (a.service == Service::Other)
                .cmp(&(b.service == Service::Other))
                .then(b.servers.cmp(&a.servers))
                .then(a.service.cmp(&b.service))
        });
        list
    }

    /// The events timeline: first time on the internet, new country, worth a look.
    /// What was already there at the first reading is not new.
    fn events(&self, programs: &[ProgramTraffic]) -> Vec<TrafficEvent> {
        let mut events = Vec::new();
        for p in programs {
            if p.first_time {
                events.push(TrafficEvent {
                    at: p.first_seen,
                    kind: EventKind::FirstTime,
                    program: p.name.clone(),
                    country: None,
                });
            }
            if p.worth_a_look {
                // A large upload becomes worth a look later than the program appeared.
                let at = if p.tag == Tag::TakeALook {
                    p.first_seen
                } else {
                    p.last_active
                };
                events.push(TrafficEvent {
                    at,
                    kind: EventKind::WorthALook,
                    program: p.name.clone(),
                    country: None,
                });
            }
        }
        // The first server of each country: when, and which program.
        let mut first: BTreeMap<String, (u64, Option<String>, Country)> = BTreeMap::new();
        for ((name, _), p) in &self.programs {
            for s in p.servers.values() {
                let Some(c) = s.place.as_ref().and_then(|pl| pl.country.as_ref()) else {
                    continue;
                };
                let earlier = first
                    .get(&c.code)
                    .is_none_or(|(at, n, _)| (s.first_seen, name) < (*at, n));
                if earlier {
                    first.insert(c.code.clone(), (s.first_seen, name.clone(), c.clone()));
                }
            }
        }
        for (at, program, country) in first.into_values() {
            if at > self.first_at {
                events.push(TrafficEvent {
                    at,
                    kind: EventKind::NewCountry,
                    program,
                    country: Some(country),
                });
            }
        }
        events.sort_by(|a, b| {
            b.at.cmp(&a.at).then(a.program.cmp(&b.program)).then(
                a.country
                    .as_ref()
                    .map(|c| &c.code)
                    .cmp(&b.country.as_ref().map(|c| &c.code)),
            )
        });
        events.truncate(VIEW_EVENTS);
        events
    }
}

/// A made-up reading for demo mode and screenshots (documentation addresses, fake programs).
/// `tick` counts readings from 0; the picture moves a little with it. Bytes per program only
/// for Linux, like the real thing.
#[must_use]
/// A packet-capture library the user installed themselves (expert mode). Vestige never
/// ships or installs one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CaptureLibrary {
    /// Windows: Npcap (`System32\Npcap\wpcap.dll`).
    Npcap,
    /// Linux: libpcap (`libpcap.so.1` or `libpcap.so.0.8`).
    Libpcap,
}

/// Made-up saved days for demo mode (documentation addresses' made-up places only).
#[must_use]
pub fn demo_days(os: Os) -> Vec<SavedDay> {
    let name = |windows: &str, linux: &str| match os {
        Os::Windows => windows.to_owned(),
        Os::Linux => linux.to_owned(),
    };
    let bytes = |n: u64| (os == Os::Linux).then_some(n);
    let places = |ips: &[[u8; 4]]| -> Vec<Country> {
        ips.iter()
            .filter_map(|ip| crate::connections::demo_place(IpAddr::from(*ip))?.country)
            .collect()
    };
    let (ca, nl, us) = ([198, 51, 100, 1], [203, 0, 113, 42], [203, 0, 113, 1]);
    vec![
        SavedDay {
            day: "2026-12-05".into(),
            programs: vec![
                DayProgram {
                    program: name("browser.exe", "browser"),
                    sent: bytes(4_200_000),
                    received: bytes(61_000_000),
                    new_connections: 38,
                    servers: 12,
                    countries: places(&[ca, us]),
                },
                DayProgram {
                    program: name("chat.exe", "chat"),
                    sent: bytes(900_000),
                    received: bytes(2_400_000),
                    new_connections: 6,
                    servers: 2,
                    countries: places(&[nl]),
                },
            ],
        },
        SavedDay {
            day: "2026-12-04".into(),
            programs: vec![DayProgram {
                program: name("updater.exe", "updater"),
                sent: bytes(120_000),
                received: bytes(88_000_000),
                new_connections: 3,
                servers: 1,
                countries: places(&[us]),
            }],
        },
    ]
}

pub fn demo_sample(os: Os, tick: u64, taken_at: u64) -> Sample {
    let mut snapshot = crate::connections::demo_snapshot(os, taken_at);
    // From the fourth reading on, the made-up updater opens one more connection to a new server.
    if tick >= 3
        && let Some(c) = snapshot
            .connections
            .iter()
            .find(|c| {
                c.process
                    .name
                    .as_deref()
                    .is_some_and(|n| n.starts_with("updater"))
            })
            .cloned()
    {
        snapshot.connections.push(crate::connections::Connection {
            remote: IpAddr::from([203, 0, 113, 99]),
            local_port: u16::try_from(200 + tick).map_or(0, |t| 50_000 + t),
            socket: 200 + tick,
            ..c
        });
    }
    // A made-up program that appears after watching started.
    if tick >= 2 {
        snapshot.connections.push(crate::connections::Connection {
            process: crate::connections::ProcessRef {
                pid: 7300,
                name: Some(match os {
                    Os::Windows => "chat.exe".to_owned(),
                    Os::Linux => "chat".to_owned(),
                }),
                path: None,
            },
            remote: IpAddr::from([198, 51, 100, 140]),
            remote_port: 443,
            local_port: 50_300,
            socket: 300,
        });
    }
    let bytes = (os == Os::Linux).then(|| {
        snapshot
            .connections
            .iter()
            .map(|c| SocketBytes {
                socket: c.socket,
                sent: c.socket * 900 * (tick + 1),
                received: c.socket * 40_000 * (tick + 1),
            })
            .collect()
    });
    Sample {
        snapshot,
        bytes,
        adapters: vec![Adapter {
            name: "demo".to_owned(),
            sent: 5_000_000 + tick * 60_000,
            received: 90_000_000 + tick * 1_400_000,
        }],
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::connections::{Connection, ProcessRef};

    fn conn(name: &str, remote: [u8; 4], socket: u64) -> Connection {
        Connection {
            process: ProcessRef {
                pid: 10,
                name: Some(name.to_owned()),
                path: None,
            },
            remote: IpAddr::from(remote),
            remote_port: 443,
            local_port: 0,
            socket,
        }
    }

    fn sample(at: u64, conns: Vec<Connection>, bytes: Option<Vec<(u64, u64, u64)>>) -> Sample {
        Sample {
            snapshot: Snapshot {
                os: Os::Linux,
                taken_at: at,
                connections: conns,
                listeners: Vec::new(),
                recently_closed: 0,
            },
            bytes: bytes.map(|b| {
                b.into_iter()
                    .map(|(socket, sent, received)| SocketBytes {
                        socket,
                        sent,
                        received,
                    })
                    .collect()
            }),
            adapters: Vec::new(),
        }
    }

    const NOWHERE: &dyn Fn(IpAddr) -> Option<Place> = &|_| None;

    #[test]
    fn bytes_count_only_after_start_and_from_zero_for_new_connections() {
        let mut w = Watch::new(Os::Linux, 100);
        // Before watching, socket 1 already moved 5,000 / 9,000 bytes: never counted.
        w.add(
            &sample(
                100,
                vec![conn("a", [198, 51, 100, 1], 1)],
                Some(vec![(1, 5_000, 9_000)]),
            ),
            NOWHERE,
        );
        w.add(
            &sample(
                102,
                vec![
                    conn("a", [198, 51, 100, 1], 1),
                    conn("a", [198, 51, 100, 2], 2),
                ],
                Some(vec![(1, 6_000, 19_000), (2, 300, 700)]),
            ),
            NOWHERE,
        );
        let v = w.view(&[], false);
        let a = &v.programs[0];
        assert_eq!((a.sent, a.received), (Some(1_300), Some(10_700)));
        assert_eq!(a.new_connections, 1);
        assert_eq!(a.servers_total, 2);
        assert!(!a.first_time);
        assert!(v.bytes_per_program);
    }

    #[test]
    fn a_counter_that_goes_down_counts_as_zero() {
        let mut w = Watch::new(Os::Linux, 0);
        w.add(
            &sample(
                0,
                vec![conn("a", [198, 51, 100, 1], 1)],
                Some(vec![(1, 9, 9)]),
            ),
            NOWHERE,
        );
        w.add(
            &sample(
                2,
                vec![conn("a", [198, 51, 100, 1], 1)],
                Some(vec![(1, 4, 4)]),
            ),
            NOWHERE,
        );
        assert_eq!(w.view(&[], false).programs[0].sent, Some(0));
    }

    #[test]
    fn windows_gives_activity_and_no_bytes() {
        let mut w = Watch::new(Os::Windows, 0);
        w.add(
            &sample(0, vec![conn("a", [198, 51, 100, 1], 1)], None),
            NOWHERE,
        );
        let quiet = w.view(&[], false);
        assert_eq!(quiet.programs[0].activity, Activity::Quiet);
        assert_eq!(quiet.programs[0].sent, None);
        assert!(!quiet.bytes_per_program);
        let many: Vec<_> = (2..14).map(|s| conn("a", [198, 51, 100, 1], s)).collect();
        w.add(&sample(2, many, None), NOWHERE);
        assert_eq!(w.view(&[], false).programs[0].activity, Activity::Busy);
        // Everything closed, the new ones are still in the last 30 seconds.
        w.add(&sample(4, Vec::new(), None), NOWHERE);
        assert_eq!(w.view(&[], false).programs[0].activity, Activity::Busy);
        for t in 3..20 {
            w.add(&sample(t * 2, Vec::new(), None), NOWHERE);
        }
        let idle = w.view(&[], false);
        assert_eq!(idle.programs[0].activity, Activity::Idle);
        assert_eq!(idle.overview.active_now, 0);
    }

    #[test]
    fn first_time_is_only_for_programs_that_appear_after_start() {
        let mut w = Watch::new(Os::Linux, 0);
        w.add(
            &sample(0, vec![conn("old", [198, 51, 100, 1], 1)], None),
            NOWHERE,
        );
        w.add(
            &sample(
                2,
                vec![
                    conn("old", [198, 51, 100, 1], 1),
                    conn("new", [203, 0, 113, 5], 2),
                    // Local addresses are not internet traffic.
                    conn("lan", [192, 168, 1, 2], 3),
                ],
                None,
            ),
            NOWHERE,
        );
        let v = w.view(&[], false);
        assert_eq!(v.overview.programs, 2);
        assert_eq!(v.overview.first_time, 1);
        assert!(
            v.programs
                .iter()
                .any(|p| p.name.as_deref() == Some("new") && p.first_time)
        );
    }

    #[test]
    fn remembered_names_decide_first_time() {
        let two = |w: &mut Watch| {
            w.add(
                &sample(0, vec![conn("old", [198, 51, 100, 1], 1)], None),
                NOWHERE,
            );
            w.add(
                &sample(
                    2,
                    vec![
                        conn("old", [198, 51, 100, 1], 1),
                        conn("new", [203, 0, 113, 5], 2),
                    ],
                    None,
                ),
                NOWHERE,
            );
        };
        // Empty memory (just turned on): the first reading fills it, like a session.
        let mut w = Watch::new(Os::Linux, 0).remembering(BTreeSet::new());
        two(&mut w);
        let v = w.view(&[], false);
        assert!(v.overview.remembers);
        assert_eq!(v.overview.first_time, 1);
        assert_eq!(
            w.program_names(),
            BTreeSet::from(["new".to_owned(), "old".to_owned()])
        );
        // Later: a program never seen before is "first time" even in the first reading, and a
        // remembered one never is.
        let mut w = Watch::new(Os::Linux, 0).remembering(BTreeSet::from(["new".to_owned()]));
        two(&mut w);
        let v = w.view(&[], false);
        let first: Vec<_> = v
            .programs
            .iter()
            .filter(|p| p.first_time)
            .filter_map(|p| p.name.clone())
            .collect();
        assert_eq!(first, vec!["old".to_owned()]);
    }

    #[test]
    fn day_programs_keep_no_address_and_merge_watches() {
        let mut w = Watch::new(Os::Linux, 0);
        let bytes = |n: u64| Some(vec![(1, n, 2 * n)]);
        w.add(
            &sample(0, vec![conn("app", [198, 51, 100, 1], 1)], bytes(10)),
            NOWHERE,
        );
        w.add(
            &sample(2, vec![conn("app", [198, 51, 100, 1], 1)], bytes(110)),
            NOWHERE,
        );
        let days = w.day_programs();
        assert_eq!(days.len(), 1);
        let d = &days[0];
        assert_eq!((d.sent, d.received, d.servers), (Some(100), Some(200), 1));
        let text = serde_json::to_string(&days).unwrap();
        assert!(!text.contains("198.51"), "no address is saved");
        let twice = d.clone().merged(d);
        assert_eq!(
            (twice.sent, twice.new_connections, twice.servers),
            (Some(200), 0, 1)
        );
        // Windows: no bytes, so none are saved.
        let mut w = Watch::new(Os::Windows, 0);
        w.add(
            &sample(0, vec![conn("app", [198, 51, 100, 1], 1)], None),
            NOWHERE,
        );
        assert_eq!(w.day_programs()[0].sent, None);
    }

    #[test]
    fn large_upload_on_linux_is_worth_a_look() {
        let mut w = Watch::new(Os::Linux, 0);
        w.add(
            &sample(
                0,
                vec![conn("b", [198, 51, 100, 1], 1)],
                Some(vec![(1, 0, 0)]),
            ),
            NOWHERE,
        );
        w.add(
            &sample(
                2,
                vec![conn("b", [198, 51, 100, 1], 1)],
                Some(vec![(1, LARGE_UPLOAD + 1, 0)]),
            ),
            NOWHERE,
        );
        let v = w.view(&[], false);
        assert!(v.programs[0].worth_a_look);
        assert_eq!(v.overview.worth_a_look, 1);
        assert_eq!(v.programs[0].activity, Activity::Busy);
    }

    #[test]
    fn limits_keep_memory_bounded() {
        let mut w = Watch::new(Os::Windows, 0);
        let conns: Vec<_> = (0..(MAX_PROGRAMS as u64 + 5))
            .map(|i| conn(&format!("p{i}"), [198, 51, 100, 1], i + 1))
            .collect();
        w.add(&sample(0, conns, None), NOWHERE);
        let v = w.view(&[], false);
        assert_eq!(v.programs.len(), MAX_PROGRAMS);
        assert!(v.capped);
        for t in 0..(TIMELINE_POINTS as u64 + 10) {
            w.add(&sample(t * 2, Vec::new(), None), NOWHERE);
        }
        assert_eq!(w.timeline.len(), TIMELINE_POINTS);
        let v = w.view(&[], false);
        assert!(v.timeline.len() <= VIEW_BARS);
        assert!(v.programs.iter().all(|p| p.recent.len() <= VIEW_BARS));
    }

    #[test]
    fn computer_total_uses_the_busiest_adapter_and_skips_the_first_reading() {
        let ad = |name: &str, sent, received| Adapter {
            name: name.to_owned(),
            sent,
            received,
        };
        let mut w = Watch::new(Os::Windows, 0);
        let mut s = sample(0, Vec::new(), None);
        s.adapters = vec![ad("real", 1_000, 1_000), ad("tunnel", 50, 50)];
        w.add(&s, NOWHERE);
        assert_eq!(w.view(&[], false).total, None);
        s.snapshot.taken_at = 2;
        // The tunnel carries the same traffic as the real adapter: counted once.
        s.adapters = vec![ad("real", 1_600, 3_000), ad("tunnel", 600, 1_950)];
        w.add(&s, NOWHERE);
        assert_eq!(
            w.view(&[], false).total,
            Some(Totals {
                sent: 600,
                received: 2_000
            })
        );
    }

    #[test]
    fn demo_samples_move_and_stay_made_up() {
        for os in [Os::Windows, Os::Linux] {
            let mut w = Watch::new(os, 0);
            for t in 0..5 {
                w.add(&demo_sample(os, t, t * 2), &crate::connections::demo_place);
            }
            let v = w.view(&[], true);
            assert!(v.demo);
            assert_eq!(v.bytes_per_program, os == Os::Linux);
            assert_eq!(v.overview.first_time, 1);
            assert!(v.total.is_some_and(|t| t.received > 0));
            assert!(v.overview.countries > 0);
        }
    }

    #[test]
    fn countries_services_and_events_cover_everything_watched() {
        let place = |code: &str| Place {
            country: Some(Country {
                code: code.to_owned(),
                name: crate::connections::Localized {
                    en: code.to_owned(),
                    fr: code.to_owned(),
                },
            }),
            network: None,
        };
        let locate = |ip: IpAddr| match ip {
            IpAddr::V4(v4) if v4.octets()[0] == 198 => Some(place("CA")),
            IpAddr::V4(v4) if v4.octets()[0] == 203 => Some(place("FR")),
            _ => None,
        };
        let mut dns = conn("b", [203, 0, 113, 9], 3);
        dns.remote_port = 853;
        let mut w = Watch::new(Os::Linux, 100);
        // First reading: "a" and Canada were already there, so they are not events.
        w.add(
            &sample(
                100,
                vec![conn("a", [198, 51, 100, 1], 1)],
                Some(vec![(1, 0, 0)]),
            ),
            &locate,
        );
        w.add(
            &sample(
                102,
                vec![
                    conn("a", [198, 51, 100, 1], 1),
                    conn("a", [198, 51, 100, 2], 2),
                    dns,
                ],
                Some(vec![(1, 10, 20), (2, 30, 40), (3, 5, 6)]),
            ),
            &locate,
        );
        let v = w.view(&[], false);

        let codes: Vec<(&str, u32, u32)> = v
            .countries
            .iter()
            .map(|c| (c.country.code.as_str(), c.servers, c.programs))
            .collect();
        assert_eq!(codes, [("CA", 2, 1), ("FR", 1, 1)]);
        assert_eq!(v.countries[0].received, Some(60));

        let services: Vec<(Service, Vec<u16>, u32)> = v
            .services
            .iter()
            .map(|s| (s.service, s.ports.clone(), s.servers))
            .collect();
        assert_eq!(
            services,
            [
                (Service::SecureWeb, vec![443], 2),
                (Service::SecureDns, vec![853], 1)
            ]
        );

        // Newest first: "b" and France are new; "a" and Canada were there from the start.
        let kinds: Vec<(EventKind, Option<&str>, Option<&str>)> = v
            .events
            .iter()
            .map(|e| {
                (
                    e.kind,
                    e.program.as_deref(),
                    e.country.as_ref().map(|c| c.code.as_str()),
                )
            })
            .collect();
        assert_eq!(
            kinds,
            [
                (EventKind::FirstTime, Some("b"), None),
                (EventKind::NewCountry, Some("b"), Some("FR")),
            ]
        );
        assert!(v.events.iter().all(|e| e.at == 102));
    }

    #[test]
    fn a_port_names_a_service_and_unknown_ports_are_other() {
        assert_eq!(Service::of(443), Service::SecureWeb);
        assert_eq!(Service::of(53), Service::Dns);
        assert_eq!(Service::of(51820), Service::Vpn);
        assert_eq!(Service::of(9999), Service::Other);
        assert_eq!(Service::Other.message_id(), "service-other");
    }
}
