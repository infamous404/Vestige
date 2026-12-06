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
#[derive(Debug, Clone)]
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
    /// A clean run is going on (a second one waits for nothing and changes nothing).
    cleaning: bool,
    /// Goes up with every change, so the page fetches the list only when it changed.
    revision: u64,
}

/// Reads a file. Called without the page's lock: a big file takes time, and the page keeps
/// asking for the list meanwhile.
/// A panic inside a parser (a hostile file) becomes "unreadable" for that file only, so the
/// page and its busy flag never stay stuck.
fn guarded<T>(work: impl FnOnce() -> Result<T, CleanProblem>) -> Result<T, CleanProblem> {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(work))
        .unwrap_or(Err(CleanProblem::Unreadable))
}

fn read(source: &Source) -> Result<vestige_clean::Report, CleanProblem> {
    guarded(|| match source {
        Source::Path(p) => vestige_clean::inspect(p),
        Source::Sample(b) => vestige_clean::inspect_bytes(b),
    })
}

impl CleanSession {
    /// Empties the list. Ids keep counting and a running clean stays known, so a run that
    /// started before never writes its result onto a file added after.
    fn reset(&mut self, open: bool) {
        *self = CleanSession {
            open,
            next_id: self.next_id,
            cleaning: self.cleaning,
            revision: self.revision + 1,
            ..CleanSession::default()
        };
    }

    fn full(&mut self) -> bool {
        if self.items.len() >= MAX_FILES {
            self.truncated = true;
        }
        self.truncated
    }

    fn push(
        &mut self,
        name: String,
        source: Source,
        read: Result<vestige_clean::Report, CleanProblem>,
    ) {
        if self.full() {
            return;
        }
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
        self.revision += 1;
    }

    fn list(&self) -> CleanList {
        CleanList {
            files: self.items.iter().map(|i| i.view.clone()).collect(),
            demo: self.demo,
            truncated: self.truncated,
            revision: self.revision,
        }
    }

    /// Demo mode: three built-in samples, made by Vestige with fake details.
    fn demo_samples(&mut self) {
        self.items.clear();
        self.revision += 1;
        self.demo = true;
        for (name, bytes) in [
            ("sample-photo.jpg", vestige_clean::samples::jpeg()),
            ("sample-report.docx", vestige_clean::samples::docx()),
            ("sample-report.pdf", vestige_clean::samples::pdf()),
        ] {
            let source = Source::Sample(bytes);
            let report = read(&source);
            self.push(name.to_owned(), source, report);
        }
    }
}

fn session(state: &AppState) -> std::sync::MutexGuard<'_, CleanSession> {
    state
        .clean
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

/// Adds files (a folder gives its top-level files), each read without the lock and listed as
/// soon as it is read. Stops when the page is closed or full.
fn add_paths(state: &AppState, paths: Vec<PathBuf>) {
    for path in paths {
        let files = if path.is_dir() {
            vestige_clean::folder_files(&path, MAX_FILES)
        } else {
            vec![path]
        };
        for file in files {
            {
                let mut s = session(state);
                if !s.open || s.full() {
                    return;
                }
            }
            let name = file
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_default();
            let source = Source::Path(file);
            let report = read(&source);
            let mut s = session(state);
            if !s.open {
                return;
            }
            s.push(name, source, report);
        }
    }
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
        s.reset(false);
    } else if demo {
        s.demo_samples();
    } else if s.demo {
        s.reset(true);
    }
    s.list()
}

/// The list's change counter (cheap to poll; the list itself can be large).
#[tauri::command]
pub(crate) fn clean_revision(state: State<'_, AppState>) -> u64 {
    session(&state).revision
}

#[tauri::command]
pub(crate) fn clean_list(state: State<'_, AppState>) -> CleanList {
    session(&state).list()
}

/// Files dropped on the window (the window event handler calls this on its own thread).
pub(crate) fn dropped(state: &AppState, paths: Vec<PathBuf>) {
    if demo(state) || !session(state).open {
        return;
    }
    let count = paths.len();
    tracing::info!(count, "clean: files dropped");
    add_paths(state, paths);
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
    add_paths(&state, paths);
    Ok(session(&state).list())
}

/// Testing rule (CLAUDE.md): automation opens the dialog in its throwaway sample folder,
/// never in the owner's folders. Ignored on real data.
pub(crate) fn dialog_dir(mode: crate::datadir::DataMode) -> Option<PathBuf> {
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
    // Which files, taken under the lock; the cleaning itself runs without it.
    let work: Vec<(u32, Source)> = {
        let mut s = session(&state);
        if s.cleaning {
            return Ok(s.list());
        }
        s.cleaning = true;
        s.items
            .iter()
            .filter(|i| {
                payload
                    .ids
                    .as_ref()
                    .is_none_or(|ids| ids.contains(&i.view.id))
                    && i.view.problem.is_none()
                    && i.view.result.is_none()
            })
            .map(|i| (i.view.id, i.source.clone()))
            .collect()
    };
    let mut done = 0usize;
    for (id, source) in work {
        let result = clean_one(&source, lang);
        let mut s = session(&state);
        if !s.open {
            break;
        }
        // The file may have been removed from the list meanwhile.
        if let Some(item) = s.items.iter_mut().find(|i| i.view.id == id) {
            item.view.result = Some(result);
            s.revision += 1;
            done += 1;
        }
    }
    tracing::info!(count = done, "clean: copies written");
    let mut s = session(&state);
    s.cleaning = false;
    Ok(s.list())
}

fn clean_one(source: &Source, lang: Lang) -> CleanResult {
    match source {
        Source::Path(p) => match guarded(|| vestige_clean::clean(p, lang)) {
            Ok(c) => CleanResult {
                name: c.path.file_name().map(|n| n.to_string_lossy().into_owned()),
                size: c.size,
                after: c.after,
                problem: None,
            },
            Err(problem) => failed(problem),
        },
        Source::Sample(bytes) => match guarded(|| {
            vestige_clean::clean_bytes(bytes, lang)
                .and_then(|b| vestige_clean::inspect_bytes(&b).map(|r| (b.len(), r)))
        }) {
            Ok((size, r)) => CleanResult {
                name: None,
                size: size as u64,
                after: r.findings,
                problem: None,
            },
            Err(problem) => failed(problem),
        },
    }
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
    s.revision += 1;
    s.list()
}

#[tauri::command]
pub(crate) fn clean_clear(state: State<'_, AppState>) -> CleanList {
    let mut s = session(&state);
    let (open, demo) = (s.open, s.demo);
    s.reset(open);
    if demo {
        s.demo_samples();
    }
    s.list()
}

/// The session type, for `AppState`.
pub(crate) type Session = Mutex<CleanSession>;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_parser_panic_is_unreadable_for_that_file_only() {
        let out: Result<(), _> = guarded(|| panic!("hostile file"));
        assert_eq!(out, Err(CleanProblem::Unreadable));
        assert_eq!(guarded(|| Ok(7)), Ok(7));
    }

    #[test]
    fn ids_keep_counting_after_the_list_is_emptied() {
        let mut s = CleanSession::default();
        s.push(
            "a".into(),
            Source::Sample(Vec::new()),
            Err(CleanProblem::Unreadable),
        );
        s.cleaning = true;
        s.reset(true);
        assert!(s.items.is_empty() && s.open && s.cleaning);
        s.push(
            "b".into(),
            Source::Sample(Vec::new()),
            Err(CleanProblem::Unreadable),
        );
        // A run started before the reset looks for id 1 and finds nothing.
        assert_eq!(s.items[0].view.id, 2);
        // Every change moves the counter the page polls.
        assert_eq!(s.list().revision, 3);
    }
}
