//! Vestige desktop app: the Tauri 2 shell. A thin layer over the Vestige crates; no business
//! logic lives here.

mod clipboard;
mod clock;
mod commands;
mod commands_clean;
mod commands_connections;
mod commands_data;
mod commands_generator;
mod commands_phone;
mod commands_practices;
mod commands_traffic;
mod datadir;
mod export;
#[cfg(test)]
mod flow_tests;
mod open_link;
mod results;
mod state;
mod window;

use tauri::{Manager, RunEvent};
use tracing::Level;
use tracing_subscriber::filter::Targets;
use tracing_subscriber::layer::SubscriberExt;
use tracing_subscriber::util::SubscriberInitExt;

/// Log level: DEBUG in development builds, WARN in releases. `VESTIGE_LOG=debug|info|warn`
/// overrides it (for troubleshooting). Logs never contain personal data either way.
fn log_level() -> Level {
    match std::env::var("VESTIGE_LOG").ok().as_deref() {
        Some("debug") => Level::DEBUG,
        Some("info") => Level::INFO,
        Some("warn") => Level::WARN,
        _ if cfg!(debug_assertions) => Level::DEBUG,
        _ => Level::WARN,
    }
}

/// Starts the app.
pub fn run() {
    let level = log_level();
    tracing_subscriber::registry()
        .with(tracing_subscriber::fmt::layer().with_target(false))
        .with(
            Targets::new()
                .with_target("vestige_app", level)
                .with_target("vestige_storage", level)
                .with_target("vestige_providers", level)
                .with_default(Level::WARN),
        )
        .init();

    let result = tauri::Builder::default()
        // "Choose files" on Clean a file: opened from Rust only; the window has no permission.
        .plugin(tauri_plugin_dialog::init())
        // Files dropped on the window reach Rust as paths; only Clean a file uses them.
        .on_window_event(|window, event| {
            if let tauri::WindowEvent::DragDrop(tauri::DragDropEvent::Drop { paths, .. }) = event {
                // Reading big files takes time: never on the window's thread.
                let app = window.app_handle().clone();
                let paths = paths.clone();
                std::thread::spawn(move || {
                    if let Some(state) = app.try_state::<state::AppState>() {
                        commands_clean::dropped(&state, paths);
                    }
                });
            }
        })
        .setup(|app| {
            // Local (not roaming) app data: the database never follows a roaming profile.
            // Development builds and throwaway runs never get the real folder (see `datadir`).
            let real = app.path().app_local_data_dir()?;
            let location = datadir::resolve(
                &real,
                std::env::var_os(datadir::DATA_DIR_ENV).as_deref(),
                cfg!(debug_assertions),
            )
            .and_then(|location| datadir::prepare(&location).map(|()| location))
            .inspect_err(|err| tracing::error!(error = %err, "data folder refused"))?;
            tracing::info!(mode = ?location.mode, "data folder ready");
            // The marker left by "Delete all my data" (the WebView2 folder itself is deleted
            // at every start by `prepare`, before the window and WebView2 exist).
            if let Err(err) = vestige_storage::finish_webview_cleanup(&location.dir) {
                tracing::warn!(error = %err, "WebView2 data not deleted yet; will retry");
            }
            let dir = location.dir.clone();
            app.manage(state::AppState::open(location));
            window::build(app, &dir)?;
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::app_status,
            commands::accept_consent,
            commands::finish_walkthrough,
            commands::set_theme,
            commands::set_display_mode,
            commands::set_bigger_text,
            commands::set_computer_read_on_open,
            commands::set_locale,
            commands::reset_storage,
            commands::get_profile,
            commands::add_email,
            commands::remove_email,
            commands::add_username,
            commands::remove_username,
            commands::run_scan,
            commands::latest_scan,
            commands::set_offline,
            commands::set_demo,
            commands::accept_username_notice,
            commands::check_usernames,
            commands::check_username_once,
            commands::username_once_result,
            commands::username_check_status,
            commands::cancel_username_check,
            commands::get_action_plan,
            commands::set_step_resolved,
            commands::profile_cards,
            commands_data::get_history,
            commands_data::delete_history_entry,
            commands_data::clear_history,
            commands_data::export_pdf,
            commands_data::export_json,
            commands_data::delete_all_data,
            commands_data::get_ledger,
            commands_data::ledger_count,
            commands_data::clear_ledger,
            commands::dismiss_webview_notice,
            commands::set_username_host_sites,
            commands_generator::generate_password,
            commands_generator::copy_password,
            commands_generator::check_password,
            commands_generator::add_password_step,
            commands_clean::clean_page,
            commands_clean::clean_list,
            commands_clean::clean_revision,
            commands_clean::clean_choose,
            commands_clean::clean_run,
            commands_clean::clean_remove,
            commands_clean::clean_clear,
            commands_phone::add_phone,
            commands_phone::remove_phone,
            commands_phone::check_phones,
            commands_phone::phone_results,
            commands_phone::phone_formats,
            commands_phone::check_phone_once,
            commands_phone::add_phone_step,
            commands_connections::connections_snapshot,
            commands_connections::firewall_status,
            commands_traffic::traffic_start,
            commands_traffic::traffic_stop,
            commands_traffic::traffic_status,
            commands_traffic::traffic_days,
            commands_traffic::set_traffic_keep_days,
            commands_traffic::set_traffic_remember,
            commands_traffic::capture_library,
            commands_traffic::set_traffic_capture,
            commands_connections::wifi_status,
            commands_practices::best_practices,
            commands_practices::open_practice_link,
        ])
        .build(tauri::generate_context!());

    match result {
        Ok(app) => app.run(|handle, event| {
            if matches!(event, RunEvent::Exit) {
                // Closing while watching keeps the day's summary (opt-in), like Stop.
                if let Some(state) = handle.try_state::<state::AppState>() {
                    commands_traffic::stop_and_keep(&state);
                }
                clear_clipboard_on_exit(handle);
                clear_webview_data_on_exit(handle);
            }
        }),
        Err(err) => {
            tracing::error!(error = %err, "Vestige could not start");
            std::process::exit(1);
        }
    }
}

/// A copied password does not outlive the app (runs on the main thread, as the clipboard needs).
fn clear_clipboard_on_exit(handle: &tauri::AppHandle) {
    if let Some(state) = handle.try_state::<state::AppState>()
        && state.clipboard.clear_if_ours().is_err()
    {
        tracing::warn!("clipboard could not be cleared at exit");
    }
}

/// On exit, deletes the WebView2 folder (browser profile, cache, crash dumps). WebView2's
/// processes take a moment to let go of it, so this tries for about two seconds; whatever is
/// left is deleted at the next start, before the window exists.
fn clear_webview_data_on_exit(handle: &tauri::AppHandle) {
    let Some(state) = handle.try_state::<state::AppState>() else {
        return;
    };
    for _ in 0..14 {
        if datadir::clear_webview_data(state.dir()).is_ok() {
            return;
        }
        std::thread::sleep(std::time::Duration::from_millis(150));
    }
    tracing::info!("WebView2 data still in use at exit; it is deleted at the next start");
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    /// The window is built in code (`window.rs`), with its locks: the config must not create
    /// an unlocked one by itself.
    #[test]
    fn the_window_is_only_created_by_the_hardened_builder() {
        let config: serde_json::Value =
            serde_json::from_str(include_str!("../tauri.conf.json")).unwrap();
        let windows = config["app"]["windows"].as_array().unwrap();
        assert_eq!(windows.len(), 1);
        assert_eq!(windows[0]["create"].as_bool(), Some(false));
        assert_eq!(
            config["app"]["security"]["freezePrototype"].as_bool(),
            Some(true)
        );
    }

    /// Least privilege: the window may call Vestige's own commands and nothing of Tauri's.
    #[test]
    fn the_window_has_no_tauri_permissions_and_no_remote_access() {
        let capability: serde_json::Value =
            serde_json::from_str(include_str!("../capabilities/default.json")).unwrap();
        assert_eq!(capability["permissions"].as_array().map(Vec::len), Some(0));
        assert!(capability.get("remote").is_none());
    }

    /// `additionalBrowserArgs` replaces Tauri's own WebView2 flags, so the config must repeat
    /// them, and keep the flags that stop WebView2's background calls to Microsoft
    /// (see docs/threat-model.md).
    #[test]
    fn webview_flags_keep_tauri_defaults_and_block_background_calls() {
        let config: serde_json::Value =
            serde_json::from_str(include_str!("../tauri.conf.json")).unwrap();
        let args = config["app"]["windows"][0]["additionalBrowserArgs"]
            .as_str()
            .expect("additionalBrowserArgs is set");
        let flags: Vec<&str> = args.split_whitespace().collect();
        assert!(
            flags.contains(&"--disable-features=msWebOOUI,msPdfOOUI,msSmartScreenProtection"),
            "Tauri's default disable-features list must stay: {args}"
        );
        assert_eq!(
            flags
                .iter()
                .filter(|f| f.starts_with("--disable-features="))
                .count(),
            1,
            "only the last --disable-features flag counts: merge them into one"
        );
        for flag in [
            "--disable-background-networking",
            "--disable-component-update",
            "--disable-domain-reliability",
            "--no-proxy-server",
            "--no-pings",
            "--disable-sync",
            "--disable-crash-reporter",
            "--metrics-recording-only",
        ] {
            assert!(flags.contains(&flag), "missing {flag}: {args}");
        }
    }
}
