//! Where Vestige keeps its data, and the guard that keeps tests, demos and measurements away
//! from the user's real data.
//!
//! Three modes:
//! - **Real**: the installed (release) app. Data folder named after the app identifier, keys in
//!   the OS keychain under the production service name.
//! - **Dev**: every development build. A separate folder (`<identifier>.dev`) and a separate
//!   keychain service, so code under development never opens or migrates the real database.
//! - **Throwaway**: any build started with `VESTIGE_DATA_DIR=<absolute folder>` (what
//!   `cargo xtask netcheck` and `cargo xtask demo` do). The folder is emptied of Vestige's files
//!   at every start, and the keys live in memory only: the OS keychain is never touched.
//!
//! The guard fails closed: a bad `VESTIGE_DATA_DIR` stops the app instead of falling back to the
//! real data.

use std::ffi::OsStr;
use std::fmt;
use std::path::{Component, Path, PathBuf};
use std::sync::Arc;

use vestige_storage::secrets::{MemorySecretStore, OsKeychain, SERVICE, SecretError, SecretStore};
use vestige_storage::{WEBVIEW_FOLDER, db::delete_database_files};

/// Environment variable naming a throwaway data folder.
pub const DATA_DIR_ENV: &str = "VESTIGE_DATA_DIR";

/// Written by Vestige in a throwaway folder it created. Only folders with this file are ever
/// emptied.
pub const THROWAWAY_MARKER: &str = ".vestige-throwaway";

/// Keychain service of development builds (never the production one).
const DEV_SERVICE: &str = "Vestige-dev";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DataMode {
    Real,
    Dev,
    Throwaway,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DataLocation {
    pub dir: PathBuf,
    pub mode: DataMode,
}

#[derive(Debug, PartialEq, Eq)]
pub enum DataDirError {
    /// `VESTIGE_DATA_DIR` must be an absolute path without `..`.
    NotAbsolute,
    /// `VESTIGE_DATA_DIR` is, contains or is inside a real or development data folder.
    OverlapsRealData,
    /// The folder has content but was not created by Vestige as a throwaway folder.
    NotThrowaway,
    Io(String),
}

impl fmt::Display for DataDirError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotAbsolute => write!(f, "{DATA_DIR_ENV} must be an absolute path without `..`"),
            Self::OverlapsRealData => write!(
                f,
                "{DATA_DIR_ENV} points at (or around) Vestige's own data folder: refused"
            ),
            Self::NotThrowaway => write!(
                f,
                "{DATA_DIR_ENV} is a folder with content that Vestige did not create: refused"
            ),
            Self::Io(err) => write!(f, "the data folder could not be prepared: {err}"),
        }
    }
}

impl std::error::Error for DataDirError {}

/// The app identifier: it names the data folder. Must match `identifier` in
/// `app/src-tauri/tauri.conf.json` (guard test).
pub const APP_IDENTIFIER: &str = "ca.vestige.desktop";

/// The installed app's data folder, found like Tauri's `app_local_data_dir`, for tools that run
/// without Tauri (the CLI): `%LOCALAPPDATA%\<identifier>` on Windows, and
/// `$XDG_DATA_HOME/<identifier>` (default `$HOME/.local/share/<identifier>`) on Linux. `None`
/// if the variables are missing or not absolute paths. Pass the result to [`resolve`], which
/// still decides the mode (real, development or throwaway).
#[must_use]
pub fn local_data_dir() -> Option<PathBuf> {
    let absolute = |var: &str| {
        std::env::var_os(var)
            .filter(|v| !v.is_empty())
            .map(PathBuf::from)
            .filter(|p| p.is_absolute())
    };
    let base = if cfg!(windows) {
        absolute("LOCALAPPDATA")?
    } else {
        absolute("XDG_DATA_HOME")
            .or_else(|| absolute("HOME").map(|home| home.join(".local").join("share")))?
    };
    Some(base.join(APP_IDENTIFIER))
}

/// The development data folder next to the real one.
fn dev_dir(real_dir: &Path) -> PathBuf {
    let mut name = real_dir
        .file_name()
        .map(OsStr::to_os_string)
        .unwrap_or_default();
    name.push(".dev");
    real_dir.with_file_name(name)
}

/// Path components, lower-cased (Windows paths are case-insensitive; being stricter elsewhere
/// only refuses more).
fn parts(path: &Path) -> Vec<String> {
    path.components()
        .map(|c| c.as_os_str().to_string_lossy().to_lowercase())
        .collect()
}

fn overlaps(a: &Path, b: &Path) -> bool {
    let (a, b) = (parts(a), parts(b));
    a.starts_with(&b) || b.starts_with(&a)
}

/// Decides the data folder and mode. `real_dir` is the folder of the installed app,
/// `override_dir` the value of [`DATA_DIR_ENV`].
pub fn resolve(
    real_dir: &Path,
    override_dir: Option<&OsStr>,
    debug_build: bool,
) -> Result<DataLocation, DataDirError> {
    let dev = dev_dir(real_dir);
    match override_dir.filter(|v| !v.is_empty()) {
        Some(value) => {
            let dir = PathBuf::from(value);
            if !dir.is_absolute() || dir.components().any(|c| c == Component::ParentDir) {
                return Err(DataDirError::NotAbsolute);
            }
            if overlaps(&dir, real_dir) || overlaps(&dir, &dev) {
                return Err(DataDirError::OverlapsRealData);
            }
            Ok(DataLocation {
                dir,
                mode: DataMode::Throwaway,
            })
        }
        None if debug_build => Ok(DataLocation {
            dir: dev,
            mode: DataMode::Dev,
        }),
        None => Ok(DataLocation {
            dir: real_dir.to_path_buf(),
            mode: DataMode::Real,
        }),
    }
}

fn io(err: std::io::Error) -> DataDirError {
    DataDirError::Io(err.kind().to_string())
}

/// Before anything opens the folder (and before the window exists). A throwaway folder must be
/// new, empty or marked as Vestige's; its database from an earlier run is deleted (its key was
/// only ever in memory). In every mode, the WebView2 folder of the previous run is deleted, so
/// the window always starts from an empty browser profile.
pub fn prepare(location: &DataLocation) -> Result<(), DataDirError> {
    let dir = &location.dir;
    if location.mode == DataMode::Throwaway {
        let marker = dir.join(THROWAWAY_MARKER);
        let has_content = std::fs::read_dir(dir).is_ok_and(|mut entries| entries.next().is_some());
        if has_content && !marker.is_file() {
            return Err(DataDirError::NotThrowaway);
        }
        std::fs::create_dir_all(dir).map_err(io)?;
        std::fs::write(&marker, b"").map_err(io)?;
        delete_database_files(dir).map_err(|err| DataDirError::Io(err.to_string()))?;
    }
    if let Err(err) = clear_webview_data(dir) {
        // Not fatal: WebView2 of a window that is still closing may hold it. Next start retries.
        tracing::warn!(error = %err.kind(), "WebView2 data of the previous run not deleted yet");
    }
    Ok(())
}

/// Deletes the WebView2 folder. Fails while a WebView2 process still has it open.
pub fn clear_webview_data(dir: &Path) -> std::io::Result<()> {
    match std::fs::remove_dir_all(dir.join(WEBVIEW_FOLDER)) {
        Err(err) if err.kind() != std::io::ErrorKind::NotFound => Err(err),
        _ => Ok(()),
    }
}

/// Where this mode keeps its keys. Throwaway folders never touch the OS keychain.
pub fn secret_store(mode: DataMode) -> Result<Arc<dyn SecretStore>, SecretError> {
    Ok(match mode {
        DataMode::Real => Arc::new(OsKeychain::with_service(SERVICE)?),
        DataMode::Dev => Arc::new(OsKeychain::with_service(DEV_SERVICE)?),
        DataMode::Throwaway => Arc::new(MemorySecretStore::new()),
    })
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;

    fn real() -> PathBuf {
        if cfg!(windows) {
            PathBuf::from(r"C:\Users\sample\AppData\Local\ca.vestige.desktop")
        } else {
            PathBuf::from("/home/sample/.local/share/ca.vestige.desktop")
        }
    }

    fn other(name: &str) -> PathBuf {
        if cfg!(windows) {
            PathBuf::from(r"C:\work\tmp").join(name)
        } else {
            PathBuf::from("/work/tmp").join(name)
        }
    }

    #[test]
    fn release_builds_use_the_real_folder_and_dev_builds_never_do() {
        let release = resolve(&real(), None, false).unwrap();
        assert_eq!((release.dir, release.mode), (real(), DataMode::Real));

        let dev = resolve(&real(), None, true).unwrap();
        assert_eq!(dev.mode, DataMode::Dev);
        assert_ne!(dev.dir, real());
        assert!(
            dev.dir
                .to_string_lossy()
                .ends_with("ca.vestige.desktop.dev")
        );
    }

    #[test]
    fn an_override_is_a_throwaway_folder_in_every_build() {
        for debug in [false, true] {
            let dir = other("netcheck");
            let got = resolve(&real(), Some(dir.as_os_str()), debug).unwrap();
            assert_eq!((got.dir, got.mode), (dir, DataMode::Throwaway));
        }
        // An empty value counts as not set.
        assert_eq!(
            resolve(&real(), Some(OsStr::new("")), false).unwrap().mode,
            DataMode::Real
        );
    }

    #[test]
    fn an_override_can_never_reach_the_real_data() {
        let parent = real().parent().unwrap().to_path_buf();
        let upper = PathBuf::from(real().to_string_lossy().to_uppercase());
        for bad in [
            real(),
            real().join("EBWebView"),
            parent,
            dev_dir(&real()),
            dev_dir(&real()).join("sub"),
        ] {
            assert_eq!(
                resolve(&real(), Some(bad.as_os_str()), false),
                Err(DataDirError::OverlapsRealData),
                "{}",
                bad.display()
            );
        }
        if cfg!(windows) {
            assert_eq!(
                resolve(&real(), Some(upper.as_os_str()), false),
                Err(DataDirError::OverlapsRealData)
            );
        }
        for bad in [PathBuf::from("relative"), other("a").join("..").join("b")] {
            assert_eq!(
                resolve(&real(), Some(bad.as_os_str()), false),
                Err(DataDirError::NotAbsolute)
            );
        }
    }

    #[test]
    fn a_throwaway_folder_is_emptied_only_if_vestige_made_it() {
        let tmp = tempfile::tempdir().unwrap();

        // Someone else's folder: refused, nothing touched.
        let foreign = tmp.path().join("documents");
        std::fs::create_dir_all(&foreign).unwrap();
        std::fs::write(foreign.join("vestige.db"), b"not ours").unwrap();
        let location = DataLocation {
            dir: foreign.clone(),
            mode: DataMode::Throwaway,
        };
        assert_eq!(prepare(&location), Err(DataDirError::NotThrowaway));
        assert!(foreign.join("vestige.db").exists());

        // A new folder: created and marked; a second start empties what the first left.
        let fresh = tmp.path().join("run-1");
        let location = DataLocation {
            dir: fresh.clone(),
            mode: DataMode::Throwaway,
        };
        prepare(&location).unwrap();
        assert!(fresh.join(THROWAWAY_MARKER).is_file());
        std::fs::write(fresh.join("vestige.db"), b"old run").unwrap();
        std::fs::create_dir_all(fresh.join(WEBVIEW_FOLDER).join("Default")).unwrap();
        prepare(&location).unwrap();
        assert!(!fresh.join("vestige.db").exists());
        assert!(!fresh.join(WEBVIEW_FOLDER).exists());
    }

    #[test]
    fn the_browser_profile_is_cleared_at_start_but_real_data_stays() {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path().to_path_buf();
        std::fs::write(dir.join("vestige.db"), b"real").unwrap();
        std::fs::create_dir_all(dir.join(WEBVIEW_FOLDER)).unwrap();
        prepare(&DataLocation {
            dir: dir.clone(),
            mode: DataMode::Real,
        })
        .unwrap();
        assert!(dir.join("vestige.db").exists());
        assert!(!dir.join(WEBVIEW_FOLDER).exists());
        assert!(!dir.join(THROWAWAY_MARKER).exists());
    }

    #[test]
    fn throwaway_keys_never_reach_the_keychain() {
        let store = secret_store(DataMode::Throwaway).unwrap();
        assert!(format!("{store:?}").contains("Memory"));
    }
}
