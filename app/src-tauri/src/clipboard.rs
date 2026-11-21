//! Copying a generated password to the clipboard, and clearing it again: see
//! `vestige_clipboard` (Windows and Linux, one interface).

#[cfg(test)]
use vestige_clipboard::ClipboardError;
pub(crate) use vestige_clipboard::{Clipboard, system};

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
