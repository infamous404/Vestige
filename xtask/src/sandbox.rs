//! The rule for every measurement, test and demo: **a throwaway data folder, never the user's
//! real data**.
//!
//! Anything in xtask that starts the app does it through [`Sandbox::command`], which sets
//! `VESTIGE_DATA_DIR` to a new folder under `target/tmp/`. With that variable the app keeps its
//! database and its WebView2 profile in that folder, keeps its keys in memory only (the OS
//! keychain is not touched), and refuses to start if the folder is, contains or is inside a real
//! data folder (`app/src-tauri/src/datadir.rs`).
//!
//! As a second check, [`RealData`] records the real data folder before a run and compares it
//! afterwards: a run that changed it fails loudly.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

/// Must match `DATA_DIR_ENV` in `app/src-tauri/src/datadir.rs` (checked by a test).
pub(crate) const DATA_DIR_ENV: &str = "VESTIGE_DATA_DIR";

/// The app identifier in `tauri.conf.json`: the name of the real data folder.
const APP_IDENTIFIER: &str = "ca.vestige.desktop";

/// A new, empty data folder for one run of the app.
pub(crate) struct Sandbox {
    dir: PathBuf,
}

impl Sandbox {
    /// Creates `target/tmp/<label>/data-<timestamp>`.
    pub(crate) fn new(label: &str) -> Result<Self, String> {
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_millis())
            .unwrap_or(0);
        let dir = Path::new("target/tmp")
            .join(label)
            .join(format!("data-{stamp}"));
        fs::create_dir_all(&dir).map_err(|e| format!("cannot create {}: {e}", dir.display()))?;
        let dir = std::path::absolute(&dir).map_err(|e| e.to_string())?;
        Ok(Self { dir })
    }

    pub(crate) fn dir(&self) -> &Path {
        &self.dir
    }

    /// The only way xtask starts the app: with the throwaway folder, and without any inherited
    /// variable that would move the WebView2 profile somewhere else.
    pub(crate) fn command(&self, exe: &Path) -> Command {
        let mut command = Command::new(exe);
        command
            .env(DATA_DIR_ENV, &self.dir)
            .env_remove("WEBVIEW2_USER_DATA_FOLDER");
        command
    }

    /// Deletes the folder. Best effort: WebView2 may hold files for a moment after exit.
    pub(crate) fn remove(self) {
        for _ in 0..10 {
            if fs::remove_dir_all(&self.dir).is_ok() {
                return;
            }
            std::thread::sleep(std::time::Duration::from_millis(300));
        }
        println!(
            "    note: {} could not be deleted yet (fake data only); delete it later",
            self.dir.display()
        );
    }
}

/// What the real data folders looked like at one moment: every file directly inside them, with
/// size and modification time. File names only, never contents.
#[derive(PartialEq, Eq)]
pub(crate) struct RealData(Vec<(PathBuf, u64, Option<SystemTime>)>);

impl RealData {
    /// The installed app's folder and the development builds' folder.
    fn folders() -> Vec<PathBuf> {
        let base = std::env::var_os("LOCALAPPDATA")
            .map(PathBuf::from)
            .or_else(|| {
                std::env::var_os("XDG_DATA_HOME")
                    .map(PathBuf::from)
                    .or_else(|| {
                        std::env::var_os("HOME").map(|h| Path::new(&h).join(".local/share"))
                    })
            });
        base.map(|base| {
            vec![
                base.join(APP_IDENTIFIER),
                base.join(format!("{APP_IDENTIFIER}.dev")),
            ]
        })
        .unwrap_or_default()
    }

    pub(crate) fn snapshot() -> Self {
        let mut files = Vec::new();
        for folder in Self::folders() {
            let Ok(entries) = fs::read_dir(&folder) else {
                continue;
            };
            for entry in entries.flatten() {
                let Ok(meta) = entry.metadata() else { continue };
                if meta.is_file() {
                    files.push((entry.path(), meta.len(), meta.modified().ok()));
                }
            }
        }
        files.sort();
        Self(files)
    }

    /// Fails if the real data changed since `self` was taken.
    pub(crate) fn verify_unchanged(&self) -> Result<(), String> {
        if *self == Self::snapshot() {
            Ok(())
        } else {
            Err(
                "THE REAL DATA FOLDER CHANGED DURING THIS RUN. Nothing started here should touch \
                 it. If Vestige itself was open at the same time, close it and run again; \
                 otherwise this is a bug in the throwaway-folder guard."
                    .into(),
            )
        }
    }
}

/// `cargo xtask demo [--exe <path>]`: opens a build with an empty throwaway folder, for demos
/// and screenshots. Use the app's demo mode (Settings) for fake results.
pub(crate) fn demo(args: &[String]) -> Result<(), String> {
    let exe = match args {
        [] => PathBuf::from("target/release/vestige-app.exe"),
        [flag, path] if flag == "--exe" => PathBuf::from(path),
        _ => return Err("usage: cargo xtask demo [--exe <path>]".into()),
    };
    if !exe.is_file() {
        return Err(format!(
            "{} not found: build it first with `cargo xtask release`",
            exe.display()
        ));
    }
    let before = RealData::snapshot();
    let sandbox = Sandbox::new("demo")?;
    println!(
        "==> starting {} with a throwaway data folder ({})",
        exe.display(),
        sandbox.dir().display()
    );
    println!("    Nothing here is saved after you close the window. Your real data is not used.");
    let status = sandbox
        .command(&exe)
        .status()
        .map_err(|e| format!("cannot start the app: {e}"))?;
    // The app deletes its WebView2 profile when it closes; say so before the folder goes.
    let profile_left = sandbox.dir().join("EBWebView").exists();
    println!(
        "    WebView2 profile folder (EBWebView) after closing: {}",
        if profile_left {
            "STILL THERE (report this)"
        } else {
            "gone"
        }
    );
    sandbox.remove();
    before.verify_unchanged()?;
    println!("==> closed ({status}); real data folder unchanged (checked)");
    Ok(())
}
