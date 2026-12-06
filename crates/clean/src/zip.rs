//! A small ZIP reader and writer (PKWARE APPNOTE 6.3.x), only what Office and OpenDocument
//! files need: stored and deflate entries, no ZIP64, no encryption, no multi-disk. Nothing is
//! ever extracted to disk: entries are read into memory with strict limits and written back
//! into a new archive.
//!
//! Refused (the file shows "Could not read this file"): more than [`MAX_ENTRIES`] entries, an
//! entry over [`MAX_ENTRY`] or a total over [`MAX_TOTAL`] once inflated, a compression ratio
//! over [`MAX_RATIO`] (ZIP bombs), names with `..`, a leading slash or backslash, a drive
//! letter or a NUL (path traversal), duplicate names, sizes or CRCs that do not match.

use std::io::{Read as _, Write as _};

use crate::crc::crc32;

pub(crate) const MAX_ENTRIES: usize = 5000;
pub(crate) const MAX_ENTRY: u64 = 200 * 1024 * 1024;
// Held in memory with the cleaned copy beside it: kept well under a small computer's memory.
pub(crate) const MAX_TOTAL: u64 = 256 * 1024 * 1024;
pub(crate) const MAX_RATIO: u64 = 200;

/// Why an archive was refused (tests check the reason; the user sees one message).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ZipError {
    NotZip,
    Zip64,
    Encrypted,
    Method,
    BadName,
    Duplicate,
    TooMany,
    TooBig,
    Bomb,
    Corrupt,
}

/// One entry, inflated.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Entry {
    pub(crate) name: String,
    pub(crate) data: Vec<u8>,
    /// Stored without compression (ODF's `mimetype` must stay so).
    pub(crate) stored: bool,
}

/// Facts about the archive itself (entry dates, comment, extra fields) to show.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct Archive {
    pub(crate) entries: Vec<Entry>,
    /// Entries with a date other than the writer's fixed one.
    pub(crate) dated: usize,
    pub(crate) comment: String,
    /// Entries carrying extra fields (timestamps, owner ids...).
    pub(crate) extras: usize,
}

fn u16_at(b: &[u8], at: usize) -> Result<u16, ZipError> {
    let s = b.get(at..at + 2).ok_or(ZipError::Corrupt)?;
    Ok(u16::from_le_bytes([s[0], s[1]]))
}

fn u32_at(b: &[u8], at: usize) -> Result<u32, ZipError> {
    let s = b.get(at..at + 4).ok_or(ZipError::Corrupt)?;
    Ok(u32::from_le_bytes([s[0], s[1], s[2], s[3]]))
}

fn bad_name(name: &str) -> bool {
    name.is_empty()
        || name.starts_with('/')
        || name.starts_with('\\')
        || name.contains('\0')
        || name.as_bytes().get(1) == Some(&b':')
        || name.split(['/', '\\']).any(|part| part == "..")
}

/// The writer's fixed date and time (1980-01-01 00:00), so no entry carries a real date.
const DOS_TIME: u16 = 0;
const DOS_DATE: u16 = (1 << 5) | 1;

pub(crate) fn read(bytes: &[u8]) -> Result<Archive, ZipError> {
    // End of central directory: the last signature in the final 64 KiB + 22 bytes.
    let floor = bytes.len().saturating_sub(65_557);
    let eocd = (floor..bytes.len().saturating_sub(21))
        .rev()
        .find(|&i| bytes[i..i + 4] == [0x50, 0x4B, 0x05, 0x06])
        .ok_or(ZipError::NotZip)?;
    let (disk, cd_disk) = (u16_at(bytes, eocd + 4)?, u16_at(bytes, eocd + 6)?);
    let count = u16_at(bytes, eocd + 10)?;
    let cd_size = u32_at(bytes, eocd + 12)?;
    let cd_offset = u32_at(bytes, eocd + 16)?;
    if count == 0xFFFF || cd_size == 0xFFFF_FFFF || cd_offset == 0xFFFF_FFFF {
        return Err(ZipError::Zip64);
    }
    if disk != 0 || cd_disk != 0 {
        return Err(ZipError::Corrupt);
    }
    if usize::from(count) > MAX_ENTRIES {
        return Err(ZipError::TooMany);
    }
    let comment_len = usize::from(u16_at(bytes, eocd + 20)?);
    let comment = String::from_utf8_lossy(
        bytes
            .get(eocd + 22..eocd + 22 + comment_len)
            .unwrap_or_default(),
    )
    .into_owned();

    let mut archive = Archive {
        comment,
        ..Archive::default()
    };
    let mut names = std::collections::HashSet::new();
    let mut total = 0u64;
    let mut at = cd_offset as usize;
    for _ in 0..count {
        if u32_at(bytes, at)? != 0x0201_4B50 {
            return Err(ZipError::Corrupt);
        }
        let flags = u16_at(bytes, at + 8)?;
        let method = u16_at(bytes, at + 10)?;
        let (time, date) = (u16_at(bytes, at + 12)?, u16_at(bytes, at + 14)?);
        let crc = u32_at(bytes, at + 16)?;
        let csize = u32_at(bytes, at + 20)?;
        let usize_ = u32_at(bytes, at + 24)?;
        let nlen = usize::from(u16_at(bytes, at + 28)?);
        let elen = usize::from(u16_at(bytes, at + 30)?);
        let clen = usize::from(u16_at(bytes, at + 32)?);
        let local = u32_at(bytes, at + 42)? as usize;
        let name_bytes = bytes
            .get(at + 46..at + 46 + nlen)
            .ok_or(ZipError::Corrupt)?;
        if csize == 0xFFFF_FFFF || usize_ == 0xFFFF_FFFF || local == 0xFFFF_FFFF {
            return Err(ZipError::Zip64);
        }
        if flags & 1 != 0 {
            return Err(ZipError::Encrypted);
        }
        let name = String::from_utf8(name_bytes.to_vec()).map_err(|_| ZipError::BadName)?;
        if bad_name(&name) {
            return Err(ZipError::BadName);
        }
        if !names.insert(name.clone()) {
            return Err(ZipError::Duplicate);
        }
        let declared = u64::from(usize_);
        if declared > MAX_ENTRY {
            return Err(ZipError::TooBig);
        }
        total += declared;
        if total > MAX_TOTAL {
            return Err(ZipError::TooBig);
        }
        if declared > 1024 * 1024 && declared / u64::from(csize.max(1)) > MAX_RATIO {
            return Err(ZipError::Bomb);
        }
        if (time, date) != (DOS_TIME, DOS_DATE) {
            archive.dated += 1;
        }
        if elen > 0 {
            archive.extras += 1;
        }
        // The local header must name the same entry; its data follows its own name and extra.
        if u32_at(bytes, local)? != 0x0403_4B50 {
            return Err(ZipError::Corrupt);
        }
        let lnlen = usize::from(u16_at(bytes, local + 26)?);
        let lelen = usize::from(u16_at(bytes, local + 28)?);
        if bytes.get(local + 30..local + 30 + lnlen) != Some(name_bytes) {
            return Err(ZipError::Corrupt);
        }
        let start = local + 30 + lnlen + lelen;
        let raw = bytes
            .get(start..start + csize as usize)
            .ok_or(ZipError::Corrupt)?;
        let data = match method {
            0 => raw.to_vec(),
            8 => {
                let mut out = Vec::new();
                flate2::read::DeflateDecoder::new(raw)
                    .take(declared + 1)
                    .read_to_end(&mut out)
                    .map_err(|_| ZipError::Corrupt)?;
                out
            }
            _ => return Err(ZipError::Method),
        };
        if data.len() as u64 != declared || crc32(&[&data]) != crc {
            return Err(ZipError::Corrupt);
        }
        archive.entries.push(Entry {
            name,
            data,
            stored: method == 0,
        });
        at += 46 + nlen + elen + clen;
    }
    Ok(archive)
}

/// A new archive: entries in the given order, fixed dates, no extra fields, no comment.
pub(crate) fn write(entries: &[Entry]) -> Result<Vec<u8>, ZipError> {
    let mut out = Vec::new();
    let mut central = Vec::new();
    for e in entries {
        let crc = crc32(&[&e.data]);
        let (method, body) = if e.stored {
            (0u16, e.data.clone())
        } else {
            let mut z =
                flate2::write::DeflateEncoder::new(Vec::new(), flate2::Compression::default());
            z.write_all(&e.data).map_err(|_| ZipError::Corrupt)?;
            (8u16, z.finish().map_err(|_| ZipError::Corrupt)?)
        };
        let fit = |v: usize| u32::try_from(v).map_err(|_| ZipError::TooBig);
        let (csize, usize_, offset) = (fit(body.len())?, fit(e.data.len())?, fit(out.len())?);
        let name = e.name.as_bytes();
        let nlen = u16::try_from(name.len()).map_err(|_| ZipError::BadName)?;
        let header = |sig: u32, central_entry: bool| {
            let mut h = Vec::new();
            h.extend_from_slice(&sig.to_le_bytes());
            if central_entry {
                h.extend_from_slice(&20u16.to_le_bytes()); // made by
            }
            h.extend_from_slice(&20u16.to_le_bytes()); // needed
            h.extend_from_slice(&0x0800u16.to_le_bytes()); // UTF-8 names
            h.extend_from_slice(&method.to_le_bytes());
            h.extend_from_slice(&DOS_TIME.to_le_bytes());
            h.extend_from_slice(&DOS_DATE.to_le_bytes());
            h.extend_from_slice(&crc.to_le_bytes());
            h.extend_from_slice(&csize.to_le_bytes());
            h.extend_from_slice(&usize_.to_le_bytes());
            h.extend_from_slice(&nlen.to_le_bytes());
            h.extend_from_slice(&0u16.to_le_bytes()); // extra
            if central_entry {
                h.extend_from_slice(&[0; 6]); // comment length, disk, internal attributes
                h.extend_from_slice(&0u32.to_le_bytes()); // external attributes
                h.extend_from_slice(&offset.to_le_bytes());
            }
            h.extend_from_slice(name);
            h
        };
        out.extend(header(0x0403_4B50, false));
        out.extend_from_slice(&body);
        central.extend(header(0x0201_4B50, true));
    }
    let count = u16::try_from(entries.len()).map_err(|_| ZipError::TooMany)?;
    let cd_offset = u32::try_from(out.len()).map_err(|_| ZipError::TooBig)?;
    let cd_size = u32::try_from(central.len()).map_err(|_| ZipError::TooBig)?;
    out.extend(central);
    out.extend_from_slice(&0x0605_4B50u32.to_le_bytes());
    out.extend_from_slice(&[0; 4]);
    out.extend_from_slice(&count.to_le_bytes());
    out.extend_from_slice(&count.to_le_bytes());
    out.extend_from_slice(&cd_size.to_le_bytes());
    out.extend_from_slice(&cd_offset.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(name: &str, data: &[u8]) -> Entry {
        Entry {
            name: name.into(),
            data: data.to_vec(),
            stored: false,
        }
    }

    #[test]
    fn round_trip_keeps_names_order_and_data_and_drops_dates() {
        let entries = vec![
            Entry {
                name: "mimetype".into(),
                data: b"application/vnd.oasis.opendocument.text".to_vec(),
                stored: true,
            },
            entry("a/b.xml", &b"<x/>".repeat(1000)),
            entry("empty", b""),
        ];
        let bytes = write(&entries).unwrap();
        let back = read(&bytes).unwrap();
        assert_eq!(back.entries, entries);
        assert_eq!((back.dated, back.extras, back.comment.as_str()), (0, 0, ""));
    }

    #[test]
    fn path_traversal_and_odd_names_are_refused() {
        // The writer does not check names, so it can build hostile archives for the reader.
        let names = [
            "../../evil.txt",
            "/etc/passwd",
            r"\windows\x",
            r"C:\a.txt",
            "word/../../x",
            "a\u{0}b",
            "",
        ];
        for name in names {
            let hostile = write(&[entry(name, b"x")]).unwrap();
            assert_eq!(read(&hostile).err(), Some(ZipError::BadName), "{name:?}");
        }
    }

    #[test]
    fn duplicates_bombs_and_huge_sizes_are_refused() {
        let dup = write(&[entry("same", b"1"), entry("same", b"2")]).unwrap();
        assert_eq!(read(&dup).err(), Some(ZipError::Duplicate));

        // 50 MB of zeros deflates to about 50 kB: ratio far over the limit.
        let bomb = write(&[entry("zeros", &vec![0u8; 50 * 1024 * 1024])]).unwrap();
        assert_eq!(read(&bomb).err(), Some(ZipError::Bomb));

        // A declared size over the cap is refused before anything is inflated.
        let mut huge = write(&[entry("big", b"tiny")]).unwrap();
        let cd = huge
            .windows(4)
            .rposition(|w| w == [0x50, 0x4B, 0x01, 0x02])
            .unwrap();
        huge[cd + 24..cd + 28].copy_from_slice(&(300u32 * 1024 * 1024).to_le_bytes());
        assert_eq!(read(&huge).err(), Some(ZipError::TooBig));

        // A declared size that does not match the data.
        let mut lie = write(&[entry("lie", b"four")]).unwrap();
        let cd = cd_of(&lie);
        lie[cd + 24..cd + 28].copy_from_slice(&3u32.to_le_bytes());
        assert_eq!(read(&lie).err(), Some(ZipError::Corrupt));
    }

    fn cd_of(b: &[u8]) -> usize {
        b.windows(4)
            .rposition(|w| w == [0x50, 0x4B, 0x01, 0x02])
            .unwrap()
    }

    #[test]
    fn zip64_encrypted_truncated_and_garbage_are_refused() {
        let ok = write(&[entry("a", b"hello")]).unwrap();
        let mut z64 = ok.clone();
        let eocd = z64.len() - 22;
        z64[eocd + 16..eocd + 20].copy_from_slice(&u32::MAX.to_le_bytes());
        assert_eq!(read(&z64).err(), Some(ZipError::Zip64));
        let mut enc = ok.clone();
        let cd = cd_of(&enc);
        enc[cd + 8] |= 1;
        assert_eq!(read(&enc).err(), Some(ZipError::Encrypted));
        for cut in [ok.len() / 2, 30, 4, 0] {
            assert!(read(&ok[..cut]).is_err());
        }
        assert!(read(&[0x50, 0x4B, 0x05, 0x06]).is_err());
        assert!(read(&vec![0xAB; 100_000]).is_err());
        let mut crc_bad = ok;
        let cd = cd_of(&crc_bad);
        crc_bad[cd + 16] ^= 0xFF;
        assert_eq!(read(&crc_bad).err(), Some(ZipError::Corrupt));
    }

    #[test]
    fn too_many_entries_are_refused() {
        let mut fake = write(&[entry("a", b"1")]).unwrap();
        let eocd = fake.len() - 22;
        fake[eocd + 10..eocd + 12].copy_from_slice(&6000u16.to_le_bytes());
        assert_eq!(read(&fake).err(), Some(ZipError::TooMany));
    }
}
