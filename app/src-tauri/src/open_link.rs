//! Opening a best-practices link in the user's default browser, after a click.
//!
//! The window never sends a URL: it sends an entry id, and the link comes from the bundled,
//! validated data file. Before anything starts, the link is checked again
//! (`vestige_core::practices::is_safe_link`: `https://`, no user name, no tracking parameter,
//! URL characters only) and passed as **one argument** to the system's own opener, never
//! through a shell:
//! - Windows: `%SystemRoot%\explorer.exe <url>` (the default browser opens it);
//! - Linux: `xdg-open <url>`.
//!
//! Vestige itself makes no connection here; the browser does, under its own settings. This is
//! the only place in Vestige's code that starts another program (guarded by a test).

use std::process::{Command, Stdio};

/// The link could not be handed to the browser.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct OpenError;

/// Hands `url` to the default browser. Refuses anything that is not a safe link.
pub(crate) fn open_in_browser(url: &str) -> Result<(), OpenError> {
    if !vestige_core::practices::is_safe_link(url) {
        return Err(OpenError);
    }
    let mut command = opener();
    command
        .arg(url)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    command.spawn().map(|_| ()).map_err(|_| OpenError)
}

#[cfg(windows)]
fn opener() -> Command {
    // Full path, so no other `explorer.exe` on the search path is started.
    let root = std::env::var_os("SystemRoot").unwrap_or_else(|| r"C:\Windows".into());
    Command::new(std::path::Path::new(&root).join("explorer.exe"))
}

#[cfg(not(windows))]
fn opener() -> Command {
    let path = std::path::Path::new("/usr/bin/xdg-open");
    if path.exists() {
        Command::new(path)
    } else {
        Command::new("xdg-open")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unsafe_links_are_refused_before_anything_starts() {
        for url in [
            "http://example.com/",
            "file:///C:/Windows/System32/cmd.exe",
            "https://example.com/ & calc",
            "https://example.com/?utm_source=x",
            concat!("https://", "user@example.com/"),
            "",
        ] {
            assert_eq!(open_in_browser(url), Err(OpenError), "{url}");
        }
    }
}
