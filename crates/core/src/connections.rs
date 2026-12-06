//! My connections: the rules only. Which program on this computer talks to which server, and
//! whether that looks expected, from a snapshot the platform code takes.
//!
//! Pure and deterministic: no I/O, no clock. The snapshot is taken by `vestige-connections`
//! (Windows: the IP Helper tables; Linux: `/proc/net`), the reviewed list of known programs is
//! passed in, and [`analyze`] returns what the page shows. A snapshot is live data: it is never
//! saved, logged or exported by Vestige.
//!
//! Honesty rules built in here:
//! - A program is "known" only by its process name, and only when it is on the reviewed list.
//!   When the list gives the folder the program normally runs from and the actual folder is
//!   readable and different, it is **not** treated as known (a name is easy to copy).
//! - Not being on the list never means "harmful": the tag is "take a look", never "dangerous".
//! - What the operating system would not tell (owner of a connection without administrator or
//!   root rights) is counted and said, never guessed.

use std::collections::BTreeMap;
use std::net::IpAddr;

use serde::{Deserialize, Serialize};

/// The operating system the snapshot comes from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Os {
    Windows,
    Linux,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Protocol {
    Tcp,
    Udp,
}

/// The program behind a socket, as far as the operating system tells.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct ProcessRef {
    /// 0 when the operating system gives no owner.
    pub pid: u32,
    /// Process name (`firefox.exe`, `firefox`). `None` when it could not be read.
    pub name: Option<String>,
    /// Folder and file the program runs from, with the user's home folder replaced by
    /// `%USERPROFILE%` or `~`. `None` when it could not be read (other users' and system
    /// programs without administrator or root rights).
    pub path: Option<String>,
}

/// One open TCP connection to another computer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Connection {
    pub process: ProcessRef,
    pub remote: IpAddr,
    pub remote_port: u16,
    /// This computer's end of the connection (port), to match packet capture to it (expert
    /// mode). Memory only; 0 when unknown.
    #[serde(default)]
    pub local_port: u16,
    /// Identifies this connection between two readings of the table (the socket's inode on
    /// Linux, a hash of both ends on Windows). Kept in memory only; 0 when unknown.
    #[serde(default)]
    pub socket: u64,
}

/// A program waiting for incoming connections (TCP) or datagrams (UDP).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Listener {
    pub process: ProcessRef,
    pub protocol: Protocol,
    pub port: u16,
    /// Reachable from other devices (bound to all addresses or to a network address), not only
    /// from this computer.
    pub open_to_network: bool,
}

/// What the platform code saw at one moment.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Snapshot {
    pub os: Os,
    /// Unix seconds.
    pub taken_at: u64,
    /// Connections to other computers (connections inside this computer are left out).
    pub connections: Vec<Connection>,
    pub listeners: Vec<Listener>,
    /// Connections just closed and waiting to be cleaned up (no program owns them any more).
    pub recently_closed: u32,
}

/// Where a remote address is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Reach {
    Internet,
    /// Private, link-local or unique-local addresses: a device on the same network (or a VPN).
    LocalNetwork,
    /// Loopback: a connection inside this computer.
    ThisComputer,
}

/// Classifies a remote address. Unspecified and multicast count as this computer (they are not
/// a server).
#[must_use]
pub fn reach(ip: IpAddr) -> Reach {
    match ip {
        IpAddr::V4(v4) => {
            if v4.is_loopback() || v4.is_unspecified() || v4.is_multicast() || v4.is_broadcast() {
                Reach::ThisComputer
            } else if v4.is_private() || v4.is_link_local() {
                Reach::LocalNetwork
            } else {
                Reach::Internet
            }
        }
        IpAddr::V6(v6) => {
            if let Some(v4) = v6.to_ipv4_mapped() {
                return reach(IpAddr::V4(v4));
            }
            let first = v6.segments()[0];
            if v6.is_loopback() || v6.is_unspecified() || v6.is_multicast() {
                Reach::ThisComputer
            } else if first & 0xfe00 == 0xfc00 || first & 0xffc0 == 0xfe80 {
                Reach::LocalNetwork
            } else {
                Reach::Internet
            }
        }
    }
}

/// Text in both languages.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Default, Serialize, Deserialize)]
pub struct Localized {
    pub en: String,
    pub fr: String,
}

/// Part of the operating system, or an application.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum KnownKind {
    System,
    App,
}

/// Serde default: entries written before `name_documented` existed cite a page that names
/// the process.
fn documented_by_default() -> bool {
    true
}

/// Group of a known program, for the list's own order and the editing guide.
#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize,
)]
#[serde(rename_all = "kebab-case")]
pub enum KnownCategory {
    /// Part of the operating system.
    System,
    Browser,
    Vpn,
    /// Messaging and video calls.
    Messaging,
    PasswordManager,
    CloudSync,
    GameLauncher,
    DeveloperTool,
    /// Updaters of other programs.
    Updater,
    /// Drivers and hardware tools.
    Hardware,
    /// Security software.
    Security,
    /// Office, music, AI assistants and other applications.
    #[default]
    Other,
}

impl KnownCategory {
    pub const ALL: [Self; 12] = [
        Self::System,
        Self::Browser,
        Self::Vpn,
        Self::Messaging,
        Self::PasswordManager,
        Self::CloudSync,
        Self::GameLauncher,
        Self::DeveloperTool,
        Self::Updater,
        Self::Hardware,
        Self::Security,
        Self::Other,
    ];
}

/// One entry of the reviewed list (`crates/connections/known-programs.yaml`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct KnownProgram {
    pub id: String,
    pub os: Os,
    #[serde(default)]
    pub category: KnownCategory,
    /// Process names, lower case (`firefox.exe`).
    pub names: Vec<String>,
    pub kind: KnownKind,
    pub publisher: String,
    pub description: Localized,
    /// Folders the program normally runs from, lower case, with `%systemroot%`,
    /// `%programfiles%` or `/usr/` style prefixes (empty: no folder check).
    #[serde(default)]
    pub folders: Vec<String>,
    /// Official page of the program (the publisher's product page, documentation or the
    /// project's own repository).
    pub source: String,
    /// The publisher documents the process name (on `source` or another official page).
    /// `false`: the name comes from the project's own public source code
    /// (see `name_source`), and the page says "process name not documented by the publisher".
    #[serde(default = "documented_by_default")]
    pub name_documented: bool,
    /// Where the process name comes from when the publisher does not document it: a link to
    /// the project's own public source code (an https link).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name_source: Option<String>,
    /// `YYYY-MM-DD`.
    pub last_verified: String,
}

/// How a program is shown.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Tag {
    /// A real anomaly: a known name running from an unusual folder, a name that imitates a
    /// system program, or a program running from a temporary or Downloads folder. Sorted first.
    TakeALook,
    /// Not on Vestige's reviewed list yet. Neutral: most programs are normal; the list is short.
    NotOnList,
    /// The operating system did not say which program this is.
    Unidentified,
    /// Part of the operating system (on the list).
    System,
    /// A known application (on the list).
    Known,
}

/// Why a tag was given, when that needs saying.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TagNote {
    /// Not on Vestige's list.
    NotOnList,
    /// The name is on the list but the program runs from another folder than usual.
    UnusualFolder,
    /// On the list by name; its folder could not be read, so only the name was checked.
    NameOnly,
    /// On the list by name; the list documents no folder for it, so no folder is checked.
    NameMatchOnly,
    /// Not on the list, and its name is one letter away from (or looks like) a system
    /// program's name.
    ImitatesSystem,
    /// Runs from a temporary or Downloads folder, where programs are not normally installed.
    TemporaryFolder,
    /// Windows' own "System" process (process 4). Microsoft does not document it on a page
    /// Vestige can cite, so it stays "not on the list"; the page explains it calmly.
    WindowsSystem,
}

/// A country, from an offline database. Approximate: where the address is located or
/// registered, never who owns or controls the server.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct Country {
    /// ISO 3166-1 alpha-2 code (`CA`).
    pub code: String,
    /// Name in both languages, from the database.
    pub name: Localized,
}

/// The network an address belongs to (autonomous system), from an offline database.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct Network {
    pub asn: u32,
    /// The organisation the database names for that network.
    pub owner: String,
}

/// What the offline database says about an internet address.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Default, Serialize, Deserialize)]
pub struct Place {
    pub country: Option<Country>,
    pub network: Option<Network>,
}

/// One remote address a program talks to.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct Endpoint {
    pub reach: Reach,
    pub address: IpAddr,
    pub port: u16,
    /// Open connections to this address and port.
    pub count: u32,
    /// Country and network owner, internet addresses only. `None`: not in the database (or no
    /// database).
    #[serde(default)]
    pub place: Option<Place>,
}

/// A port a program listens on.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct ListenPort {
    pub protocol: Protocol,
    pub port: u16,
    pub open_to_network: bool,
}

/// One program, all its connections together.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProgramRow {
    /// Process name, or `None` when unidentified.
    pub name: Option<String>,
    pub tag: Tag,
    pub note: Option<TagNote>,
    /// From the list, when known.
    pub known: Option<KnownSummary>,
    /// Open connections to the internet and to the local network.
    pub internet: u32,
    pub local_network: u32,
    pub endpoints: Vec<Endpoint>,
    pub listening: Vec<ListenPort>,
    pub pids: Vec<u32>,
    pub path: Option<String>,
}

/// What the page shows about a known program.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct KnownSummary {
    pub id: String,
    pub publisher: String,
    pub description: Localized,
    pub source: String,
    /// The process name is not documented by the publisher (it comes from the program's own
    /// public source code).
    #[serde(default)]
    pub name_undocumented: bool,
}

/// The "Is this normal?" numbers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Overview {
    pub os: Option<Os>,
    /// Programs with at least one connection to the internet.
    pub programs_online: u32,
    /// Distinct internet addresses connected to.
    pub servers: u32,
    /// Programs connected anywhere (internet or local network) tagged "take a look".
    pub to_check: u32,
    /// Programs connected anywhere that are on the list ("Known" or part of the system).
    #[serde(default)]
    pub known: u32,
    /// Programs connected anywhere that are not on the list yet (neutral).
    #[serde(default)]
    pub not_on_list: u32,
    /// Programs listening for connections from other devices.
    pub open_to_network: u32,
    /// Connections whose program the operating system did not name.
    pub unidentified: u32,
    pub recently_closed: u32,
}

/// What the page shows.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ConnectionsReport {
    pub os: Os,
    pub taken_at: u64,
    pub overview: Overview,
    /// "Where does it go?": internet connections by country and by network operator.
    #[serde(default)]
    pub destinations: Destinations,
    /// "Take a look" first, then by internet connections.
    pub rows: Vec<ProgramRow>,
    /// Made-up example data (demo mode), never the user's.
    pub demo: bool,
}

fn folder_matches(path: &str, folders: &[String]) -> bool {
    let path = path.to_lowercase().replace('\\', "/");
    folders
        .iter()
        .any(|f| path.starts_with(&f.to_lowercase().replace('\\', "/")))
}

/// Folders where programs are not normally installed: temporary folders and Downloads. A
/// program that runs from one of them is worth a look (installers and some malware do this).
/// Paths are compared in lower case with `/` separators; `%USERPROFILE%` masking keeps the
/// folder names.
fn temporary_or_downloads(path: &str) -> bool {
    let p = path.to_lowercase().replace('\\', "/");
    const MARKERS: [&str; 7] = [
        "/appdata/local/temp/",
        "/windows/temp/",
        "/downloads/",
        "/tmp/",
        "/var/tmp/",
        "/dev/shm/",
        "/temp/",
    ];
    MARKERS.iter().any(|m| p.contains(m)) || p.starts_with("tmp/")
}

/// Edit distance where a swap of two neighbouring letters also counts as one edit (optimal
/// string alignment), small strings only (process names).
fn edit_distance(a: &str, b: &str) -> usize {
    let a: Vec<char> = a.chars().collect();
    let b: Vec<char> = b.chars().collect();
    let mut d = vec![vec![0_usize; b.len() + 1]; a.len() + 1];
    for (i, row) in d.iter_mut().enumerate() {
        row[0] = i;
    }
    for (j, cell) in d[0].iter_mut().enumerate() {
        *cell = j;
    }
    for i in 1..=a.len() {
        for j in 1..=b.len() {
            let cost = usize::from(a[i - 1] != b[j - 1]);
            let mut best = (d[i - 1][j] + 1)
                .min(d[i][j - 1] + 1)
                .min(d[i - 1][j - 1] + cost);
            if i > 1 && j > 1 && a[i - 1] == b[j - 2] && a[i - 2] == b[j - 1] {
                best = best.min(d[i - 2][j - 2] + 1);
            }
            d[i][j] = best;
        }
    }
    d[a.len()][b.len()]
}

/// Letters that look alike once lower-cased (`svch0st`, `1sass`, `rn` for `m`).
fn look_alike_form(name: &str) -> String {
    name.replace("rn", "m")
        .chars()
        .map(|c| match c {
            '0' => 'o',
            '1' | 'i' | '|' => 'l',
            '5' => 's',
            '3' => 'e',
            other => other,
        })
        .collect()
}

/// The name is not a system program's, but imitates one: one letter away from it, or the same
/// once look-alike characters are folded (`svch0st.exe`, `scvhost.exe`, `lsas.exe`). Only
/// names of six characters or more, so short names do not collide by chance.
fn imitates_system(lower: &str, os: Os, list: &[KnownProgram]) -> bool {
    list.iter()
        .filter(|k| k.os == os && k.kind == KnownKind::System)
        .flat_map(|k| k.names.iter())
        .any(|system| {
            system.len() >= 6
                && lower != system
                && (edit_distance(lower, system) == 1
                    || look_alike_form(lower) == look_alike_form(system))
        })
}

/// Tag for a program name and path.
///
/// - On the list: "Known" (or "Part of Windows / Linux"), unless it runs from another folder
///   than the documented one, or from a temporary or Downloads folder ("Take a look"). When the
///   list documents no folder, only the name is matched ("name match only"), never a folder.
/// - Not on the list: "Not on Vestige's list yet" (neutral: most programs are normal), unless
///   its name imitates a system program or it runs from a temporary or Downloads folder.
pub(crate) fn classify<'a>(
    name: Option<&str>,
    path: Option<&str>,
    os: Os,
    list: &'a [KnownProgram],
) -> (Tag, Option<TagNote>, Option<&'a KnownProgram>) {
    let Some(name) = name else {
        return (Tag::Unidentified, None, None);
    };
    let lower = name.to_lowercase();
    let odd_folder = path.is_some_and(temporary_or_downloads);
    let Some(entry) = list.iter().find(|k| k.os == os && k.names.contains(&lower)) else {
        if imitates_system(&lower, os, list) {
            return (Tag::TakeALook, Some(TagNote::ImitatesSystem), None);
        }
        if odd_folder {
            return (Tag::TakeALook, Some(TagNote::TemporaryFolder), None);
        }
        return (Tag::NotOnList, Some(TagNote::NotOnList), None);
    };
    let tag = match entry.kind {
        KnownKind::System => Tag::System,
        KnownKind::App => Tag::Known,
    };
    if odd_folder {
        return (Tag::TakeALook, Some(TagNote::TemporaryFolder), Some(entry));
    }
    if entry.folders.is_empty() {
        return (tag, Some(TagNote::NameMatchOnly), Some(entry));
    }
    match path {
        Some(p) if folder_matches(p, &entry.folders) => (tag, None, Some(entry)),
        Some(_) => (Tag::TakeALook, Some(TagNote::UnusualFolder), Some(entry)),
        None => (tag, Some(TagNote::NameOnly), Some(entry)),
    }
}

pub(crate) fn known_summary(k: &KnownProgram) -> KnownSummary {
    KnownSummary {
        id: k.id.clone(),
        publisher: k.publisher.clone(),
        description: k.description.clone(),
        source: k.source.clone(),
        name_undocumented: !k.name_documented,
    }
}

/// Groups a snapshot by program, tags each one and counts the overview.
#[must_use]
pub fn analyze(snapshot: &Snapshot, list: &[KnownProgram], demo: bool) -> ConnectionsReport {
    analyze_with(snapshot, list, demo, &|_| None)
}

/// [`analyze`], placing every internet address with `locate` (an offline database lookup).
/// Private, local and loopback addresses are never looked up.
#[must_use]
pub fn analyze_with(
    snapshot: &Snapshot,
    list: &[KnownProgram],
    demo: bool,
    locate: &dyn Fn(IpAddr) -> Option<Place>,
) -> ConnectionsReport {
    // Group by (name, path); unidentified sockets form one row.
    type Key = (Option<String>, Option<String>);
    let mut groups: BTreeMap<Key, ProgramRow> = BTreeMap::new();
    let mut row_for = |process: &ProcessRef| -> Key {
        let key = (process.name.clone(), process.path.clone());
        groups.entry(key.clone()).or_insert_with(|| ProgramRow {
            name: process.name.clone(),
            tag: Tag::Unidentified,
            note: None,
            known: None,
            internet: 0,
            local_network: 0,
            endpoints: Vec::new(),
            listening: Vec::new(),
            pids: Vec::new(),
            path: process.path.clone(),
        });
        key
    };
    let mut unidentified = 0_u32;
    let mut servers = std::collections::BTreeSet::new();
    let mut keys = Vec::new();
    for c in &snapshot.connections {
        let where_ = reach(c.remote);
        if where_ == Reach::ThisComputer {
            continue;
        }
        if c.process.name.is_none() {
            unidentified += 1;
        }
        if where_ == Reach::Internet {
            servers.insert(c.remote);
        }
        keys.push((row_for(&c.process), c));
    }
    let mut listen_keys = Vec::new();
    for l in &snapshot.listeners {
        listen_keys.push((row_for(&l.process), l));
    }
    for (key, c) in keys {
        let Some(row) = groups.get_mut(&key) else {
            continue;
        };
        match reach(c.remote) {
            Reach::Internet => row.internet += 1,
            _ => row.local_network += 1,
        }
        if c.process.pid != 0 && !row.pids.contains(&c.process.pid) {
            row.pids.push(c.process.pid);
        }
        if let Some(e) = row
            .endpoints
            .iter_mut()
            .find(|e| e.address == c.remote && e.port == c.remote_port)
        {
            e.count += 1;
        } else {
            let where_ = reach(c.remote);
            row.endpoints.push(Endpoint {
                reach: where_,
                address: c.remote,
                port: c.remote_port,
                count: 1,
                place: (where_ == Reach::Internet)
                    .then(|| locate(c.remote))
                    .flatten(),
            });
        }
    }
    for (key, l) in listen_keys {
        let Some(row) = groups.get_mut(&key) else {
            continue;
        };
        let port = ListenPort {
            protocol: l.protocol,
            port: l.port,
            open_to_network: l.open_to_network,
        };
        if !row.listening.contains(&port) {
            row.listening.push(port);
        }
        if l.process.pid != 0 && !row.pids.contains(&l.process.pid) {
            row.pids.push(l.process.pid);
        }
    }

    let mut overview = Overview {
        os: Some(snapshot.os),
        servers: u32::try_from(servers.len()).unwrap_or(u32::MAX),
        unidentified,
        recently_closed: snapshot.recently_closed,
        ..Overview::default()
    };
    let mut rows: Vec<ProgramRow> = groups
        .into_values()
        .map(|mut row| {
            let (tag, note, entry) =
                classify(row.name.as_deref(), row.path.as_deref(), snapshot.os, list);
            row.tag = tag;
            row.note = note;
            if snapshot.os == Os::Windows
                && tag == Tag::NotOnList
                && row.name.as_deref() == Some("System")
                && row.pids.contains(&4)
            {
                row.note = Some(TagNote::WindowsSystem);
            }
            row.known = entry.map(known_summary);
            row.endpoints.sort();
            row.listening.sort();
            row.pids.sort_unstable();
            row
        })
        .collect();
    for row in &rows {
        if row.internet > 0 {
            overview.programs_online += 1;
        }
        if row.internet + row.local_network > 0 {
            match row.tag {
                Tag::TakeALook => overview.to_check += 1,
                Tag::NotOnList => overview.not_on_list += 1,
                Tag::Known | Tag::System => overview.known += 1,
                Tag::Unidentified => {}
            }
        }
        if row.listening.iter().any(|l| l.open_to_network) {
            overview.open_to_network += 1;
        }
    }
    rows.sort_by(|a, b| {
        a.tag
            .cmp(&b.tag)
            .then(b.internet.cmp(&a.internet))
            .then(a.name.cmp(&b.name))
    });
    let destinations = destinations(&rows);
    ConnectionsReport {
        os: snapshot.os,
        taken_at: snapshot.taken_at,
        overview,
        destinations,
        rows,
        demo,
    }
}

/// Internet connections and addresses grouped under one country or one network operator.
/// `None` is "not in the database": it is shown as unknown and never counted as any country.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Bucket<T> {
    pub key: Option<T>,
    pub connections: u32,
    pub addresses: u32,
}

/// "Where does it go?" Neutral counts, no verdict. Also the input of the later sovereignty
/// indicator (connections layer), so it keeps the coverage numbers.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Destinations {
    /// Most connections first; unknown last.
    pub by_country: Vec<Bucket<Country>>,
    pub by_network: Vec<Bucket<Network>>,
    /// Distinct internet addresses, and how many the database placed in a country.
    pub addresses: u32,
    pub placed: u32,
}

fn bucket<T: Clone + Ord>(items: &[(IpAddr, u32, Option<T>)]) -> Vec<Bucket<T>> {
    let mut map: BTreeMap<Option<T>, (u32, std::collections::BTreeSet<IpAddr>)> = BTreeMap::new();
    for (addr, count, key) in items {
        let e = map.entry(key.clone()).or_default();
        e.0 += count;
        e.1.insert(*addr);
    }
    let mut out: Vec<Bucket<T>> = map
        .into_iter()
        .map(|(key, (connections, addrs))| Bucket {
            key,
            connections,
            addresses: u32::try_from(addrs.len()).unwrap_or(u32::MAX),
        })
        .collect();
    out.sort_by(|a, b| {
        a.key
            .is_none()
            .cmp(&b.key.is_none())
            .then(b.connections.cmp(&a.connections))
            .then(a.key.cmp(&b.key))
    });
    out
}

fn destinations(rows: &[ProgramRow]) -> Destinations {
    let mut countries = Vec::new();
    let mut networks = Vec::new();
    let mut addresses = std::collections::BTreeSet::new();
    let mut placed = std::collections::BTreeSet::new();
    for e in rows.iter().flat_map(|r| &r.endpoints) {
        if e.reach != Reach::Internet {
            continue;
        }
        let place = e.place.clone().unwrap_or_default();
        addresses.insert(e.address);
        if place.country.is_some() {
            placed.insert(e.address);
        }
        countries.push((e.address, e.count, place.country));
        networks.push((e.address, e.count, place.network));
    }
    Destinations {
        by_country: bucket(&countries),
        by_network: bucket(&networks),
        addresses: u32::try_from(addresses.len()).unwrap_or(u32::MAX),
        placed: u32::try_from(placed.len()).unwrap_or(u32::MAX),
    }
}

/// Made-up places for the demo snapshot's documentation addresses (demo mode, tests,
/// screenshots). Network numbers are from the documentation range 64496-64511.
#[must_use]
pub fn demo_place(ip: IpAddr) -> Option<Place> {
    let country = |code: &str, en: &str, fr: &str| Country {
        code: code.to_owned(),
        name: Localized {
            en: en.to_owned(),
            fr: fr.to_owned(),
        },
    };
    let network = |asn: u32, owner: &str| Network {
        asn,
        owner: owner.to_owned(),
    };
    let text = ip.to_string();
    let (c, n) = if text.starts_with("198.51.100.") {
        (
            country("CA", "Canada", "Canada"),
            network(64_500, "Example Cloud Inc."),
        )
    } else if text == "203.0.113.42" {
        (
            country("NL", "Netherlands", "Pays-Bas"),
            network(64_501, "Example Hosting B.V."),
        )
    } else if text.starts_with("203.0.113.") || text.starts_with("2001:db8:") {
        (
            country("US", "United States", "États-Unis"),
            network(64_502, "Example Content Network"),
        )
    } else {
        return None;
    };
    Some(Place {
        country: Some(c),
        network: Some(n),
    })
}

/// How a Wi-Fi network is protected, as the operating system reports it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Protection {
    /// No password.
    Open,
    /// Open network with Opportunistic Wireless Encryption ("Enhanced Open").
    EnhancedOpen,
    Wep,
    WpaPersonal,
    WpaEnterprise,
    Wpa2Personal,
    Wpa2Enterprise,
    Wpa3Personal,
    Wpa3Enterprise,
    /// Reported, but not one of the above.
    Other,
}

/// The encryption the connection uses.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Encryption {
    None,
    Wep,
    Tkip,
    /// CCMP (AES).
    Ccmp,
    /// GCMP (AES), used by WPA3.
    Gcmp,
    Other,
}

/// The minimal Wi-Fi card. Never carries the network's name, its hardware address, its
/// channel or a location: the platform code never reads them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum WifiStatus {
    /// The internet connection does not go through Wi-Fi (or there is none).
    NotWifi,
    Connected {
        /// `None`: the operating system does not say (Linux without extra access).
        protection: Option<Protection>,
        encryption: Option<Encryption>,
        /// Signal from 0 to 5 bars.
        bars: Option<u8>,
        /// The Wi-Fi is connected, but the system reports another connection (a VPN or a
        /// cable, for example) as the one that carries internet traffic.
        #[serde(default)]
        internet_elsewhere: bool,
    },
    /// The system would not tell.
    Unavailable,
}

/// Made-up connections for demo mode, tests and screenshots: documentation addresses
/// (`192.0.2.0/24`, `198.51.100.0/24`, `203.0.113.0/24`, `2001:db8::/32`) and invented programs.
#[must_use]
pub fn demo_snapshot(os: Os, taken_at: u64) -> Snapshot {
    let process = |pid: u32, name: &str, path: Option<&str>| ProcessRef {
        pid,
        name: Some(name.to_owned()),
        path: path.map(str::to_owned),
    };
    let ip = |s: &str| s.parse::<IpAddr>().unwrap_or(IpAddr::from([192, 0, 2, 1]));
    let (browser, browser_path, updater, updater_path, system, system_path) = match os {
        Os::Windows => (
            "firefox.exe",
            r"C:\Program Files\Mozilla Firefox\firefox.exe",
            "updater.exe",
            r"%USERPROFILE%\AppData\Local\Example\updater.exe",
            "svchost.exe",
            None,
        ),
        Os::Linux => (
            "firefox",
            "/usr/lib/firefox/firefox",
            "updater",
            "~/.local/share/example/updater",
            "systemd-resolved",
            None,
        ),
    };
    let socket = std::cell::Cell::new(0_u64);
    let tcp = |p: &ProcessRef, remote: &str, port: u16| {
        socket.set(socket.get() + 1);
        Connection {
            process: p.clone(),
            remote: ip(remote),
            remote_port: port,
            local_port: u16::try_from(socket.get()).map_or(0, |s| 50_000 + s),
            socket: socket.get(),
        }
    };
    let firefox = process(4120, browser, Some(browser_path));
    let unknown = process(6604, updater, Some(updater_path));
    let svc = process(1180, system, system_path);
    let hidden = ProcessRef::default();
    Snapshot {
        os,
        taken_at,
        connections: vec![
            tcp(&firefox, "198.51.100.20", 443),
            tcp(&firefox, "198.51.100.20", 443),
            tcp(&firefox, "203.0.113.7", 443),
            tcp(&firefox, "2001:db8::10", 443),
            tcp(&unknown, "203.0.113.42", 443),
            tcp(&svc, "198.51.100.80", 443),
            tcp(&hidden, "192.0.2.55", 443),
            // A made-up device on the local network (private range, written as bytes).
            Connection {
                process: firefox.clone(),
                remote: IpAddr::from([192, 168, 1, 20]),
                remote_port: 8009,
                local_port: 50_100,
                socket: 100,
            },
        ],
        listeners: vec![
            Listener {
                process: svc,
                protocol: Protocol::Udp,
                port: 5353,
                open_to_network: true,
            },
            Listener {
                process: firefox,
                protocol: Protocol::Tcp,
                port: 52_100,
                open_to_network: false,
            },
        ],
        recently_closed: 3,
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    fn list() -> Vec<KnownProgram> {
        vec![
            KnownProgram {
                id: "firefox".into(),
                os: Os::Windows,
                category: KnownCategory::default(),
                names: vec!["firefox.exe".into()],
                kind: KnownKind::App,
                publisher: "Mozilla".into(),
                description: Localized {
                    en: "Firefox web browser".into(),
                    fr: "Navigateur Web Firefox".into(),
                },
                folders: vec![r"c:\program files\mozilla firefox\".into()],
                source: "https://example.com/firefox".into(),
                name_documented: true,
                name_source: None,
                last_verified: "2026-11-17".into(),
            },
            KnownProgram {
                id: "svchost".into(),
                os: Os::Windows,
                category: KnownCategory::default(),
                names: vec!["svchost.exe".into()],
                kind: KnownKind::System,
                publisher: "Microsoft".into(),
                description: Localized::default(),
                folders: vec![r"c:\windows\system32\".into()],
                source: "https://example.com/svchost".into(),
                name_documented: true,
                name_source: None,
                last_verified: "2026-11-17".into(),
            },
        ]
    }

    #[test]
    fn reach_of_addresses() {
        let r = |s: &str| reach(s.parse().unwrap());
        assert_eq!(r("127.0.0.1"), Reach::ThisComputer);
        assert_eq!(r("::1"), Reach::ThisComputer);
        assert_eq!(r("0.0.0.0"), Reach::ThisComputer);
        // Made-up private addresses, written as bytes.
        let v4 = |b: [u8; 4]| reach(IpAddr::from(b));
        assert_eq!(v4([192, 168, 1, 4]), Reach::LocalNetwork);
        assert_eq!(v4([10, 1, 2, 3]), Reach::LocalNetwork);
        assert_eq!(v4([169, 254, 0, 9]), Reach::LocalNetwork);
        assert_eq!(r("fe80::1"), Reach::LocalNetwork);
        assert_eq!(r("fd00::1"), Reach::LocalNetwork);
        let mapped = std::net::Ipv4Addr::from([192, 168, 0, 2]).to_ipv6_mapped();
        assert_eq!(reach(IpAddr::V6(mapped)), Reach::LocalNetwork);
        assert_eq!(r("203.0.113.42"), Reach::Internet);
        assert_eq!(r("2001:db8::10"), Reach::Internet);
    }

    #[test]
    fn demo_report_tags_and_counts() {
        let report = analyze(&demo_snapshot(Os::Windows, 0), &list(), true);
        let o = report.overview;
        // firefox, updater, svchost, unidentified reach the internet.
        assert_eq!(o.programs_online, 4);
        assert_eq!(o.servers, 6);
        // Three states: firefox and svchost on the list, updater not on it yet, nothing odd.
        assert_eq!((o.known, o.not_on_list, o.to_check), (2, 1, 0));
        assert_eq!(o.open_to_network, 1);
        assert_eq!(o.unidentified, 1);
        assert_eq!(o.recently_closed, 3);
        assert_eq!(report.rows[0].name.as_deref(), Some("updater.exe"));
        assert_eq!(report.rows[0].tag, Tag::NotOnList);
        assert_eq!(report.rows[0].note, Some(TagNote::NotOnList));
        let firefox = report
            .rows
            .iter()
            .find(|r| r.name.as_deref() == Some("firefox.exe"))
            .unwrap();
        assert_eq!(firefox.tag, Tag::Known);
        assert_eq!((firefox.internet, firefox.local_network), (4, 1));
        assert_eq!(firefox.endpoints.iter().map(|e| e.count).sum::<u32>(), 5);
        let svc = report
            .rows
            .iter()
            .find(|r| r.name.as_deref() == Some("svchost.exe"))
            .unwrap();
        // System program whose folder could not be read: kept, but only the name was checked.
        assert_eq!((svc.tag, svc.note), (Tag::System, Some(TagNote::NameOnly)));
    }

    #[test]
    fn a_copied_name_in_another_folder_is_not_trusted() {
        let mut snap = demo_snapshot(Os::Windows, 0);
        snap.connections[0].process.path = Some(r"D:\Games\firefox.exe".to_owned());
        let report = analyze(&snap, &list(), false);
        let fake = report
            .rows
            .iter()
            .find(|r| r.path.as_deref() == Some(r"D:\Games\firefox.exe"))
            .unwrap();
        assert_eq!(
            (fake.tag, fake.note),
            (Tag::TakeALook, Some(TagNote::UnusualFolder))
        );
    }

    #[test]
    fn programs_in_temporary_or_downloads_folders_are_worth_a_look() {
        let l = list();
        let c = |name, path| classify(Some(name), Some(path), Os::Windows, &l);
        // A known name, and an unknown one, both running from Downloads or Temp.
        assert_eq!(
            c("firefox.exe", r"%USERPROFILE%\Downloads\firefox.exe").1,
            Some(TagNote::TemporaryFolder)
        );
        let (tag, note, _) = c(
            "setup-helper.exe",
            r"%USERPROFILE%\AppData\Local\Temp\x\a.exe",
        );
        assert_eq!(
            (tag, note),
            (Tag::TakeALook, Some(TagNote::TemporaryFolder))
        );
        assert_eq!(
            classify(Some("helper"), Some("/tmp/helper"), Os::Linux, &l).0,
            Tag::TakeALook
        );
        // A normal folder: unknown programs are only "not on the list yet", never alarming.
        let (tag, note, _) = c(
            "examplevpn.exe",
            r"C:\Program Files\ExampleVPN\examplevpn.exe",
        );
        assert_eq!((tag, note), (Tag::NotOnList, Some(TagNote::NotOnList)));
    }

    #[test]
    fn names_that_imitate_a_system_program_are_worth_a_look() {
        let l = list();
        for fake in [
            "svch0st.exe",
            "scvhost.exe",
            "svchost1.exe",
            "svchosts.exe",
            "svhost.exe",
        ] {
            let (tag, note, _) = classify(Some(fake), None, Os::Windows, &l);
            assert_eq!(
                (tag, note),
                (Tag::TakeALook, Some(TagNote::ImitatesSystem)),
                "{fake}"
            );
        }
        // The real name, and names that are simply different, are not imitations.
        assert_eq!(
            classify(Some("svchost.exe"), None, Os::Windows, &l).0,
            Tag::System
        );
        assert_eq!(
            classify(Some("chrome.exe"), None, Os::Windows, &l).0,
            Tag::NotOnList
        );
        assert_eq!(edit_distance("svchost.exe", "svch0st.exe"), 1);
        assert_eq!(look_alike_form("1sass.exe"), look_alike_form("lsass.exe"));
    }

    #[test]
    fn an_entry_without_a_documented_folder_is_a_name_match_only() {
        let mut l = list();
        l[0].folders.clear();
        let (tag, note, _) = classify(
            Some("firefox.exe"),
            Some(r"D:\Games\firefox.exe"),
            Os::Windows,
            &l,
        );
        assert_eq!((tag, note), (Tag::Known, Some(TagNote::NameMatchOnly)));
    }

    #[test]
    fn windows_system_process_gets_a_calm_note_not_a_known_tag() {
        let mut snap = demo_snapshot(Os::Windows, 0);
        snap.listeners.push(Listener {
            process: ProcessRef {
                pid: 4,
                name: Some("System".into()),
                path: None,
            },
            protocol: Protocol::Tcp,
            port: 445,
            open_to_network: true,
        });
        let report = analyze(&snap, &list(), false);
        let system = report
            .rows
            .iter()
            .find(|r| r.name.as_deref() == Some("System"))
            .unwrap();
        assert_eq!(
            (system.tag, system.note),
            (Tag::NotOnList, Some(TagNote::WindowsSystem))
        );
        // Listening only: not counted among connected programs, but as open to the network.
        assert_eq!(report.overview.to_check, 0);
        assert_eq!(report.overview.open_to_network, 2);
    }

    #[test]
    fn where_does_it_go_groups_by_country_and_network() {
        let report = analyze_with(&demo_snapshot(Os::Windows, 0), &list(), true, &demo_place);
        let d = &report.destinations;
        // 6 internet addresses, 5 placed (192.0.2.55 is unknown).
        assert_eq!((d.addresses, d.placed), (6, 5));
        let first = &d.by_country[0];
        assert_eq!(first.key.as_ref().unwrap().code, "CA");
        assert_eq!((first.connections, first.addresses), (3, 2));
        assert!(d.by_country.last().unwrap().key.is_none());
        assert_eq!(d.by_country.iter().map(|b| b.connections).sum::<u32>(), 7);
        assert_eq!(d.by_network[0].key.as_ref().unwrap().asn, 64_500);
        // The local-network address is never looked up.
        let local = report
            .rows
            .iter()
            .flat_map(|r| &r.endpoints)
            .find(|e| e.reach == Reach::LocalNetwork)
            .unwrap();
        assert!(local.place.is_none());
    }

    #[test]
    fn without_a_database_nothing_is_placed() {
        let report = analyze(&demo_snapshot(Os::Windows, 0), &list(), false);
        assert_eq!(report.destinations.placed, 0);
        assert_eq!(report.destinations.by_country.len(), 1);
        assert!(report.destinations.by_country[0].key.is_none());
    }

    #[test]
    fn the_list_is_per_operating_system() {
        let report = analyze(&demo_snapshot(Os::Linux, 0), &list(), false);
        assert!(report.rows.iter().all(|r| r.tag != Tag::Known));
    }

    #[test]
    fn demo_uses_documentation_addresses_only() {
        for os in [Os::Windows, Os::Linux] {
            for c in demo_snapshot(os, 0).connections {
                let text = c.remote.to_string();
                assert!(
                    text.starts_with("192.0.2.")
                        || text.starts_with("198.51.100.")
                        || text.starts_with("203.0.113.")
                        || text.starts_with("2001:db8:")
                        || text.starts_with("192.168."),
                    "{text}"
                );
            }
        }
    }
}
