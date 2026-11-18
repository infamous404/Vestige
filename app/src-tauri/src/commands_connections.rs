//! My connections: one command that takes a live snapshot and returns what the page shows.
//!
//! Nothing here is saved, logged or sent anywhere: the snapshot goes to the window and is
//! dropped. No reverse DNS, no lookup. Demo mode returns made-up data and never reads the real
//! table.

use tauri::State;
use vestige_core::connections::{ConnectionsReport, analyze, demo_snapshot};
use vestige_ipc::IpcError;
use vestige_storage::SettingKey;

use crate::commands::{flag, now_unix_u64, with_db};
use crate::state::AppState;

type CmdResult<T> = Result<T, IpcError>;

#[tauri::command]
pub(crate) async fn connections_snapshot(
    state: State<'_, AppState>,
) -> CmdResult<ConnectionsReport> {
    tracing::info!("connections_snapshot");
    let os = vestige_connections::current_os().ok_or(IpcError::Connections)?;
    let now = now_unix_u64();
    let demo = with_db(&state, |db| Ok(flag(db, SettingKey::DemoMode))).unwrap_or(false);
    let list = state.known_programs.clone();
    if demo {
        return Ok(analyze(&demo_snapshot(os, now), &list, true));
    }
    let source = state.connections.clone();
    let snapshot = tauri::async_runtime::spawn_blocking(move || source(now))
        .await
        .map_err(|_| IpcError::Internal)?
        .map_err(|_| IpcError::Connections)?;
    Ok(analyze(&snapshot, &list, false))
}
