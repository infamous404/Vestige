//! Writes an exported report to a folder (the user's Downloads folder) without ever replacing
//! an existing file.

use std::fs::OpenOptions;
use std::io::Write;
use std::path::{Path, PathBuf};

/// Writes `pdf` as `Vestige-report-<date>.pdf` in `dir`. If that name is taken, adds ` (2)`,
/// ` (3)`... An existing file is never overwritten.
pub(crate) fn write_report(dir: &Path, date: &str, pdf: &[u8]) -> std::io::Result<PathBuf> {
    write_new(dir, "Vestige-report", date, "pdf", pdf)
}

/// Writes `bytes` as `<stem>-<date>.<ext>` in `dir`, adding ` (2)`, ` (3)`... when the name is
/// taken. An existing file is never overwritten.
pub(crate) fn write_new(
    dir: &Path,
    stem: &str,
    date: &str,
    ext: &str,
    pdf: &[u8],
) -> std::io::Result<PathBuf> {
    std::fs::create_dir_all(dir)?;
    for n in 1..=999_u32 {
        let name = if n == 1 {
            format!("{stem}-{date}.{ext}")
        } else {
            format!("{stem}-{date} ({n}).{ext}")
        };
        let path = dir.join(name);
        match OpenOptions::new().write(true).create_new(true).open(&path) {
            Ok(mut file) => {
                // A disk that fills up must not leave half a report behind.
                if let Err(err) = file.write_all(pdf).and_then(|()| file.sync_all()) {
                    drop(file);
                    let _ = std::fs::remove_file(&path);
                    return Err(err);
                }
                return Ok(path);
            }
            Err(err) if err.kind() == std::io::ErrorKind::AlreadyExists => {}
            Err(err) => return Err(err),
        }
    }
    Err(std::io::Error::new(
        std::io::ErrorKind::AlreadyExists,
        "too many reports for this date",
    ))
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;

    #[test]
    fn never_overwrites_an_existing_report() {
        let dir = tempfile::tempdir().unwrap();
        let first = write_report(dir.path(), "2026-11-15", b"%PDF-one").unwrap();
        let second = write_report(dir.path(), "2026-11-15", b"%PDF-two").unwrap();
        assert_eq!(first.file_name().unwrap(), "Vestige-report-2026-11-15.pdf");
        assert_eq!(
            second.file_name().unwrap(),
            "Vestige-report-2026-11-15 (2).pdf"
        );
        assert_eq!(std::fs::read(&first).unwrap(), b"%PDF-one");
        assert_eq!(std::fs::read(&second).unwrap(), b"%PDF-two");
    }
}
