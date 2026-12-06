//! My connections: one command that takes a live snapshot and returns what the page shows.
//!
//! Nothing here is saved, logged or sent anywhere: the snapshot goes to the window and is
//! dropped. No reverse DNS, no lookup. Demo mode returns made-up data and never reads the real
//! table.

use std::sync::Arc;

use tauri::State;
use vestige_core::connections::{
    ConnectionsReport, Encryption, Protection, WifiStatus, analyze_with, demo_place, demo_snapshot,
};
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
        return Ok(analyze_with(
            &demo_snapshot(os, now),
            &list,
            true,
            &demo_place,
        ));
    }
    let source = state.connections.clone();
    let geo = state.geo.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let snapshot = source(now).map_err(|_| IpcError::Connections)?;
        // Offline lookups in the bundled database, loaded on the first look (never at start);
        // internet addresses only.
        let geo = geo.get_or_init(|| vestige_connections::geo::Geo::bundled().map(Arc::new).ok());
        let locate = |ip| geo.as_ref().and_then(|g| g.locate(ip));
        Ok(analyze_with(&snapshot, &list, false, &locate))
    })
    .await
    .map_err(|_| IpcError::Internal)?
}

/// The firewall's settings, read-only (`docs/design/traffic.md`, section 12). Nothing saved,
/// sent or logged; Vestige never changes a rule.
#[tauri::command]
pub(crate) async fn firewall_status(
    state: State<'_, AppState>,
) -> CmdResult<vestige_core::firewall::FirewallReport> {
    tracing::info!("firewall_status");
    let os = vestige_connections::current_os().ok_or(IpcError::Connections)?;
    let demo = with_db(&state, |db| Ok(flag(db, SettingKey::DemoMode))).unwrap_or(false);
    if demo {
        return Ok(vestige_core::firewall::demo_report(os));
    }
    let read = state.firewall.clone();
    tauri::async_runtime::spawn_blocking(move || read())
        .await
        .map_err(|_| IpcError::Internal)?
        .ok_or(IpcError::Connections)
}

/// The minimal Wi-Fi card: protection, encryption, signal bars. Never the network name.
#[tauri::command]
pub(crate) async fn wifi_status(state: State<'_, AppState>) -> CmdResult<WifiStatus> {
    tracing::info!("wifi_status");
    let demo = with_db(&state, |db| Ok(flag(db, SettingKey::DemoMode))).unwrap_or(false);
    if demo {
        return Ok(WifiStatus::Connected {
            protection: Some(Protection::Wpa2Personal),
            encryption: Some(Encryption::Ccmp),
            bars: Some(4),
            internet_elsewhere: false,
        });
    }
    let read = state.wifi.clone();
    tauri::async_runtime::spawn_blocking(move || read())
        .await
        .map_err(|_| IpcError::Internal)
}
