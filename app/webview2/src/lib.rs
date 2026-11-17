//! The WebView2 settings Vestige needs and Tauri 2 / wry do not expose.
//!
//! This is the **only** crate in the workspace that may contain `unsafe` code (every other
//! crate has `unsafe_code = "forbid"`; `xtask/tests/egress_guard.rs` checks it). WebView2 is a
//! COM API: each call is `unsafe` in Rust. The two functions below only pass owned strings and
//! booleans to it, on the thread that owns the window.
//!
//! - [`create_environment`]: a WebView2 environment with **custom crash reporting** on, which
//!   per Microsoft's documentation means crash data is not sent to Microsoft
//!   (`ICoreWebView2EnvironmentOptions3::IsCustomCrashReportingEnabled`), an explicit user data
//!   folder, the browser arguments, and extensions off.
//! - [`harden_settings`]: password autosave and autofill off; in release builds, browser
//!   shortcuts (reload, print, find, developer tools...) off.
//!
//! Empty on other platforms.

#![cfg(windows)]

use std::path::Path;
use std::sync::mpsc;

use webview2_com::Microsoft::Web::WebView2::Win32::{
    CreateCoreWebView2EnvironmentWithOptions, ICoreWebView2Controller, ICoreWebView2Environment,
    ICoreWebView2EnvironmentOptions, ICoreWebView2Settings3, ICoreWebView2Settings4,
};
use webview2_com::{
    CoreWebView2EnvironmentOptions, CreateCoreWebView2EnvironmentCompletedHandler, wait_with_pump,
};
use windows::Win32::System::Com::{COINIT_APARTMENTTHREADED, CoInitializeEx};
use windows_core::{HSTRING, Interface, PCWSTR};

/// A WebView2 call failed. Holds the system's error text only (no path, nothing personal).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Error(String);

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for Error {}

fn code(err: &windows_core::Error) -> Error {
    Error(format!("WebView2 error {:#010x}", err.code().0))
}

/// Creates the WebView2 environment for Vestige's window. Must run on the thread that owns
/// the window (it pumps that thread's message loop while WebView2 starts).
///
/// `browser_args` replaces wry's own arguments, so it must repeat wry's defaults (a test in
/// `vestige-app` checks that).
pub fn create_environment(
    user_data_dir: &Path,
    browser_args: &str,
) -> Result<ICoreWebView2Environment, Error> {
    // WebView2 is a COM API: COM must be started on this thread first (wry does the same
    // when it creates the environment itself; a second call on the same thread is harmless).
    // SAFETY: no pointers involved; the reserved argument is `None` as required.
    #[allow(unsafe_code)]
    let _already_initialised = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) };

    let options = CoreWebView2EnvironmentOptions::default();
    // SAFETY: the setters write plain values into `options`, which this thread owns and has
    // not shared yet.
    #[allow(unsafe_code)]
    unsafe {
        options.set_additional_browser_arguments(browser_args.to_owned());
        options.set_is_custom_crash_reporting_enabled(true);
        options.set_are_browser_extensions_enabled(false);
        options.set_allow_single_sign_on_using_os_primary_account(false);
    }

    let (tx, rx) = mpsc::channel();
    let handler = CreateCoreWebView2EnvironmentCompletedHandler::create(Box::new(
        move |error_code, environment| {
            let result =
                error_code.and_then(|()| environment.ok_or_else(windows_core::Error::empty));
            tx.send(result).map_err(|_| windows_core::Error::empty())
        },
    ));
    let folder = HSTRING::from(user_data_dir.as_os_str());
    // SAFETY: every argument is a valid, owned value that outlives the call: a null browser
    // folder (use the installed runtime), a NUL-terminated folder string, and COM objects
    // WebView2 takes its own references to.
    #[allow(unsafe_code)]
    unsafe {
        CreateCoreWebView2EnvironmentWithOptions(
            PCWSTR::null(),
            &folder,
            &ICoreWebView2EnvironmentOptions::from(options),
            &handler,
        )
    }
    .map_err(|err| code(&err))?;

    wait_with_pump(rx)
        .map_err(|_| Error("WebView2 did not answer".into()))?
        .map_err(|err| code(&err))
}

/// Applies Vestige's settings to the window's webview. Call it right after the window is
/// built, on the thread that owns it.
///
/// - Always: password autosave off, form autofill off.
/// - With `lock_shortcuts` (release builds): browser accelerator keys off (F5 / Ctrl+R reload,
///   Ctrl+P, Ctrl+F, F12...). Editing keys (copy, paste, select all) keep working.
pub fn harden_settings(
    controller: &ICoreWebView2Controller,
    lock_shortcuts: bool,
) -> Result<(), Error> {
    // SAFETY: `controller` is a live COM object owned by the window on this thread; the calls
    // only read interface pointers from it and set boolean settings.
    #[allow(unsafe_code)]
    let result = unsafe {
        (|| {
            let settings = controller.CoreWebView2()?.Settings()?;
            let autofill = settings.cast::<ICoreWebView2Settings4>()?;
            autofill.SetIsPasswordAutosaveEnabled(false)?;
            autofill.SetIsGeneralAutofillEnabled(false)?;
            if lock_shortcuts {
                settings
                    .cast::<ICoreWebView2Settings3>()?
                    .SetAreBrowserAcceleratorKeysEnabled(false)?;
            }
            Ok::<(), windows_core::Error>(())
        })()
    };
    result.map_err(|err| code(&err))
}
