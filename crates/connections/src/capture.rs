//! Expert mode: is a packet-capture library installed by the user, and where? Only checks
//! that the library file exists at its standard install path; never loads, opens or installs
//! it (`vestige-capture` loads it, after the opt-in, from the path found here only).

use std::path::{Path, PathBuf};

use vestige_core::traffic::CaptureLibrary;

/// The installed library, if any.
pub fn installed() -> Option<CaptureLibrary> {
    library().map(|(kind, _)| kind)
}

/// The installed library and its absolute path, if any. Never the current folder or `PATH`.
pub fn library() -> Option<(CaptureLibrary, PathBuf)> {
    first_existing(&candidates()).map(|path| (LIBRARY, path))
}

#[cfg(windows)]
const LIBRARY: CaptureLibrary = CaptureLibrary::Npcap;
#[cfg(not(windows))]
const LIBRARY: CaptureLibrary = CaptureLibrary::Libpcap;

#[cfg(windows)]
fn candidates() -> Vec<PathBuf> {
    // The Windows folder from the registry, not from the `SystemRoot` variable (which the
    // program that starts Vestige could set). Npcap's own folder only: a `wpcap.dll` directly
    // in System32 may be the old WinPcap.
    let root = windows_registry::LOCAL_MACHINE
        .open(r"SOFTWARE\Microsoft\Windows NT\CurrentVersion")
        .and_then(|k| k.get_string("SystemRoot"));
    root.map(|root| {
        vec![
            Path::new(&root)
                .join("System32")
                .join("Npcap")
                .join("wpcap.dll"),
        ]
    })
    .unwrap_or_default()
}

#[cfg(not(windows))]
fn candidates() -> Vec<PathBuf> {
    // 64-bit and per-architecture folders first: on Fedora-like systems `/usr/lib` holds the
    // 32-bit library, which a 64-bit Vestige cannot load.
    let folders = [
        "/usr/lib/x86_64-linux-gnu",
        "/usr/lib/aarch64-linux-gnu",
        "/lib/x86_64-linux-gnu",
        "/lib/aarch64-linux-gnu",
        "/usr/lib64",
        "/lib64",
        "/usr/lib",
        "/lib",
    ];
    folders
        .iter()
        .flat_map(|f| ["libpcap.so.1", "libpcap.so.0.8"].map(|n| Path::new(f).join(n)))
        .collect()
}

fn first_existing(paths: &[PathBuf]) -> Option<PathBuf> {
    paths
        .iter()
        .find(|p| p.is_absolute() && p.is_file())
        .cloned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_file_must_exist_a_folder_does_not_count() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("libpcap.so.1");
        assert_eq!(
            first_existing(&[file.clone(), dir.path().to_path_buf()]),
            None
        );
        std::fs::write(&file, b"").unwrap();
        assert_eq!(
            first_existing(&[dir.path().join("missing"), file.clone()]),
            Some(file)
        );
        assert_eq!(first_existing(&["libpcap.so.1".into()]), None, "relative");
        assert!(!candidates().is_empty());
        assert!(candidates().iter().all(|p| p.is_absolute()));
    }
}
