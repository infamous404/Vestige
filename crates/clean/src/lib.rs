//! Clean a file (`docs/design/metadata.md`): shows what a photo or document reveals, then writes
//! a new clean copy next to it, losslessly, and reads the copy again to prove it is clean.
//!
//! Everything is local: this crate has no network crate (guard test). Files are opened
//! read-only; the only write is the new copy, in the original's folder, through a temporary name.
//! Image data is never decoded or re-encoded: containers are copied part by part.

mod crc;
mod jpeg;
mod office;
mod pdf;
mod png;
pub mod samples;
mod tiff;
mod webp;
mod xmp;
mod zip;
mod zone;

use std::path::{Path, PathBuf};

pub use vestige_core::clean::{Action, CleanProblem, Finding, Format, Group};
use vestige_core::clean::{display_value, is_clean};

/// Longest value shown for one field.
pub(crate) const MAX_VALUE: usize = 500;
/// Most findings listed for one file (the rest are summed up in one line).
const MAX_FINDINGS: usize = 2000;
/// Size caps: photos, then documents.
pub const MAX_IMAGE_BYTES: u64 = 200 * 1024 * 1024;
pub const MAX_DOCUMENT_BYTES: u64 = 500 * 1024 * 1024;

/// What a file reveals.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Report {
    pub format: Format,
    pub size: u64,
    pub findings: Vec<Finding>,
}

/// A clean copy that was written and checked.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cleaned {
    pub path: PathBuf,
    pub size: u64,
    /// The copy read again: nothing with [`Action::Remove`] is left.
    pub after: Vec<Finding>,
}

pub(crate) fn cap(raw: &str, max: usize) -> String {
    display_value(raw, max)
}

/// Adds a finding (value made safe to show), up to [`MAX_FINDINGS`].
pub(crate) fn push(
    out: &mut Vec<Finding>,
    group: Group,
    field: &str,
    value: &str,
    location: &str,
    action: Action,
) {
    if out.len() >= MAX_FINDINGS {
        return;
    }
    out.push(Finding {
        group,
        field: cap(field, 120),
        value: cap(value, MAX_VALUE),
        location: cap(location, 200),
        action,
    });
}

/// Recognises a file by its first bytes (and, for ZIP-based documents, by what is inside).
#[must_use]
pub fn detect(bytes: &[u8]) -> Option<Format> {
    match bytes {
        [0xFF, 0xD8, 0xFF, ..] => Some(Format::Jpeg),
        [0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A, ..] => Some(Format::Png),
        [
            b'R',
            b'I',
            b'F',
            b'F',
            _,
            _,
            _,
            _,
            b'W',
            b'E',
            b'B',
            b'P',
            ..,
        ] => Some(Format::Webp),
        [b'%', b'P', b'D', b'F', b'-', ..] => Some(Format::Pdf),
        [b'P', b'K', 3, 4, ..] => office::detect(bytes),
        _ => None,
    }
}

fn max_size(format: Option<Format>) -> u64 {
    match format {
        Some(f) if f.is_image() => MAX_IMAGE_BYTES,
        _ => MAX_DOCUMENT_BYTES,
    }
}

/// Reads a file from memory: what it reveals.
///
/// # Errors
/// [`CleanProblem::Unsupported`] for other kinds of file, [`CleanProblem::Unreadable`] for a
/// broken one, [`CleanProblem::Encrypted`] for a password-protected PDF.
pub fn inspect_bytes(bytes: &[u8]) -> Result<Report, CleanProblem> {
    let format = detect(bytes).ok_or(CleanProblem::Unsupported)?;
    if bytes.len() as u64 > max_size(Some(format)) {
        return Err(CleanProblem::TooBig);
    }
    let findings = match format {
        Format::Jpeg => jpeg::inspect(bytes, "")?,
        Format::Png => png::inspect(bytes)?,
        Format::Webp => webp::inspect(bytes)?,
        Format::Pdf => pdf::inspect(bytes)?,
        _ => office::inspect(bytes, format)?,
    };
    Ok(Report {
        format,
        size: bytes.len() as u64,
        findings,
    })
}

/// The clean bytes of a file (nothing written).
///
/// # Errors
/// As [`inspect_bytes`].
pub fn clean_bytes(bytes: &[u8]) -> Result<Vec<u8>, CleanProblem> {
    let format = detect(bytes).ok_or(CleanProblem::Unsupported)?;
    match format {
        Format::Jpeg => jpeg::clean(bytes),
        Format::Png => png::clean(bytes),
        Format::Webp => webp::clean(bytes),
        Format::Pdf => pdf::clean(bytes),
        _ => office::clean(bytes, format),
    }
}

/// Reads a file on disk: its findings, plus Windows' "downloaded from" mark.
///
/// # Errors
/// As [`inspect_bytes`]; [`CleanProblem::TooBig`] above the size caps.
pub fn inspect(path: &Path) -> Result<Report, CleanProblem> {
    let bytes = read_capped(path)?;
    let mut report = inspect_bytes(&bytes)?;
    if let Some(zone) = zone::read(path) {
        zone::findings(&zone, &mut report.findings);
    }
    Ok(report)
}

fn read_capped(path: &Path) -> Result<Vec<u8>, CleanProblem> {
    let meta = std::fs::symlink_metadata(path).map_err(|_| CleanProblem::Unreadable)?;
    if !meta.is_file() {
        return Err(CleanProblem::Unreadable);
    }
    if meta.len() > MAX_DOCUMENT_BYTES {
        return Err(CleanProblem::TooBig);
    }
    std::fs::read(path).map_err(|_| CleanProblem::Unreadable)
}

/// Words added to the copy's name, per language: `photo-clean.jpg` / `photo-nettoye.jpg`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Suffix {
    En,
    Fr,
}

impl Suffix {
    fn word(self) -> &'static str {
        match self {
            Self::En => "clean",
            Self::Fr => "nettoye",
        }
    }
}

/// The first free name next to `original`: `name-clean.ext`, then `name-clean-2.ext`...
#[must_use]
pub fn copy_path(original: &Path, suffix: Suffix) -> Option<PathBuf> {
    let dir = original.parent()?;
    let stem = original.file_stem()?.to_string_lossy();
    let ext = original
        .extension()
        .map(|e| format!(".{}", e.to_string_lossy()))
        .unwrap_or_default();
    (1..1000).find_map(|n| {
        let name = if n == 1 {
            format!("{stem}-{}{ext}", suffix.word())
        } else {
            format!("{stem}-{}-{n}{ext}", suffix.word())
        };
        let candidate = dir.join(name);
        (!candidate.exists()).then_some(candidate)
    })
}

/// Writes a clean copy next to `original` and checks it by reading it again. The original is
/// never changed. If the copy still holds something removable, it is deleted.
///
/// # Errors
/// As [`inspect`]; [`CleanProblem::NotWritable`] when the folder cannot be written;
/// [`CleanProblem::NotClean`] when the check fails.
pub fn clean(original: &Path, suffix: Suffix) -> Result<Cleaned, CleanProblem> {
    let bytes = read_capped(original)?;
    let clean = clean_bytes(&bytes)?;
    let target = copy_path(original, suffix).ok_or(CleanProblem::NotWritable)?;
    write_new(&target, &clean)?;
    // Keep Windows' "from the internet" warning on the copy, without the addresses.
    if let Some(zone) = zone::read(original) {
        zone::write_zone_only(&target, &zone);
    }
    let after = match inspect(&target) {
        Ok(report) if is_clean(&report.findings) => report.findings,
        _ => {
            let _ = std::fs::remove_file(&target);
            return Err(CleanProblem::NotClean);
        }
    };
    Ok(Cleaned {
        path: target,
        size: clean.len() as u64,
        after,
    })
}

/// Writes `bytes` to `target`, which must not exist: first to a temporary file in the same
/// folder, then linked or renamed into place, so a crash never leaves half a file there.
fn write_new(target: &Path, bytes: &[u8]) -> Result<(), CleanProblem> {
    use std::io::Write as _;
    let dir = target.parent().ok_or(CleanProblem::NotWritable)?;
    let name = target
        .file_name()
        .ok_or(CleanProblem::NotWritable)?
        .to_string_lossy();
    let temp = dir.join(format!(".{name}.vestige-tmp"));
    let mut file = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&temp)
        .map_err(|_| CleanProblem::NotWritable)?;
    let written = file.write_all(bytes).and_then(|()| file.sync_all());
    drop(file);
    if written.is_err() {
        let _ = std::fs::remove_file(&temp);
        return Err(CleanProblem::NotWritable);
    }
    // A hard link never replaces an existing file; file systems without links (FAT) rename.
    let placed = std::fs::hard_link(&temp, target)
        .map(|()| std::fs::remove_file(&temp).ok())
        .or_else(|_| {
            if target.exists() {
                Err(())
            } else {
                std::fs::rename(&temp, target)
                    .map(|()| None)
                    .map_err(|_| ())
            }
        });
    if placed.is_err() {
        let _ = std::fs::remove_file(&temp);
        return Err(CleanProblem::NotWritable);
    }
    Ok(())
}

/// The parts of a ZIP-based document, inflated (tests check the text inside a clean copy).
#[doc(hidden)]
#[must_use]
pub fn package_parts(bytes: &[u8]) -> Option<Vec<(String, Vec<u8>)>> {
    Some(
        zip::read(bytes)
            .ok()?
            .entries
            .into_iter()
            .map(|e| (e.name, e.data))
            .collect(),
    )
}

/// The files of a dropped folder: top level only, regular files only (no links), at most
/// `max`.
#[must_use]
pub fn folder_files(dir: &Path, max: usize) -> Vec<PathBuf> {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut files: Vec<PathBuf> = entries
        .flatten()
        .filter(|e| e.file_type().is_ok_and(|t| t.is_file()))
        .map(|e| e.path())
        .filter(|p| {
            !p.file_name()
                .is_some_and(|n| n.to_string_lossy().starts_with('.'))
        })
        .collect();
    files.sort();
    files.truncate(max);
    files
}
