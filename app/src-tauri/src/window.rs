//! Builds Vestige's only window, locked down. The window is treated as untrusted: it shows
//! what the backend gives it and can do nothing else.
//!
//! - Private (InPrivate) browser profile, in Vestige's own data folder (deleted at every start).
//! - Navigation only to the app's own pages; no new windows, no downloads, every permission
//!   request (camera, microphone, location, notifications, clipboard...) denied.
//! - No form autofill, no password saving, no browser extensions, no zoom shortcuts.
//! - Windows: WebView2 crash reports are not sent to Microsoft (custom crash reporting), and in
//!   release builds the browser shortcuts (reload, print, developer tools) are off.

use std::path::Path;

use tauri::webview::{NewWindowResponse, PermissionResponse};
use tauri::{App, Url, WebviewWindow, WebviewWindowBuilder};

/// Only the app's own pages: `tauri.localhost` (Windows), `tauri://localhost` (macOS, Linux),
/// and in development builds the Trunk dev server. Everything else is refused, links included.
pub(crate) fn navigation_allowed(url: &Url, dev_url: Option<&Url>) -> bool {
    let app_page = match url.scheme() {
        "http" | "https" => url.host_str() == Some("tauri.localhost") && url.port().is_none(),
        "tauri" => url.host_str() == Some("localhost"),
        _ => false,
    };
    let dev_page = dev_url.is_some_and(|dev| {
        url.scheme() == dev.scheme()
            && url.host_str() == dev.host_str()
            && url.port_or_known_default() == dev.port_or_known_default()
    });
    app_page || dev_page || url.as_str() == "about:blank"
}

pub(crate) fn build(app: &App, data_dir: &Path) -> tauri::Result<WebviewWindow> {
    let config = app
        .config()
        .app
        .windows
        .first()
        .cloned()
        .ok_or(tauri::Error::WindowNotFound)?;
    // WebView2 adds its own `EBWebView` folder (`vestige_storage::WEBVIEW_FOLDER`) inside the
    // folder it is given: giving it the data folder puts the profile in `<data>\EBWebView`,
    // which is what `datadir` deletes at start and at exit.
    let webview_dir = data_dir.to_path_buf();
    let dev_url = if cfg!(debug_assertions) {
        app.config().build.dev_url.clone()
    } else {
        None
    };

    #[allow(unused_mut)] // Changed on Windows only.
    let mut builder = WebviewWindowBuilder::from_config(app, &config)?
        .data_directory(webview_dir.clone())
        .incognito(true)
        .general_autofill_enabled(false)
        .zoom_hotkeys_enabled(false)
        .browser_extensions_enabled(false)
        .on_navigation(move |url| {
            let allowed = navigation_allowed(url, dev_url.as_ref());
            if !allowed {
                // Never the address itself: only that something was refused.
                tracing::warn!(scheme = url.scheme(), "navigation refused");
            }
            allowed
        })
        .on_new_window(|_, _| NewWindowResponse::Deny)
        .on_permission_request(|_, _| PermissionResponse::Deny)
        .on_download(|_, _| false);

    #[cfg(windows)]
    {
        // Our own environment replaces the one wry would create, so it gets the same browser
        // arguments and data folder. If it cannot be created, wry's is used (same arguments
        // and folder, but WebView2's default crash reporting).
        let args = config.additional_browser_args.clone().unwrap_or_default();
        match vestige_webview2::create_environment(&webview_dir, &args) {
            Ok(environment) => builder = builder.with_environment(environment),
            Err(err) => {
                tracing::warn!(error = %err, "custom WebView2 environment unavailable");
            }
        }
    }

    let window = builder.build()?;

    #[cfg(windows)]
    window.with_webview(|webview| {
        let lock_shortcuts = !cfg!(debug_assertions);
        if let Err(err) = vestige_webview2::harden_settings(&webview.controller(), lock_shortcuts) {
            tracing::warn!(error = %err, "WebView2 settings not applied");
        }
    })?;

    Ok(window)
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;

    fn url(s: &str) -> Url {
        Url::parse(s).unwrap()
    }

    #[test]
    fn only_the_apps_own_pages_can_be_opened() {
        for ok in [
            "http://tauri.localhost/",
            "http://tauri.localhost/index.html",
            "https://tauri.localhost/",
            "tauri://localhost/",
            "about:blank",
        ] {
            assert!(navigation_allowed(&url(ok), None), "{ok}");
        }
        for bad in [
            "https://example.com/",
            "http://tauri.localhost.example.com/",
            "http://tauri.localhost:8080/",
            "http://ipc.localhost/",
            "file:///C:/Windows/win.ini",
            "data:text/html,hello",
            "javascript:alert(1)",
            "ms-settings:privacy",
            "http://127.0.0.1:1420/",
        ] {
            assert!(!navigation_allowed(&url(bad), None), "{bad}");
        }
    }

    #[test]
    fn the_dev_server_is_allowed_only_when_given() {
        let dev = url("http://127.0.0.1:1420");
        assert!(navigation_allowed(
            &url("http://127.0.0.1:1420/"),
            Some(&dev)
        ));
        assert!(!navigation_allowed(
            &url("http://127.0.0.1:1421/"),
            Some(&dev)
        ));
        assert!(!navigation_allowed(
            &url("https://example.com/"),
            Some(&dev)
        ));
    }
}
