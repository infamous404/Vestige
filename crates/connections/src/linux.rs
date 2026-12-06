//! Linux: `/proc/net/{tcp,tcp6,udp,udp6}` and `/proc/<pid>/fd`, standard library only.
//!
//! Without root, `/proc/<pid>/fd` of other users' programs (most system services) cannot be
//! read: their sockets get no program and count as unidentified. `/proc/<pid>/comm` (the name)
//! is readable for every process; `/proc/<pid>/exe` (the path) only for the user's own.

use std::collections::HashMap;
use std::fs;
use std::net::IpAddr;

use vestige_core::connections::{Connection, Listener, Os, ProcessRef, Protocol, Snapshot};

use crate::procnet::{self, State};
use crate::{SnapshotError, ephemeral_start, mask_home};

/// Socket inode → process id, for every process whose descriptors we may read.
fn owners() -> HashMap<u64, u32> {
    let mut map = HashMap::new();
    let Ok(entries) = fs::read_dir("/proc") else {
        return map;
    };
    for entry in entries.flatten() {
        let Some(pid) = entry
            .file_name()
            .to_str()
            .and_then(|s| s.parse::<u32>().ok())
        else {
            continue;
        };
        let Ok(fds) = fs::read_dir(format!("/proc/{pid}/fd")) else {
            continue; // another user's process without root
        };
        for fd in fds.flatten() {
            if let Ok(target) = fs::read_link(fd.path())
                && let Some(inode) = target.to_str().and_then(procnet::socket_inode)
            {
                map.insert(inode, pid);
            }
        }
    }
    map
}

fn process(pid: Option<u32>, home: Option<&str>) -> ProcessRef {
    let Some(pid) = pid else {
        return ProcessRef::default();
    };
    ProcessRef {
        pid,
        name: fs::read_to_string(format!("/proc/{pid}/comm"))
            .ok()
            .map(|s| s.trim_end().to_owned())
            .filter(|s| !s.is_empty()),
        path: fs::read_link(format!("/proc/{pid}/exe"))
            .ok()
            .map(|p| mask_home(&p.display().to_string(), home, Os::Linux)),
    }
}

pub(crate) fn snapshot(taken_at: u64) -> Result<Snapshot, SnapshotError> {
    let read = |name: &str| fs::read_to_string(format!("/proc/net/{name}")).unwrap_or_default();
    let tcp: Vec<_> = procnet::parse(&read("tcp"), false)
        .into_iter()
        .chain(procnet::parse(&read("tcp6"), true))
        .collect();
    let udp: Vec<_> = procnet::parse(&read("udp"), false)
        .into_iter()
        .chain(procnet::parse(&read("udp6"), true))
        .collect();
    if tcp.is_empty() && udp.is_empty() && fs::metadata("/proc/net/tcp").is_err() {
        return Err(SnapshotError::Unavailable);
    }
    let owners = owners();
    let home = std::env::var("HOME").ok();
    let mut cache: HashMap<u32, ProcessRef> = HashMap::new();
    let mut proc_of = |inode: u64| -> ProcessRef {
        let pid = owners.get(&inode).copied();
        match pid {
            Some(p) => cache
                .entry(p)
                .or_insert_with(|| process(Some(p), home.as_deref()))
                .clone(),
            None => ProcessRef::default(),
        }
    };
    let open_to_network = |ip: IpAddr| !ip.is_loopback();

    let mut snap = Snapshot {
        os: Os::Linux,
        taken_at,
        connections: Vec::new(),
        listeners: Vec::new(),
        recently_closed: 0,
    };
    for row in tcp {
        match row.state {
            State::Listen => snap.listeners.push(Listener {
                process: proc_of(row.inode),
                protocol: Protocol::Tcp,
                port: row.local_port,
                open_to_network: open_to_network(row.local),
            }),
            State::Open => {
                if row.remote.is_loopback() {
                    continue;
                }
                snap.connections.push(Connection {
                    process: proc_of(row.inode),
                    remote: row.remote,
                    remote_port: row.remote_port,
                    local_port: row.local_port,
                    socket: row.inode,
                });
            }
            State::Other(_) => {
                if !row.remote.is_loopback() {
                    snap.recently_closed += 1;
                }
            }
        }
    }
    for row in udp {
        if row.local_port == 0 || row.local_port >= ephemeral_start(Os::Linux) {
            continue;
        }
        snap.listeners.push(Listener {
            process: proc_of(row.inode),
            protocol: Protocol::Udp,
            port: row.local_port,
            open_to_network: open_to_network(row.local),
        });
    }
    Ok(snap)
}
