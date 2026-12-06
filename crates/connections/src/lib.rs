//! My connections: a live snapshot of which program on this computer is connected to which
//! address, and the reviewed list of known programs.
//!
//! One platform interface, [`snapshot`], with one implementation per operating system:
//! - **Windows**: the TCP and UDP tables of IP Helper (through `netstat2`) and the process list
//!   (through `sysinfo`). No administrator rights needed for the tables and the program names;
//!   the folder of a program is readable only for the user's own, non-elevated programs.
//! - **Linux**: `/proc/net/{tcp,tcp6,udp,udp6}` and `/proc/<pid>/fd`, read with the standard
//!   library only. Without root, sockets of other users' programs (most system services) cannot
//!   be matched to a program; they are counted as unidentified.
//!
//! Privacy: the snapshot is returned to the caller and nothing else. No reverse DNS, no network
//! request, nothing saved or logged here. The user's home folder is replaced by `%USERPROFILE%`
//! or `~` in program paths before they leave this crate.

use vestige_core::connections::{Os, Snapshot};

pub mod capture;
pub mod firewall;
pub mod geo;
pub mod known;
pub mod sockdiag;
pub mod traffic;
pub mod wifi;
// Compiled everywhere so its parser is tested on every system; used only on Linux.
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
mod procnet;

#[cfg(target_os = "linux")]
mod linux;
#[cfg(windows)]
mod windows;

/// The snapshot could not be taken.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum SnapshotError {
    #[error("the connection table could not be read")]
    Unavailable,
    #[error("not available on this operating system yet")]
    Unsupported,
}

/// The operating system this build runs on, if My connections supports it.
#[must_use]
pub const fn current_os() -> Option<Os> {
    if cfg!(windows) {
        Some(Os::Windows)
    } else if cfg!(target_os = "linux") {
        Some(Os::Linux)
    } else {
        None
    }
}

/// Takes a snapshot now. `taken_at` is the current Unix time (the caller owns the clock).
///
/// # Errors
/// [`SnapshotError::Unavailable`] if the operating system refused the tables,
/// [`SnapshotError::Unsupported`] on other operating systems.
pub fn snapshot(taken_at: u64) -> Result<Snapshot, SnapshotError> {
    #[cfg(windows)]
    {
        windows::snapshot(taken_at)
    }
    #[cfg(target_os = "linux")]
    {
        linux::snapshot(taken_at)
    }
    #[cfg(not(any(windows, target_os = "linux")))]
    {
        let _ = taken_at;
        Err(SnapshotError::Unsupported)
    }
}

/// First port of the operating system's temporary ("ephemeral") range. UDP sockets at or above
/// it are left out of the listening ports: programs open them for their own outgoing traffic
/// (DNS, video calls, QUIC), not to be reached by other devices.
#[must_use]
pub const fn ephemeral_start(os: Os) -> u16 {
    match os {
        // Windows default dynamic port range (49152-65535).
        Os::Windows => 49_152,
        // Linux default `net.ipv4.ip_local_port_range` (32768-60999).
        Os::Linux => 32_768,
    }
}

/// Replaces the user's home folder at the start of `path` with `%USERPROFILE%` (Windows) or
/// `~` (Linux), so a path never carries the user name to the window or a screenshot.
#[must_use]
pub fn mask_home(path: &str, home: Option<&str>, os: Os) -> String {
    let Some(home) = home.filter(|h| h.len() > 1) else {
        return path.to_owned();
    };
    let home = home.trim_end_matches(['\\', '/']);
    let (matches, marker) = match os {
        Os::Windows => (
            path.len() >= home.len()
                && path.is_char_boundary(home.len())
                && path[..home.len()].eq_ignore_ascii_case(home),
            "%USERPROFILE%",
        ),
        Os::Linux => (path.starts_with(home), "~"),
    };
    let rest = if matches { &path[home.len()..] } else { "" };
    if matches && (rest.is_empty() || rest.starts_with(['\\', '/'])) {
        format!("{marker}{rest}")
    } else {
        path.to_owned()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn home_is_masked_and_nothing_else() {
        // Made-up home folders (a real profile folder would be under `Users` or `home`).
        let w = |p: &str| mask_home(p, Some(r"D:\Profiles\Sample"), Os::Windows);
        assert_eq!(
            w(r"d:\profiles\sample\AppData\Local\app.exe"),
            r"%USERPROFILE%\AppData\Local\app.exe"
        );
        assert_eq!(
            w(r"D:\Profiles\SampleOther\app.exe"),
            r"D:\Profiles\SampleOther\app.exe"
        );
        assert_eq!(
            w(r"C:\Windows\System32\svchost.exe"),
            r"C:\Windows\System32\svchost.exe"
        );
        let l = |p: &str| mask_home(p, Some("/srv/profiles/sample/"), Os::Linux);
        assert_eq!(l("/srv/profiles/sample/.local/bin/x"), "~/.local/bin/x");
        assert_eq!(l("/srv/profiles/sampler/x"), "/srv/profiles/sampler/x");
        assert_eq!(l("/usr/bin/x"), "/usr/bin/x");
        assert_eq!(mask_home("/x", None, Os::Linux), "/x");
    }
}

/// Live check on the machine running the tests. Ignored by default (CI never runs it): it reads
/// the real connection table and prints **counts only**, never an address, port or name.
#[cfg(test)]
mod live {
    #[test]
    #[ignore = "reads this computer's real connection table; run by hand"]
    fn live_snapshot_counts_only() {
        let Ok(snap) = super::snapshot(0) else {
            panic!("snapshot failed");
        };
        let named = snap
            .connections
            .iter()
            .filter(|c| c.process.name.is_some())
            .count();
        let with_path = snap
            .connections
            .iter()
            .filter(|c| c.process.path.is_some())
            .count();
        println!(
            "connections {} (named {named}, with folder {with_path}), listeners {}, recently closed {}",
            snap.connections.len(),
            snap.listeners.len(),
            snap.recently_closed
        );
        assert!(!snap.connections.is_empty() || !snap.listeners.is_empty());
    }
}
