//! Copying a generated password to the clipboard, and clearing it again. One interface, one
//! implementation per system; the app decides when to clear (after the same delay everywhere).
//!
//! Both systems:
//! - the copy is marked as sensitive, so clipboard history tools keep it out (where they honour
//!   the mark; the page says other tools may ignore it);
//! - clearing touches the clipboard only while it still holds Vestige's copy, never something
//!   the user copied afterwards, and never reads what another program copied.
//!
//! **Windows**: WinRT clipboard (safe calls, no `unsafe`). The copy asks Windows to keep it out
//! of clipboard history (Win+V) and cloud sync, and carries a private marker format; clearing
//! checks for the marker (the list of formats only). Not flushed: if Vestige closes, Windows
//! drops the copy. WinRT clipboard calls must run on the main thread.
//!
//! **Linux** (X11 and Wayland, through `arboard`): the copy carries the
//! `x-kde-passwordManagerHint = secret` type that KDE's Klipper and other clipboard managers use
//! to skip passwords. On X11 (also GNOME on Wayland, through XWayland) Vestige serves the copy
//! itself; clearing lets go of the clipboard, and arboard does that only if Vestige still owns
//! it, so a later copy by another program stays. On Wayland compositors with the data-control
//! protocol (KDE, wlroots), clearing first lists the types on offer (no content is read) and
//! clears only if they are text with the password hint: a password copied afterwards by another
//! password manager carries the same types and would be cleared too (documented trade-off).
//! Either way the copy disappears when Vestige closes.

/// Where copies go. The app uses [`system`]; tests use their own fake.
pub trait Clipboard: Send + Sync {
    /// Puts `text` on the clipboard as Vestige's copy, marked as sensitive.
    fn copy(&self, text: &str) -> Result<(), ClipboardError>;
    /// Empties the clipboard if it still holds Vestige's copy. `true` if it did (or, on X11,
    /// if Vestige let go of a copy it still held).
    fn clear_if_ours(&self) -> Result<bool, ClipboardError>;
}

/// The clipboard could not be used (no clipboard service, another program holds it). Carries
/// no clipboard content.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ClipboardError;

/// The operating system's clipboard.
#[must_use]
pub fn system() -> std::sync::Arc<dyn Clipboard> {
    std::sync::Arc::new(SystemClipboard)
}

struct SystemClipboard;

#[cfg(windows)]
mod platform {
    use windows::ApplicationModel::DataTransfer::{
        Clipboard, ClipboardContentOptions, DataPackage, DataPackageOperation,
    };
    use windows::Foundation::PropertyValue;
    use windows::core::HSTRING;

    use super::ClipboardError;

    /// Private clipboard format that marks Vestige's own copy.
    const MARK: &str = "Vestige.GeneratedPassword";

    fn fail(_: windows::core::Error) -> ClipboardError {
        ClipboardError
    }

    pub(super) fn copy(text: &str) -> Result<(), ClipboardError> {
        let package = DataPackage::new().map_err(fail)?;
        package
            .SetRequestedOperation(DataPackageOperation::Copy)
            .map_err(fail)?;
        package.SetText(&HSTRING::from(text)).map_err(fail)?;
        let mark = PropertyValue::CreateBoolean(true).map_err(fail)?;
        package.SetData(&HSTRING::from(MARK), &mark).map_err(fail)?;
        let options = ClipboardContentOptions::new().map_err(fail)?;
        options.SetIsAllowedInHistory(false).map_err(fail)?;
        options.SetIsRoamable(false).map_err(fail)?;
        if Clipboard::SetContentWithOptions(&package, &options).map_err(fail)? {
            Ok(())
        } else {
            Err(ClipboardError)
        }
    }

    pub(super) fn clear_if_ours() -> Result<bool, ClipboardError> {
        let view = Clipboard::GetContent().map_err(fail)?;
        if view.Contains(&HSTRING::from(MARK)).map_err(fail)? {
            Clipboard::Clear().map_err(fail)?;
            Ok(true)
        } else {
            Ok(false)
        }
    }
}

#[cfg(target_os = "linux")]
mod platform {
    use std::sync::{Mutex, PoisonError};

    use arboard::SetExtLinux as _;
    use wl_clipboard_rs::{copy, paste};

    use super::ClipboardError;

    /// The type clipboard managers read to skip passwords (set by `exclude_from_history`).
    const PASSWORD_HINT: &str = "x-kde-passwordManagerHint";

    /// The clipboard handle that serves Vestige's copy. Held until the copy is cleared or
    /// Vestige closes; dropping it lets go of the copy (only if it is still Vestige's).
    static HELD: Mutex<Option<arboard::Clipboard>> = Mutex::new(None);

    fn held() -> std::sync::MutexGuard<'static, Option<arboard::Clipboard>> {
        HELD.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub(super) fn copy(text: &str) -> Result<(), ClipboardError> {
        let mut clipboard = arboard::Clipboard::new().map_err(|_| ClipboardError)?;
        clipboard
            .set()
            .exclude_from_history()
            .text(text.to_owned())
            .map_err(|_| ClipboardError)?;
        // The new handle serves the new copy; the old one (if any) is dropped after it.
        *held() = Some(clipboard);
        Ok(())
    }

    /// Text types a clipboard can offer for plain text.
    fn is_text(mime: &str) -> bool {
        mime.starts_with("text/plain") || matches!(mime, "UTF8_STRING" | "STRING" | "TEXT")
    }

    pub(super) fn clear_if_ours() -> Result<bool, ClipboardError> {
        let handle = held().take();
        if handle.is_none() {
            return Ok(false);
        }
        if std::env::var_os("WAYLAND_DISPLAY").is_some() {
            // Wayland data-control: the list of types only, never the content.
            match paste::get_mime_types(paste::ClipboardType::Regular, paste::Seat::Unspecified) {
                Ok(types) => {
                    let ours = types.contains(PASSWORD_HINT) && types.iter().any(|t| is_text(t));
                    if ours {
                        copy::clear(copy::ClipboardType::Regular, copy::Seat::All)
                            .map_err(|_| ClipboardError)?;
                    }
                    drop(handle);
                    return Ok(ours);
                }
                Err(paste::Error::ClipboardEmpty | paste::Error::NoMimeType) => {
                    drop(handle);
                    return Ok(false);
                }
                // No data-control protocol: arboard used X11 (XWayland); see below.
                Err(_) => {}
            }
        }
        // X11: dropping the only handle of a copy marked as a password makes arboard let go of
        // the clipboard, and it does so only while Vestige still owns it.
        drop(handle);
        Ok(true)
    }
}

#[cfg(not(any(windows, target_os = "linux")))]
mod platform {
    use super::ClipboardError;

    // macOS comes with that port.
    pub(super) fn copy(_: &str) -> Result<(), ClipboardError> {
        Err(ClipboardError)
    }

    pub(super) fn clear_if_ours() -> Result<bool, ClipboardError> {
        Ok(false)
    }
}

impl Clipboard for SystemClipboard {
    fn copy(&self, text: &str) -> Result<(), ClipboardError> {
        platform::copy(text)
    }

    fn clear_if_ours(&self) -> Result<bool, ClipboardError> {
        platform::clear_if_ours()
    }
}
