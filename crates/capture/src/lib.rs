//! Expert mode of Traffic (`docs/design/traffic.md`, section 13): packet metadata from the
//! capture library the user installed themselves (Npcap on Windows, libpcap on Linux).
//! Vestige ships no library and links none: it loads the user's own at run time, only after
//! the expert opt-in, from its standard install path, and unloads it when capture stops.
//!
//! - Metadata only: addresses, ports, protocol and length. Packet contents are never kept,
//!   shown or saved, and no capture file is ever written. The one payload read is a DNS
//!   answer, for the name of an address; names stay in memory only.
//! - Nothing is sent anywhere: this crate has no network code.
//! - `unsafe` only in [`pcap`] (loading and calling the library). The parsers ([`packet`],
//!   [`dns`]), the counters ([`tally`]) and the made-up packets ([`recorded`]) forbid it.

pub mod dns;
pub mod packet;
mod pcap;
pub mod recorded;
pub mod tally;

use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, PoisonError};

use vestige_core::traffic::CaptureState;

pub use tally::Tally;

/// The only library file names Vestige loads.
const LIBRARY_NAMES: [&str; 3] = ["wpcap.dll", "libpcap.so.1", "libpcap.so.0.8"];

/// A path Vestige may load: absolute, an existing file, one of [`LIBRARY_NAMES`]. The caller
/// gives the standard install path (`vestige_connections::capture::library`).
#[must_use]
pub fn loadable(path: &Path) -> bool {
    path.is_absolute()
        && path.is_file()
        && path
            .file_name()
            .and_then(|n| n.to_str())
            .is_some_and(|n| LIBRARY_NAMES.contains(&n))
}

/// Captures until `stop` is set, counting into `tally`; reports how it went through
/// [`Tally::state`]. Loads the library from `library` and unloads it before returning. Call it
/// on its own thread: a read waits at most half a second, so `stop` is seen quickly.
pub fn run(library: &Path, stop: &AtomicBool, tally: &Mutex<Tally>) {
    let lock = || tally.lock().unwrap_or_else(PoisonError::into_inner);
    if !loadable(library) {
        lock().set_state(CaptureState::NotLoaded);
        return;
    }
    let mut capture = match pcap::Capture::open(library) {
        Ok(capture) => capture,
        Err(state) => {
            lock().set_state(state);
            return;
        }
    };
    {
        let mut t = lock();
        t.set_local(capture.local());
        t.set_state(CaptureState::Running);
    }
    while !stop.load(Ordering::Relaxed) {
        if capture.next(|link, frame| lock().add(link, frame)).is_err() {
            lock().set_state(CaptureState::Failed);
            break;
        }
    }
    // Closes the handle, then unloads the library.
    drop(capture);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_absolute_existing_library_files_are_loadable() {
        let dir = std::env::temp_dir().join("vestige-capture-loadable");
        std::fs::create_dir_all(&dir).unwrap();
        let good = dir.join("libpcap.so.1");
        assert!(!loadable(&good), "missing file");
        std::fs::write(&good, b"").unwrap();
        assert!(loadable(&good));
        let other = dir.join("evil.dll");
        std::fs::write(&other, b"").unwrap();
        assert!(!loadable(&other), "other name");
        assert!(!loadable(Path::new("libpcap.so.1")), "relative");
        assert!(!loadable(Path::new("wpcap.dll")), "relative");
        assert!(!loadable(&dir), "folder");
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_path_that_cannot_be_loaded_stops_at_once() {
        let tally = Mutex::new(Tally::new(false));
        run(Path::new("wpcap.dll"), &AtomicBool::new(false), &tally);
        assert_eq!(tally.lock().unwrap().state(), CaptureState::NotLoaded);
    }
}
