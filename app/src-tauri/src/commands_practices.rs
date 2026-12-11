//! Best-practices page: the entries, and opening one entry's link after a click.

use tauri::State;
use vestige_core::practices::Practice;
use vestige_ipc::{IpcError, OpenPracticeLink};

use crate::state::AppState;

type CmdResult<T> = Result<T, IpcError>;

/// Every entry of the bundled, validated data file.
#[tauri::command]
pub(crate) fn best_practices(state: State<'_, AppState>) -> Vec<Practice> {
    state.practices.as_ref().clone()
}

/// Opens the link of entry `id` (its French page when asked and available) in the default
/// browser. The window sends only the id; the link comes from the data file, or is the fixed
/// Npcap page of My computer's "Get more detail" card.
#[tauri::command]
pub(crate) fn open_practice_link(
    state: State<'_, AppState>,
    payload: OpenPracticeLink,
) -> CmdResult<()> {
    tracing::info!("open_practice_link");
    // My computer's "Get more detail" card: one fixed official page, never from the window.
    if payload.id == vestige_core::traffic::NPCAP_LINK_ID {
        return (state.open_link)(vestige_core::traffic::NPCAP_URL)
            .map_err(|()| IpcError::OpenLink);
    }
    let entry = state
        .practices
        .iter()
        .find(|p| p.id == payload.id)
        .ok_or(IpcError::Internal)?;
    let url = if payload.french {
        entry.url_fr.as_deref().unwrap_or(&entry.url)
    } else {
        &entry.url
    };
    (state.open_link)(url).map_err(|()| IpcError::OpenLink)
}
