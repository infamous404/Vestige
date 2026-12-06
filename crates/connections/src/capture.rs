//! Expert mode: is a packet-capture library installed by the user? Only checks that the
//! library file exists; never loads, opens or installs it.

use std::path::{Path, PathBuf};

use vestige_core::traffic::CaptureLibrary;

/// The installed library, if any.
pub fn installed() -> Option<CaptureLibrary> {
    first_existing(&candidates()).then_some(LIBRARY)
}

#[cfg(windows)]
const LIBRARY: CaptureLibrary = CaptureLibrary::Npcap;
#[cfg(not(windows))]
const LIBRARY: CaptureLibrary = CaptureLibrary::Libpcap;

#[cfg(windows)]
fn candidates() -> Vec<PathBuf> {
    // Npcap's own folder only: a `wpcap.dll` directly in System32 may be the old WinPcap.
    let root = std::env::var_os("SystemRoot").unwrap_or_else(|| r"C:\Windows".into());
    vec![
        Path::new(&root)
            .join("System32")
            .join("Npcap")
            .join("wpcap.dll"),
    ]
}

#[cfg(not(windows))]
fn candidates() -> Vec<PathBuf> {
    let folders = [
        "/usr/lib",
        "/usr/lib64",
        "/lib",
        "/lib64",
        "/usr/lib/x86_64-linux-gnu",
        "/usr/lib/aarch64-linux-gnu",
        "/lib/x86_64-linux-gnu",
        "/lib/aarch64-linux-gnu",
    ];
    folders
        .iter()
        .flat_map(|f| ["libpcap.so.1", "libpcap.so.0.8"].map(|n| Path::new(f).join(n)))
        .collect()
}

fn first_existing(paths: &[PathBuf]) -> bool {
    paths.iter().any(|p| p.is_file())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_file_must_exist_a_folder_does_not_count() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("libpcap.so.1");
        assert!(!first_existing(&[file.clone(), dir.path().to_path_buf()]));
        std::fs::write(&file, b"").unwrap();
        assert!(first_existing(&[dir.path().join("missing"), file]));
        assert!(candidates().iter().all(|p| p.is_absolute()));
    }
}
