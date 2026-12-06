//! Commands of step 6: history, PDF export, "Delete all my data". Same rules as `commands.rs`:
//! thin wrappers, error codes only, nothing personal in a log line.

use tauri::{Manager, State};
use vestige_core::EmailAddress;
use vestige_core::history::{HISTORY_RETENTION_SECS, demo_history};
use vestige_core::plan::build_plan;
use vestige_i18n::{I18n, Locale};
use vestige_ipc::{
    AllowedHost, AppStatus, DeleteAll, ExportPdf, ExportedPdf, HistoryDelete, HistoryItem,
    HistoryView, IpcError, LedgerView,
};
use vestige_providers::cache::RefKind;
use vestige_providers::ledger::LOOKUP_ENDPOINTS;
use vestige_report::ReportOptions;
use vestige_storage::SettingKey;

use crate::clock::today_utc;
use crate::commands::{flag, latest_result, status, storage_err, with_db};
use crate::export::write_report;
use crate::results;
use crate::state::AppState;

type CmdResult<T> = Result<T, IpcError>;

/// History entries are kept this many months.
const RETENTION_MONTHS: u32 = (HISTORY_RETENTION_SECS / (365 * 24 * 60 * 60 / 12)) as u32;

/// Past results, oldest first (the fake demo history in demo mode).
#[tauri::command]
pub(crate) fn get_history(state: State<'_, AppState>) -> CmdResult<HistoryView> {
    with_db(&state, |db| {
        if flag(db, SettingKey::DemoMode) {
            let entries = demo_history()
                .into_iter()
                .enumerate()
                .map(|(i, entry)| HistoryItem {
                    id: i64::try_from(i).unwrap_or(0),
                    entry,
                })
                .collect();
            return Ok(HistoryView {
                entries,
                demo: true,
                retention_months: RETENTION_MONTHS,
            });
        }
        Ok(HistoryView {
            entries: results::history(db)?,
            demo: false,
            retention_months: RETENTION_MONTHS,
        })
    })
}

/// Deletes one history entry. The latest full result is not touched.
#[tauri::command]
pub(crate) fn delete_history_entry(
    state: State<'_, AppState>,
    payload: HistoryDelete,
) -> CmdResult<HistoryView> {
    with_db(&state, |db| {
        if !flag(db, SettingKey::DemoMode) {
            db.delete_history_entry(payload.id).map_err(storage_err)?;
        }
        Ok(())
    })?;
    get_history(state)
}

/// Deletes the whole history. The latest full result is not touched.
#[tauri::command]
pub(crate) fn clear_history(state: State<'_, AppState>) -> CmdResult<HistoryView> {
    tracing::info!("history cleared");
    with_db(&state, |db| {
        if !flag(db, SettingKey::DemoMode) {
            db.clear_history().map_err(storage_err)?;
        }
        Ok(())
    })?;
    get_history(state)
}

/// The Downloads folder, except on a throwaway data folder: there exports stay in the sample
/// folder (`VESTIGE_DIALOG_DIR`) or the throwaway folder itself, never in the owner's folders.
fn export_dir(app: &tauri::AppHandle, state: &AppState) -> CmdResult<std::path::PathBuf> {
    if state.mode == crate::datadir::DataMode::Throwaway {
        return Ok(crate::commands_clean::dialog_dir(state.mode)
            .unwrap_or_else(|| state.dir().to_path_buf()));
    }
    app.path().download_dir().map_err(|err| {
        tracing::error!(error = %err, "no Downloads folder");
        IpcError::ExportFailed
    })
}

/// Writes the latest result as a PDF in the Downloads folder and returns its path. Built on
/// this computer, no network. Email addresses are masked unless `full_details` is set.
#[tauri::command]
pub(crate) fn export_pdf(
    app: tauri::AppHandle,
    state: State<'_, AppState>,
    payload: ExportPdf,
) -> CmdResult<ExportedPdf> {
    let dir = export_dir(&app, &state)?;
    export_to(&state, &payload, &dir)
}

/// Facts of the saved phone numbers for an export (none for a demo export).
fn export_phones(
    state: &State<'_, AppState>,
    demo: bool,
) -> CmdResult<Vec<vestige_core::phone::PhoneFacts>> {
    if demo {
        return Ok(Vec::new());
    }
    Ok(with_db(state, vestige_session::profile::phone_results)?
        .into_iter()
        .map(|r| r.facts)
        .collect())
}

/// Builds the report and writes it in `dir`.
pub(crate) fn export_to(
    state: &State<'_, AppState>,
    payload: &ExportPdf,
    dir: &std::path::Path,
) -> CmdResult<ExportedPdf> {
    let locale = Locale::from_tag(&payload.locale).ok_or(IpcError::Internal)?;
    let scan = latest_result(state, false)?.ok_or(IpcError::NoResults)?;
    let plan = build_plan(&scan, &state.cards);

    let mut options = ReportOptions {
        full_details: payload.full_details,
        full_emails: Vec::new(),
        phones: export_phones(state, scan.demo)?,
    };
    if payload.full_details && !scan.demo {
        let keyer = state.keyer()?;
        let stored = with_db(state, |db| db.emails().map_err(storage_err))?;
        options.full_emails = stored
            .iter()
            .filter_map(|e| EmailAddress::parse(e).ok())
            .map(|e| {
                (
                    keyer.subject_ref(RefKind::Email, e.expose()),
                    e.expose().to_owned(),
                )
            })
            .collect();
    }

    let i18n = I18n::new(locale).map_err(|_| IpcError::Internal)?;
    let blocks = vestige_report::build(&scan, &plan.steps, &i18n, &options);
    let title = i18n.text("pdf-title", None);
    let pdf = vestige_report::render(&blocks, &title, locale.tag()).map_err(|err| {
        tracing::error!(error = %err, "the report could not be rendered");
        IpcError::ExportFailed
    })?;

    // The full path contains the Windows user name: it is never logged, and the window only
    // gets the file's name (it knows the folder is Downloads).
    let path = write_report(dir, &today_utc(), &pdf).map_err(|err| {
        tracing::error!(error = %err.kind(), "the report could not be written");
        IpcError::ExportFailed
    })?;
    tracing::info!(
        bytes = pdf.len(),
        full_details = payload.full_details,
        "report exported"
    );
    Ok(ExportedPdf {
        file_name: path
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_default(),
    })
}

/// Writes the latest result as JSON (`vestige-export`, schema version 1) in the Downloads
/// folder and returns the file's name. Email addresses and usernames are always masked; profile
/// addresses only with `full_details`. Built on this computer, no network.
#[tauri::command]
pub(crate) fn export_json(
    app: tauri::AppHandle,
    state: State<'_, AppState>,
    payload: vestige_ipc::ExportJson,
) -> CmdResult<ExportedPdf> {
    let dir = export_dir(&app, &state)?;
    export_json_to(&state, payload, &dir)
}

/// Builds the JSON export and writes it in `dir`.
pub(crate) fn export_json_to(
    state: &State<'_, AppState>,
    payload: vestige_ipc::ExportJson,
    dir: &std::path::Path,
) -> CmdResult<ExportedPdf> {
    let scan = latest_result(state, false)?.ok_or(IpcError::NoResults)?;
    let plan = build_plan(&scan, &state.cards);
    let resolved = if scan.demo {
        state
            .demo_resolved
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .clone()
    } else {
        with_db(state, |db| db.resolved_steps().map_err(storage_err))?
            .into_iter()
            .collect()
    };
    let options = vestige_report::json::JsonOptions {
        full_details: payload.full_details,
        resolved,
        app_version: env!("CARGO_PKG_VERSION").to_owned(),
        exported_on: Some(crate::clock::today()),
        phones: export_phones(state, scan.demo)?,
    };
    let text = vestige_report::json::export_text(&scan, &plan.steps, &options);
    let path =
        crate::export::write_new(dir, "Vestige-export", &today_utc(), "json", text.as_bytes())
            .map_err(|err| {
                tracing::error!(error = %err.kind(), "the JSON export could not be written");
                IpcError::ExportFailed
            })?;
    tracing::info!(
        bytes = text.len(),
        full_details = payload.full_details,
        "JSON exported"
    );
    Ok(ExportedPdf {
        file_name: path
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_default(),
    })
}

/// "Delete all my data". Requires the confirmation box. Afterwards the app is as on first
/// start: the returned status sends the UI back to the first-run screens.
#[tauri::command]
pub(crate) fn delete_all_data(
    state: State<'_, AppState>,
    payload: DeleteAll,
) -> CmdResult<AppStatus> {
    if !payload.confirmed {
        return Err(IpcError::Internal);
    }
    state.delete_all()?;
    Ok(status(&state))
}

/// The network ledger: the requests Vestige sent this session and the hosts it can contact.
/// Read from memory and from the clients' own allowlists; makes no request.
#[tauri::command]
pub(crate) fn get_ledger(state: State<'_, AppState>) -> LedgerView {
    let (entries, dropped) = state.ledger.snapshot();
    let lookup_hosts = state
        .client
        .as_ref()
        .map(|client| client.egress().entries().0)
        .unwrap_or_default()
        .into_iter()
        .map(|host| AllowedHost {
            purpose: LOOKUP_ENDPOINTS
                .iter()
                .find(|(known, _)| *known == host)
                .map(|(_, purpose)| *purpose),
            host,
        })
        .collect();
    // The default list's hosts, then what the whole list adds: the `<username>.` sites.
    let (username_hosts, _) = state
        .sites
        .as_ref()
        .map(|list| list.egress().entries())
        .unwrap_or_default();
    let username_host_patterns = state
        .sites_all
        .as_ref()
        .map(|list| list.egress().entries().1)
        .unwrap_or_default()
        .into_iter()
        .map(|parent| format!("*.{parent}"))
        .collect();
    let host_sites_on =
        with_db(&state, |db| Ok(flag(db, SettingKey::UsernameHostSites))).unwrap_or(false);
    LedgerView {
        entries,
        dropped,
        lookup_hosts,
        username_hosts,
        username_host_patterns,
        host_sites_on,
    }
}

/// Empties the ledger (it is also emptied when Vestige closes and by "Delete all my data").
#[tauri::command]
pub(crate) fn clear_ledger(state: State<'_, AppState>) -> LedgerView {
    state.ledger.clear();
    get_ledger(state)
}

/// The top-bar trust indicator: how many requests Vestige itself sent this session (from the
/// Network ledger; a number only, nothing sent or saved).
#[tauri::command]
pub(crate) fn ledger_count(state: State<'_, AppState>) -> u64 {
    state.ledger.count()
}
