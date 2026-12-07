//! Clean a file (`docs/design/metadata.md`): shows what a photo or document reveals, then writes
//! a new clean copy next to it, losslessly, and reads the copy again to prove it is clean.
//!
//! Everything is local: this crate has no network crate (guard test). Files are opened
//! read-only; the only write is the new copy, in the original's folder, through a temporary name.
//! Image data is never decoded or re-encoded: containers are copied part by part. Videos and
//! HEIC photos are never read whole: only their boxes, then the copy is patched in place.

mod bmff;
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

use std::io::{Read as _, Seek as _, SeekFrom, Write as _};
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
/// Videos are read box by box (the video data is copied, never read into memory).
pub const MAX_VIDEO_BYTES: u64 = 32 * 1024 * 1024 * 1024;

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
        _ => bmff::detect(bytes),
    }
}

fn max_size(format: Option<Format>) -> u64 {
    match format {
        Some(f) if f.is_video() => MAX_VIDEO_BYTES,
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
        Format::Heic | Format::Mp4 | Format::Mov => {
            bmff::scan(&mut std::io::Cursor::new(bytes), bytes.len() as u64, format)?.findings
        }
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
pub fn clean_bytes(bytes: &[u8], lang: Lang) -> Result<Vec<u8>, CleanProblem> {
    let format = detect(bytes).ok_or(CleanProblem::Unsupported)?;
    match format {
        Format::Jpeg => jpeg::clean(bytes),
        Format::Png => png::clean(bytes),
        Format::Webp => webp::clean(bytes),
        Format::Pdf => pdf::clean(bytes),
        Format::Heic | Format::Mp4 | Format::Mov => {
            let scan = bmff::scan(&mut std::io::Cursor::new(bytes), bytes.len() as u64, format)?;
            let mut copy = bytes.to_vec();
            bmff::apply(&mut copy, &scan.patches);
            Ok(copy)
        }
        _ => office::clean(bytes, format, lang),
    }
}

/// Reads a file on disk: its findings, plus Windows' "downloaded from" mark.
///
/// # Errors
/// As [`inspect_bytes`]; [`CleanProblem::TooBig`] above the size caps.
pub fn inspect(path: &Path) -> Result<Report, CleanProblem> {
    let mut report = if let Some((mut file, size, format)) = open_boxed(path)? {
        Report {
            format,
            size,
            findings: bmff::scan(&mut file, size, format)?.findings,
        }
    } else {
        inspect_bytes(&read_capped(path)?)?
    };
    if let Some(zone) = zone::read(path) {
        zone::findings(&zone, &mut report.findings);
    }
    Ok(report)
}

/// Opens a video or HEIC photo to be read box by box; `None` for every other file.
fn open_boxed(path: &Path) -> Result<Option<(std::fs::File, u64, Format)>, CleanProblem> {
    let meta = std::fs::symlink_metadata(path).map_err(metadata_problem)?;
    if !meta.is_file() {
        return Err(CleanProblem::Unreadable);
    }
    let mut file = std::fs::File::open(path).map_err(|_| CleanProblem::Unreadable)?;
    let mut head = Vec::with_capacity(64);
    (&mut file)
        .take(64)
        .read_to_end(&mut head)
        .map_err(|_| CleanProblem::Unreadable)?;
    let Some(format) = bmff::detect(&head) else {
        return Ok(None);
    };
    if meta.len() > max_size(Some(format)) {
        return Err(CleanProblem::TooBig);
    }
    Ok(Some((file, meta.len(), format)))
}

/// A missing file says so; every other failure is "unreadable".
fn metadata_problem(err: std::io::Error) -> CleanProblem {
    if err.kind() == std::io::ErrorKind::NotFound {
        CleanProblem::NotFound
    } else {
        CleanProblem::Unreadable
    }
}

fn read_capped(path: &Path) -> Result<Vec<u8>, CleanProblem> {
    let meta = std::fs::symlink_metadata(path).map_err(metadata_problem)?;
    if !meta.is_file() {
        return Err(CleanProblem::Unreadable);
    }
    if meta.len() > MAX_DOCUMENT_BYTES {
        return Err(CleanProblem::TooBig);
    }
    std::fs::read(path).map_err(|_| CleanProblem::Unreadable)
}

/// The user's language: the word added to the copy's name (`photo-clean.jpg` /
/// `photo-nettoye.jpg`) and the neutral name put on tracked changes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lang {
    En,
    Fr,
}

/// Neutral names put on tracked changes; never counted as a person's name.
pub(crate) const NEUTRAL_AUTHORS: [&str; 2] = ["Author", "Auteur"];

impl Lang {
    pub(crate) fn author(self) -> &'static str {
        match self {
            Self::En => NEUTRAL_AUTHORS[0],
            Self::Fr => NEUTRAL_AUTHORS[1],
        }
    }

    fn word(self) -> &'static str {
        match self {
            Self::En => "clean",
            Self::Fr => "nettoye",
        }
    }
}

/// The first free name next to `original`: `name-clean.ext`, then `name-clean-2.ext`...
#[must_use]
pub fn copy_path(original: &Path, lang: Lang) -> Option<PathBuf> {
    let dir = original.parent()?;
    let stem = original.file_stem()?.to_string_lossy();
    let ext = original
        .extension()
        .map(|e| format!(".{}", e.to_string_lossy()))
        .unwrap_or_default();
    (1..1000).find_map(|n| {
        let name = if n == 1 {
            format!("{stem}-{}{ext}", lang.word())
        } else {
            format!("{stem}-{}-{n}{ext}", lang.word())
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
pub fn clean(original: &Path, lang: Lang) -> Result<Cleaned, CleanProblem> {
    let size = if let Some((mut file, size, format)) = open_boxed(original)? {
        // Videos: copy the file as it is, then patch the boxes in place.

        let scan = bmff::scan(&mut file, size, format)?;
        let target = copy_path(original, lang).ok_or(CleanProblem::NotWritable)?;
        write_new(&target, |out| {
            file.seek(SeekFrom::Start(0))?;
            let copied = std::io::copy(&mut (&mut file).take(size), out)?;
            if copied != size {
                return Err(std::io::ErrorKind::UnexpectedEof.into());
            }
            for p in &scan.patches {
                out.seek(SeekFrom::Start(p.offset))?;
                out.write_all(&p.bytes)?;
            }
            Ok(())
        })?;
        (target, size)
    } else {
        let bytes = read_capped(original)?;
        let clean = clean_bytes(&bytes, lang)?;
        let target = copy_path(original, lang).ok_or(CleanProblem::NotWritable)?;
        write_new(&target, |out| out.write_all(&clean))?;
        (target, clean.len() as u64)
    };
    let (target, size) = size;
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
        size,
        after,
    })
}

/// Writes a new file at `target`, which must not exist: first to a temporary file in the same
/// folder, then linked or renamed into place, so a crash never leaves half a file there.
fn write_new(
    target: &Path,
    write: impl FnOnce(&mut std::fs::File) -> std::io::Result<()>,
) -> Result<(), CleanProblem> {
    let dir = target.parent().ok_or(CleanProblem::NotWritable)?;
    let name = target
        .file_name()
        .ok_or(CleanProblem::NotWritable)?
        .to_string_lossy();
    // The process number keeps a temporary file left by a crash from blocking every later copy.
    let temp = dir.join(format!(".{name}.{}.vestige-tmp", std::process::id()));
    let mut file = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&temp)
        .map_err(|_| CleanProblem::NotWritable)?;
    let written = write(&mut file).and_then(|()| file.sync_all());
    drop(file);
    if written.is_err() {
        let _ = std::fs::remove_file(&temp);
        return Err(CleanProblem::NotWritable);
    }
    // A hard link never replaces an existing file; file systems without links (FAT) get a copy
    // into a file that must be new (a rename would replace one made meanwhile).
    let placed = std::fs::hard_link(&temp, target)
        .map(|()| std::fs::remove_file(&temp).ok())
        .or_else(|_| copy_new(&temp, target).map(|()| std::fs::remove_file(&temp).ok()));
    if placed.is_err() {
        let _ = std::fs::remove_file(&temp);
        return Err(CleanProblem::NotWritable);
    }
    Ok(())
}

/// Copies `from` into `to`, which must not exist yet; a partial copy is removed.
fn copy_new(from: &Path, to: &Path) -> Result<(), ()> {
    let mut out = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(to)
        .map_err(|_| ())?;
    let copied = std::fs::File::open(from)
        .and_then(|mut src| std::io::copy(&mut src, &mut out))
        .and_then(|_| out.sync_all());
    drop(out);
    copied.map_err(|_| {
        let _ = std::fs::remove_file(to);
    })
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

#[cfg(test)]
mod tests {
    use super::copy_new;

    #[test]
    fn the_copy_fallback_never_replaces_a_file() {
        let dir = std::env::temp_dir().join(format!("vestige-copy-new-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let (from, to) = (dir.join("from"), dir.join("to"));
        std::fs::write(&from, b"clean").unwrap();
        std::fs::write(&to, b"theirs").unwrap();
        assert!(copy_new(&from, &to).is_err());
        assert_eq!(std::fs::read(&to).unwrap(), b"theirs");
        std::fs::remove_file(&to).unwrap();
        assert!(copy_new(&from, &to).is_ok());
        assert_eq!(std::fs::read(&to).unwrap(), b"clean");
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
