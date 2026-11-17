//! Copying a generated password to the clipboard, and clearing it again.
//!
//! Windows: the WinRT clipboard API through the `windows` crate (safe calls, no `unsafe`, no
//! Tauri plugin). Each copy:
//! - asks Windows to keep it out of clipboard history (Win+V) and out of cloud clipboard sync
//!   (`ClipboardContentOptions`: `IsAllowedInHistory = false`, `IsRoamable = false`). Other
//!   clipboard tools may ignore that request; the page says so.
//! - carries a private marker format, so Vestige clears the clipboard only while it still holds
//!   Vestige's copy, never something the user copied afterwards.
//! - is not flushed: if Vestige closes, Windows drops the copy with it. Vestige also clears it
//!   on exit.
//!
//! WinRT clipboard calls must run on the main (UI) thread.

/// Where copies go. The app uses [`system`]; flow tests use a fake.
pub(crate) trait Clipboard: Send + Sync {
    /// Puts `text` on the clipboard as Vestige's copy.
    fn copy(&self, text: &str) -> Result<(), ClipboardError>;
    /// Empties the clipboard if it still holds Vestige's copy. `true` if it did.
    fn clear_if_ours(&self) -> Result<bool, ClipboardError>;
}

/// The clipboard could not be used. Carries no clipboard content.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct ClipboardError;

/// The operating system's clipboard.
pub(crate) fn system() -> std::sync::Arc<dyn Clipboard> {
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

#[cfg(not(windows))]
mod platform {
    use super::ClipboardError;

    // macOS and Linux clipboards come with those ports.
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

/// A stand-in for tests: remembers what was copied, in memory.
#[cfg(test)]
#[derive(Default)]
pub(crate) struct FakeClipboard {
    pub(crate) content: std::sync::Mutex<Option<String>>,
}

#[cfg(test)]
impl Clipboard for FakeClipboard {
    fn copy(&self, text: &str) -> Result<(), ClipboardError> {
        *self.content.lock().map_err(|_| ClipboardError)? = Some(text.to_owned());
        Ok(())
    }

    fn clear_if_ours(&self) -> Result<bool, ClipboardError> {
        Ok(self
            .content
            .lock()
            .map_err(|_| ClipboardError)?
            .take()
            .is_some())
    }
}
