//! Clean a file (`docs/design/metadata.md`). Files reach this list two ways, both in Rust: a
//! drop on the window (Tauri's drag-and-drop event) and "Choose files" (the system dialog,
//! opened from Rust). The window gets names, findings and results, never a path; it names a
//! file by id. Everything stays in memory and leaves with the page; nothing is sent, saved,
//! scored, exported or logged (logs say counts and formats only).

use std::path::PathBuf;
use std::sync::Mutex;

use tauri::State;
use vestige_clean::{CleanProblem, Lang};
use vestige_ipc::{CleanFile, CleanList, CleanRef, CleanResult, CleanRun, IpcError, SetFlag};
use vestige_storage::SettingKey;

use crate::commands::{flag, with_db};
use crate::state::AppState;

type CmdResult<T> = Result<T, IpcError>;

/// Most files on the page at once (a dropped folder gives its top-level files only).
pub(crate) const MAX_FILES: usize = 200;

/// Where a file's bytes come from.
#[derive(Debug)]
enum Source {
    Path(PathBuf),
    /// Demo mode: a built-in sample, cleaned in memory only.
    Sample(Vec<u8>),
}

#[derive(Debug)]
struct Item {
    source: Source,
    view: CleanFile,
}

/// The page's state, in memory only.
#[derive(Debug, Default)]
pub(crate) struct CleanSession {
    open: bool,
    next_id: u32,
    items: Vec<Item>,
    truncated: bool,
    demo: bool,
}

impl CleanSession {
    fn push(&mut self, name: String, source: Source) {
        if self.items.len() >= MAX_FILES {
            self.truncated = true;
            return;
        }
        let read = match &source {
            Source::Path(p) => vestige_clean::inspect(p),
            Source::Sample(b) => vestige_clean::inspect_bytes(b),
        };
        self.next_id += 1;
        let view = match read {
            Ok(r) => CleanFile {
                id: self.next_id,
                name,
                format: Some(r.format),
                size: r.size,
                findings: r.findings,
                problem: None,
                result: None,
            },
            Err(problem) => CleanFile {
                id: self.next_id,
                name,
                format: None,
                size: 0,
                findings: Vec::new(),
                problem: Some(problem),
                result: None,
            },
        };
        self.items.push(Item { source, view });
    }

    fn add_paths(&mut self, paths: Vec<PathBuf>) {
        for path in paths {
            let files = if path.is_dir() {
                vestige_clean::folder_files(&path, MAX_FILES)
            } else {
                vec![path]
            };
            for file in files {
                let name = file
                    .file_name()
                    .map(|n| n.to_string_lossy().into_owned())
                    .unwrap_or_default();
                self.push(name, Source::Path(file));
            }
        }
    }

    fn list(&self) -> CleanList {
        CleanList {
            files: self.items.iter().map(|i| i.view.clone()).collect(),
            demo: self.demo,
            truncated: self.truncated,
        }
    }

    /// Demo mode: three built-in samples, made by Vestige with fake details.
    fn demo_samples(&mut self) {
        self.items.clear();
        self.demo = true;
        for (name, bytes) in [
            ("sample-photo.jpg", vestige_clean::samples::jpeg()),
            ("sample-report.docx", vestige_clean::samples::docx()),
            ("sample-report.pdf", vestige_clean::samples::pdf()),
        ] {
            self.push(name.to_owned(), Source::Sample(bytes));
        }
    }
}

fn session(state: &AppState) -> std::sync::MutexGuard<'_, CleanSession> {
    state
        .clean
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

fn demo(state: &AppState) -> bool {
    with_db(state, |db| Ok(flag(db, SettingKey::DemoMode))).unwrap_or(false)
}

/// Opening the page (drops count only while it is open); leaving it clears the list.
#[tauri::command]
pub(crate) fn clean_page(state: State<'_, AppState>, payload: SetFlag) -> CleanList {
    let demo = demo(&state);
    let mut s = session(&state);
    s.open = payload.enabled;
    if !payload.enabled {
        *s = CleanSession::default();
    } else if demo {
        s.demo_samples();
    } else if s.demo {
        *s = CleanSession {
            open: true,
            ..CleanSession::default()
        };
    }
    s.list()
}

#[tauri::command]
pub(crate) fn clean_list(state: State<'_, AppState>) -> CleanList {
    session(&state).list()
}

/// Files dropped on the window (called from the window event handler, in Rust).
pub(crate) fn dropped(state: &AppState, paths: Vec<PathBuf>) {
    if demo(state) {
        return;
    }
    let mut s = session(state);
    if s.open {
        let count = paths.len();
        tracing::info!(count, "clean: files dropped");
        s.add_paths(paths);
    }
}

/// "Choose files": the system's file dialog, from Rust. Not in demo mode.
#[tauri::command]
pub(crate) async fn clean_choose(
    app: tauri::AppHandle,
    state: State<'_, AppState>,
) -> CmdResult<CleanList> {
    use tauri_plugin_dialog::DialogExt as _;
    if demo(&state) {
        return Ok(session(&state).list());
    }
    let mut dialog = app.dialog().file();
    if let Some(dir) = dialog_dir(state.mode) {
        dialog = dialog.set_directory(dir);
    }
    let picked = dialog.blocking_pick_files().unwrap_or_default();
    let paths: Vec<PathBuf> = picked
        .into_iter()
        .filter_map(|p| p.into_path().ok())
        .collect();
    let count = paths.len();
    tracing::info!(count, "clean: files chosen");
    let mut s = session(&state);
    s.add_paths(paths);
    Ok(s.list())
}

/// Testing rule (CLAUDE.md): automation opens the dialog in its throwaway sample folder,
/// never in the owner's folders. Ignored on real data.
fn dialog_dir(mode: crate::datadir::DataMode) -> Option<PathBuf> {
    if mode == crate::datadir::DataMode::Real {
        return None;
    }
    let dir = PathBuf::from(std::env::var_os("VESTIGE_DIALOG_DIR")?);
    (dir.is_absolute() && dir.is_dir()).then_some(dir)
}

/// Writes the clean copies next to the originals (demo: in memory only) and checks them.
#[tauri::command]
pub(crate) async fn clean_run(
    state: State<'_, AppState>,
    payload: CleanRun,
) -> CmdResult<CleanList> {
    let lang = if payload.locale.starts_with("fr") {
        Lang::Fr
    } else {
        Lang::En
    };
    let mut s = session(&state);
    let mut done = 0usize;
    for item in s.items.iter_mut() {
        let wanted = payload
            .ids
            .as_ref()
            .is_none_or(|ids| ids.contains(&item.view.id));
        if !wanted || item.view.problem.is_some() || item.view.result.is_some() {
            continue;
        }
        let result = match &item.source {
            Source::Path(p) => match vestige_clean::clean(p, lang) {
                Ok(c) => CleanResult {
                    name: c.path.file_name().map(|n| n.to_string_lossy().into_owned()),
                    size: c.size,
                    after: c.after,
                    problem: None,
                },
                Err(problem) => failed(problem),
            },
            Source::Sample(bytes) => match vestige_clean::clean_bytes(bytes, lang)
                .and_then(|b| vestige_clean::inspect_bytes(&b).map(|r| (b.len(), r)))
            {
                Ok((size, r)) => CleanResult {
                    name: None,
                    size: size as u64,
                    after: r.findings,
                    problem: None,
                },
                Err(problem) => failed(problem),
            },
        };
        item.view.result = Some(result);
        done += 1;
    }
    tracing::info!(count = done, "clean: copies written");
    Ok(s.list())
}

fn failed(problem: CleanProblem) -> CleanResult {
    CleanResult {
        name: None,
        size: 0,
        after: Vec::new(),
        problem: Some(problem),
    }
}

#[tauri::command]
pub(crate) fn clean_remove(state: State<'_, AppState>, payload: CleanRef) -> CleanList {
    let mut s = session(&state);
    s.items.retain(|i| i.view.id != payload.id);
    s.list()
}

#[tauri::command]
pub(crate) fn clean_clear(state: State<'_, AppState>) -> CleanList {
    let mut s = session(&state);
    let (open, demo) = (s.open, s.demo);
    *s = CleanSession {
        open,
        ..CleanSession::default()
    };
    if demo {
        s.demo_samples();
    }
    s.list()
}

/// The session type, for `AppState`.
pub(crate) type Session = Mutex<CleanSession>;
