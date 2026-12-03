//! ISO base media files (ISO/IEC 14496-12): MP4 and MOV videos, HEIC photos (ISO/IEC 23008-12).
//! Read box by box: the video and image data are never read, so big videos are fine. Cleaned
//! **in place**, the format's own way: personal boxes are renamed `free` and zeroed, the dates
//! in the movie, track and media headers are set to zero ("unknown"), and a HEIC's Exif and XMP
//! items are blanked. Every offset in the file stays valid and every other byte is unchanged.
//!
//! Not removed, reported: timed metadata tracks (some cameras record their path there; they
//! sit in the video data), unknown top-level `uuid` blocks, metadata items stored by reference.

use std::collections::BTreeSet;
use std::io::{Read, Seek, SeekFrom};

use vestige_core::clean::{Action, CleanProblem, Finding, Format, Group};

use crate::{jpeg, push, tiff, xmp};

/// Boxes walked at the top level, and inside the movie header and HEIC `meta` box.
const MAX_BOXES: usize = 100_000;
/// The movie header (`moov`), a HEIC `meta` box or an XMP block is read into memory up to this.
const MAX_HEADER_BOX: u64 = 64 * 1024 * 1024;
/// A HEIC Exif or XMP item, read into memory up to this.
const MAX_ITEM: u64 = 16 * 1024 * 1024;
const MAX_DEPTH: usize = 16;
/// Seconds from 1904-01-01 (QuickTime's epoch) to 1970-01-01.
const EPOCH_1904: u64 = 2_082_844_800;
/// The `uuid` of an XMP block in a video (Adobe XMP specification, part 3).
const XMP_UUID: [u8; 16] = [
    0xBE, 0x7A, 0xCF, 0xCB, 0x97, 0xA9, 0x42, 0xE8, 0x9C, 0x71, 0x99, 0x94, 0x91, 0xE3, 0xAF, 0xAC,
];
/// Put in place of a HEIC Exif item: its TIFF offset (0), then an empty big-endian TIFF.
const BLANK_EXIF: [u8; 18] = [0, 0, 0, 0, b'M', b'M', 0, 42, 0, 0, 0, 8, 0, 0, 0, 0, 0, 0];
const BLANK_XMP: &[u8] =
    br#"<?xpacket begin="" id="W5M0MpCehiHzreSzNTczkc9d"?><x:xmpmeta xmlns:x="adobe:ns:meta/"/>"#;
const XMP_END: &[u8] = br#"<?xpacket end="w"?>"#;

/// Bytes written at an absolute offset of the copy.
pub(crate) struct Patch {
    pub(crate) offset: u64,
    pub(crate) bytes: Vec<u8>,
}

pub(crate) struct Scan {
    pub(crate) findings: Vec<Finding>,
    pub(crate) patches: Vec<Patch>,
}

/// MP4, MOV or HEIC, from the first bytes (`ftyp` brands; old QuickTime files have none).
pub(crate) fn detect(head: &[u8]) -> Option<Format> {
    let size = u32::from_be_bytes(head.get(0..4)?.try_into().ok()?) as usize;
    let kind = head.get(4..8)?;
    if kind != b"ftyp" {
        return matches!(kind, b"moov" | b"mdat" | b"wide").then_some(Format::Mov);
    }
    let major = head.get(8..12)?;
    let brands: Vec<&[u8]> = std::iter::once(major)
        .chain(
            head.get(16..size.min(head.len()))
                .unwrap_or(&[])
                .as_chunks::<4>()
                .0
                .iter()
                .map(|c| &c[..]),
        )
        .collect();
    let any = |list: &[&[u8; 4]]| brands.iter().any(|b| list.iter().any(|l| *b == &l[..]));
    if any(&[b"heic", b"heix", b"heim", b"heis"]) {
        Some(Format::Heic)
    } else if any(&[b"avif", b"avis", b"mif1", b"msf1"]) {
        None // AVIF and other HEIF images: not tested, so not offered.
    } else if major == b"qt  " {
        Some(Format::Mov)
    } else if any(&[
        b"isom", b"iso2", b"iso4", b"iso5", b"iso6", b"mp41", b"mp42", b"avc1", b"M4V ", b"3gp4",
        b"3gp5", b"3gp6", b"3g2a", b"MSNV", b"XAVC",
    ]) {
        Some(Format::Mp4)
    } else {
        None
    }
}

fn be(b: &[u8]) -> u64 {
    b.iter().fold(0, |acc, &x| (acc << 8) | u64::from(x))
}

fn read_at<R: Read + Seek>(r: &mut R, offset: u64, len: u64) -> Result<Vec<u8>, CleanProblem> {
    let len = usize::try_from(len).map_err(|_| CleanProblem::TooBig)?;
    r.seek(SeekFrom::Start(offset))
        .map_err(|_| CleanProblem::Unreadable)?;
    let mut buf = vec![0; len];
    r.read_exact(&mut buf)
        .map_err(|_| CleanProblem::Unreadable)?;
    Ok(buf)
}

/// A box header: its type, header length and whole size (checked against the room left).
struct Header {
    kind: [u8; 4],
    header: u64,
    size: u64,
}

fn header(b: &[u8], room: u64) -> Option<Header> {
    let kind: [u8; 4] = b.get(4..8)?.try_into().ok()?;
    let (size, header) = match be(b.get(0..4)?) {
        1 => (be(b.get(8..16)?), 16),
        0 => (room, 8),
        s => (s, 8),
    };
    (size >= header && size <= room).then_some(Header { kind, header, size })
}

/// The child boxes of a box's content (a short tail, like QuickTime's 4-byte terminator in
/// `udta`, is ignored).
fn children(content: &[u8]) -> Result<Vec<(Header, usize)>, CleanProblem> {
    let mut out = Vec::new();
    let mut i = 0usize;
    while i + 8 <= content.len() {
        if out.len() >= MAX_BOXES {
            return Err(CleanProblem::Unreadable);
        }
        let h =
            header(&content[i..], (content.len() - i) as u64).ok_or(CleanProblem::Unreadable)?;
        let size = h.size as usize;
        out.push((h, i));
        i += size;
    }
    Ok(out)
}

/// A box type as text: `©xyz` for QuickTime's `0xA9` codes.
fn code(kind: &[u8; 4]) -> String {
    kind.iter()
        .map(|&b| {
            if b.is_ascii_graphic() || b == b' ' {
                b as char
            } else {
                char::from(b)
            }
        })
        .collect()
}

fn printable(b: &[u8]) -> String {
    String::from_utf8_lossy(b)
        .chars()
        .filter(|c| !c.is_control())
        .collect::<String>()
        .trim()
        .to_owned()
}

/// The text of a user-data entry: iTunes style (a `data` box), QuickTime style (length,
/// language, text) or 3GPP style (version, language, text); otherwise its size.
fn text(kind: &[u8; 4], content: &[u8]) -> String {
    if content.get(4..8) == Some(b"data") {
        let end = (be(&content[0..4]) as usize).clamp(16, content.len().max(16));
        return printable(content.get(16..end).unwrap_or(&[]));
    }
    if kind[0] == 0xA9 && content.len() >= 4 {
        let n = be(&content[0..2]) as usize;
        if let Some(t) = content.get(4..4 + n) {
            return printable(t);
        }
    }
    if matches!(
        kind,
        b"auth" | b"titl" | b"dscp" | b"cprt" | b"perf" | b"gnre" | b"loci" | b"kywd" | b"albm"
    ) {
        return printable(content.get(6..).unwrap_or(&[]));
    }
    let shown = printable(content);
    if !shown.is_empty()
        && shown.chars().filter(char::is_ascii_alphanumeric).count() * 2 > shown.len()
    {
        shown
    } else {
        format!("{} bytes", content.len())
    }
}

/// What a user-data or iTunes entry reveals, by its code.
fn group_of(kind: &[u8; 4]) -> Group {
    match kind {
        [0xA9, b'x', b'y', b'z'] | b"loci" => Group::Place,
        [0xA9, b'm', b'a', b'k']
        | [0xA9, b'm', b'o', b'd']
        | b"manu"
        | b"modl"
        | b"FIRM"
        | b"CAME"
        | b"LENS" => Group::Device,
        [0xA9, b's', b'w', b'r'] | [0xA9, b't', b'o', b'o'] | [0xA9, b'e', b'n', b'c'] => {
            Group::Software
        }
        [0xA9, b'd', b'a', b'y'] | b"yrrc" => Group::Dates,
        [0xA9, b'A', b'R', b'T']
        | [0xA9, b'a', b'u', b't']
        | [0xA9, b'w', b'r', b't']
        | [0xA9, b'p', b'r', b'd']
        | [0xA9, b'd', b'i', b'r']
        | [0xA9, b'o', b'w', b'n']
        | b"auth"
        | b"perf"
        | b"cprt"
        | [0xA9, b'c', b'p', b'y'] => Group::People,
        [0xA9, b'n', b'a', b'm']
        | [0xA9, b'c', b'm', b't']
        | [0xA9, b'd', b'e', b's']
        | [0xA9, b'i', b'n', b'f']
        | b"titl"
        | b"dscp"
        | b"desc"
        | b"kywd" => Group::Comments,
        _ => Group::Extras,
    }
}

/// What a QuickTime metadata key (`com.apple.quicktime.make`...) reveals.
fn group_of_key(key: &str) -> Group {
    let k = key.to_ascii_lowercase();
    let has = |words: &[&str]| words.iter().any(|w| k.contains(w));
    if has(&["location", "iso6709"]) {
        Group::Place
    } else if has(&["make", "model", "camera", "lens", "serial"]) {
        Group::Device
    } else if has(&["software"]) {
        Group::Software
    } else if has(&["date"]) {
        Group::Dates
    } else if has(&["author", "artist", "displayname", "owner", "copyright"]) {
        Group::People
    } else if has(&["title", "description", "comment", "keyword"]) {
        Group::Comments
    } else {
        Group::Extras
    }
}

/// An ISO 6709 position (`+30.2550-040.3400+030.000/`) as "30.255000° N, 40.340000° W".
fn iso6709(s: &str) -> Option<String> {
    let s = s.trim().trim_end_matches('/');
    let cut = s.get(1..)?.find(['+', '-'])? + 1;
    let lat: f64 = s.get(..cut)?.parse().ok()?;
    let rest = s.get(cut..)?;
    let end = rest
        .get(1..)
        .and_then(|r| r.find(['+', '-']))
        .map_or(rest.len(), |i| i + 1);
    let lon: f64 = rest.get(..end)?.parse().ok()?;
    if lat.abs() > 90.0 || lon.abs() > 180.0 {
        return None;
    }
    let ns = if lat < 0.0 { 'S' } else { 'N' };
    let ew = if lon < 0.0 { 'W' } else { 'E' };
    Some(format!("{:.6}° {ns}, {:.6}° {ew}", lat.abs(), lon.abs()))
}

/// Seconds since 1904 as a UTC date and time.
fn date_1904(secs: u64) -> String {
    let Some(unix) = secs.checked_sub(EPOCH_1904) else {
        return format!("{secs} s");
    };
    let (days, rem) = (unix / 86_400, unix % 86_400);
    // Civil date from days since 1970-01-01 (H. Hinnant's algorithm).
    let z = days as i64 + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    format!(
        "{year:04}-{month:02}-{day:02} {:02}:{:02}:{:02} UTC",
        rem / 3600,
        rem / 60 % 60,
        rem % 60
    )
}

struct Scanner {
    format: Format,
    findings: Vec<Finding>,
    patches: Vec<Patch>,
    /// Dates already listed (the same date sits in every track header).
    seen: BTreeSet<(&'static str, String)>,
}

/// Reads the boxes of a whole file.
///
/// # Errors
/// [`CleanProblem::Unreadable`] for a broken file, [`CleanProblem::TooBig`] for a huge header.
pub(crate) fn scan<R: Read + Seek>(
    r: &mut R,
    len: u64,
    format: Format,
) -> Result<Scan, CleanProblem> {
    let mut s = Scanner {
        format,
        findings: Vec::new(),
        patches: Vec::new(),
        seen: BTreeSet::new(),
    };
    let mut offset = 0u64;
    let mut count = 0usize;
    while offset < len {
        count += 1;
        if count > MAX_BOXES {
            return Err(CleanProblem::Unreadable);
        }
        let room = len - offset;
        if room < 8 {
            break; // a short tail (old QuickTime files may end with 4 zero bytes)
        }
        let head = read_at(r, offset, room.min(16))?;
        let h = header(&head, room).ok_or(CleanProblem::Unreadable)?;
        if matches!(&h.kind, b"moov" | b"meta" | b"udta" | b"uuid") {
            if h.size > MAX_HEADER_BOX {
                if &h.kind == b"uuid" {
                    s.unknown_uuid();
                } else {
                    return Err(CleanProblem::TooBig);
                }
            } else {
                let whole = read_at(r, offset, h.size)?;
                s.one(r, offset, &h, &whole, "", 0)?;
            }
        }
        offset += h.size;
    }
    Ok(Scan {
        findings: s.findings,
        patches: s.patches,
    })
}

/// Applies the changes to a copy held in memory.
pub(crate) fn apply(bytes: &mut [u8], patches: &[Patch]) {
    for p in patches {
        let start = p.offset as usize;
        if let Some(dest) = bytes.get_mut(start..start + p.bytes.len()) {
            dest.copy_from_slice(&p.bytes);
        }
    }
}

impl Scanner {
    fn add(&mut self, group: Group, field: &str, value: &str, location: &str, action: Action) {
        push(&mut self.findings, group, field, value, location, action);
    }

    fn unknown_uuid(&mut self) {
        self.add(
            Group::Extras,
            "unknown block (uuid)",
            "",
            "file",
            Action::Report,
        );
    }

    /// One box: `abs` is its offset in the file, `whole` its bytes with the header.
    fn one<R: Read + Seek>(
        &mut self,
        r: &mut R,
        abs: u64,
        h: &Header,
        whole: &[u8],
        parent: &str,
        depth: usize,
    ) -> Result<(), CleanProblem> {
        if depth > MAX_DEPTH {
            return Err(CleanProblem::Unreadable);
        }
        let content = &whole[h.header as usize..];
        let content_abs = abs + h.header;
        let path = if parent.is_empty() {
            code(&h.kind)
        } else {
            format!("{parent}/{}", code(&h.kind))
        };
        match &h.kind {
            b"moov" | b"trak" | b"mdia" => {
                for (child, at) in children(content)? {
                    let bytes = &content[at..at + child.size as usize];
                    self.one(r, content_abs + at as u64, &child, bytes, &path, depth + 1)?;
                }
            }
            b"mvhd" | b"tkhd" | b"mdhd" => self.times(content_abs, content, &path),
            b"hdlr" if parent.ends_with("trak/mdia") => {
                let handler = content.get(8..12).unwrap_or_default();
                if matches!(handler, b"meta" | b"camm") {
                    self.add(
                        Group::Extras,
                        "timed metadata track",
                        &printable(handler),
                        &path,
                        Action::Report,
                    );
                }
            }
            b"udta" => {
                self.user_data(content, &path)?;
                self.free(abs, h, whole);
            }
            b"meta" if self.format == Format::Heic && parent.is_empty() => {
                self.heif(r, content_abs, content)?;
            }
            b"meta" => {
                self.metadata(content, &path)?;
                self.free(abs, h, whole);
            }
            b"uuid" => {
                if content.get(0..16) == Some(&XMP_UUID[..]) {
                    xmp::read(&content[16..], "XMP", &mut self.findings);
                    self.free(abs, h, whole);
                } else if parent.is_empty() {
                    // Vendor blocks players must skip (ISO/IEC 14496-12, 4.2); Windows' video
                    // encoder, for one, writes its version number in one.
                    let body = content.get(16..).unwrap_or_default();
                    self.add(
                        Group::Extras,
                        "extra block (uuid)",
                        &text(&h.kind, body),
                        &path,
                        Action::Remove,
                    );
                    self.free(abs, h, whole);
                }
            }
            _ => {}
        }
        Ok(())
    }

    /// The box becomes a `free` box of the same size, all zeros.
    fn free(&mut self, abs: u64, h: &Header, whole: &[u8]) {
        let mut bytes = whole.to_vec();
        bytes[4..8].copy_from_slice(b"free");
        bytes[h.header as usize..].fill(0);
        self.patches.push(Patch { offset: abs, bytes });
    }

    /// Creation and modification times of a movie, track or media header: set to zero.
    fn times(&mut self, content_abs: u64, content: &[u8], path: &str) {
        let width = if content.first() == Some(&1) { 8 } else { 4 };
        for (k, field) in [(0usize, "created"), (1, "modified")] {
            let at = 4 + k * width;
            let Some(raw) = content.get(at..at + width) else {
                return;
            };
            let secs = be(raw);
            if secs == 0 {
                continue;
            }
            let shown = date_1904(secs);
            if self.seen.insert((field, shown.clone())) {
                self.add(Group::Dates, field, &shown, path, Action::Remove);
            }
            self.patches.push(Patch {
                offset: content_abs + at as u64,
                bytes: vec![0; width],
            });
        }
    }

    /// User data (`udta`): QuickTime `©` entries, 3GPP entries, iTunes `meta`, XMP.
    fn user_data(&mut self, content: &[u8], path: &str) -> Result<(), CleanProblem> {
        for (h, at) in children(content)? {
            let body = &content[at + h.header as usize..at + h.size as usize];
            match &h.kind {
                b"free" | b"skip" => {}
                b"meta" => self.metadata(body, &format!("{path}/meta"))?,
                b"XMP_" => xmp::read(body, &format!("{path}/XMP"), &mut self.findings),
                kind => self.entry(&code(kind), group_of(kind), &text(kind, body), path),
            }
        }
        Ok(())
    }

    fn entry(&mut self, field: &str, group: Group, value: &str, path: &str) {
        if group == Group::Place
            && let Some(place) = iso6709(value)
        {
            self.add(Group::Place, "GPS position", &place, path, Action::Remove);
            return;
        }
        self.add(group, field, value, path, Action::Remove);
    }

    /// A `meta` box: QuickTime keys (`com.apple.quicktime.location.ISO6709`...) or iTunes
    /// codes, each with its value in `ilst`.
    fn metadata(&mut self, content: &[u8], path: &str) -> Result<(), CleanProblem> {
        // QuickTime's `meta` has no version field; ISO's (and iTunes') has 4 bytes.
        let body = if content.get(4..8) == Some(b"hdlr") {
            content
        } else {
            content.get(4..).unwrap_or_default()
        };
        let mut keys: Vec<String> = Vec::new();
        let boxes = children(body)?;
        for (h, at) in &boxes {
            if &h.kind == b"keys" {
                let k = &body[at + h.header as usize..at + h.size as usize];
                let mut i = 8usize;
                while let Some(size) = k.get(i..i + 4).map(be) {
                    let size = size as usize;
                    if size < 8 || keys.len() >= 10_000 {
                        break;
                    }
                    let Some(name) = k.get(i + 8..i + size) else {
                        break;
                    };
                    keys.push(printable(name));
                    i += size;
                }
            }
        }
        for (h, at) in &boxes {
            if &h.kind != b"ilst" {
                continue;
            }
            let list = &body[at + h.header as usize..at + h.size as usize];
            for (item, i) in children(list)? {
                let value = text(
                    &item.kind,
                    &list[i + item.header as usize..i + item.size as usize],
                );
                let index = be(&item.kind) as usize;
                if (1..=keys.len()).contains(&index) {
                    let key = keys[index - 1].clone();
                    self.entry(&key, group_of_key(&key), &value, path);
                } else {
                    self.entry(&code(&item.kind), group_of(&item.kind), &value, path);
                }
            }
        }
        Ok(())
    }

    /// A HEIC's `meta` box: the image itself stays; its Exif and XMP items are read, then
    /// blanked in place (an empty Exif block, an empty XMP packet padded with spaces).
    fn heif<R: Read + Seek>(
        &mut self,
        r: &mut R,
        content_abs: u64,
        content: &[u8],
    ) -> Result<(), CleanProblem> {
        let body = content.get(4..).ok_or(CleanProblem::Unreadable)?;
        let body_abs = content_abs + 4;
        let mut items: Vec<(u64, [u8; 4], String)> = Vec::new();
        let mut locations: Vec<Location> = Vec::new();
        let mut idat: Option<(u64, &[u8])> = None;
        for (h, at) in children(body)? {
            let inner = &body[at + h.header as usize..at + h.size as usize];
            match &h.kind {
                b"iinf" => items = item_infos(inner)?,
                b"iloc" => locations = item_locations(inner).ok_or(CleanProblem::Unreadable)?,
                b"idat" => idat = Some((body_abs + (at as u64) + h.header, inner)),
                _ => {}
            }
        }
        for (id, kind, content_type) in items {
            let is_exif = &kind == b"Exif";
            let is_xmp = &kind == b"mime"
                && (content_type.contains("rdf+xml") || content_type.contains("xmp"));
            if !is_exif && !is_xmp {
                continue;
            }
            let name = if is_exif { "Exif" } else { "XMP" };
            let Some(loc) = locations.iter().find(|l| l.id == id) else {
                continue;
            };
            // Absolute file offset of each extent.
            let mut extents = Vec::new();
            for &(offset, length) in &loc.extents {
                let start = match loc.method {
                    0 => loc.base.checked_add(offset),
                    1 => idat.and_then(|(a, _)| a.checked_add(loc.base)?.checked_add(offset)),
                    _ => None,
                };
                match start {
                    Some(start) if length > 0 => extents.push((start, length)),
                    _ => {
                        self.add(
                            Group::Extras,
                            &format!("{name} stored elsewhere"),
                            "",
                            "meta",
                            Action::Report,
                        );
                        extents.clear();
                        break;
                    }
                }
            }
            let total: u64 = extents.iter().map(|e| e.1).sum();
            if extents.is_empty() || total > MAX_ITEM {
                continue;
            }
            let mut data = Vec::with_capacity(total as usize);
            for &(start, length) in &extents {
                data.extend(read_at(r, start, length)?);
            }
            let blank = if is_exif {
                if let Some(tiff_at) = data.get(0..4).map(|b| 4 + be(b) as usize)
                    && let Some(block) = data.get(tiff_at..)
                    && let Some(thumb) = tiff::read(block, "Exif", &mut self.findings)
                    && let Ok(inner) = jpeg::inspect(thumb.jpeg, "thumbnail ")
                {
                    self.findings.extend(inner);
                }
                let mut b = BLANK_EXIF.to_vec();
                b.resize(data.len(), 0);
                b.truncate(data.len());
                b
            } else {
                // An empty packet (a copy Vestige already cleaned) holds nothing.
                if !data.starts_with(BLANK_XMP) {
                    xmp::read(&data, "XMP", &mut self.findings);
                }
                blank_xmp(data.len())
            };
            let mut used = 0usize;
            for (start, length) in extents {
                let length = length as usize;
                self.patches.push(Patch {
                    offset: start,
                    bytes: blank[used..used + length].to_vec(),
                });
                used += length;
            }
        }
        Ok(())
    }
}

fn blank_xmp(len: usize) -> Vec<u8> {
    if len < BLANK_XMP.len() + XMP_END.len() {
        return vec![b' '; len];
    }
    let mut b = BLANK_XMP.to_vec();
    b.resize(len - XMP_END.len(), b' ');
    b.extend_from_slice(XMP_END);
    b
}

/// The items of a HEIC: id, type, MIME content type.
fn item_infos(iinf: &[u8]) -> Result<Vec<(u64, [u8; 4], String)>, CleanProblem> {
    let skip = if iinf.first() == Some(&0) { 6 } else { 8 };
    let mut out = Vec::new();
    for (h, at) in children(iinf.get(skip..).unwrap_or_default())? {
        let e = &iinf[skip + at + h.header as usize..skip + at + h.size as usize];
        if &h.kind != b"infe" {
            continue;
        }
        let (id, rest) = match e.first() {
            Some(2) => (e.get(4..6).map(be), e.get(8..)),
            Some(3) => (e.get(4..8).map(be), e.get(10..)),
            _ => continue,
        };
        let (Some(id), Some(rest)) = (id, rest) else {
            continue;
        };
        let Some(kind) = rest.get(0..4).and_then(|k| <[u8; 4]>::try_from(k).ok()) else {
            continue;
        };
        // After the type: the item name, then (for `mime`) the content type, NUL-terminated.
        let mut strings = rest[4..].split(|&b| b == 0);
        let _name = strings.next();
        let content_type = strings.next().map(printable).unwrap_or_default();
        out.push((id, kind, content_type.to_ascii_lowercase()));
    }
    Ok(out)
}

struct Location {
    id: u64,
    method: u64,
    base: u64,
    extents: Vec<(u64, u64)>,
}

/// The item location box (`iloc`), versions 0 to 2.
fn item_locations(iloc: &[u8]) -> Option<Vec<Location>> {
    let version = *iloc.first()?;
    let mut at = 4usize;
    let mut take = |n: usize| -> Option<u64> {
        if !matches!(n, 0 | 2 | 4 | 8) {
            return None;
        }
        let v = be(iloc.get(at..at + n)?);
        at += n;
        Some(v)
    };
    let sizes = take(2)?;
    let (offset_size, length_size) = ((sizes >> 12) as usize, (sizes >> 8 & 0xF) as usize);
    let (base_size, index_size) = ((sizes >> 4 & 0xF) as usize, (sizes & 0xF) as usize);
    let count = if version < 2 { take(2)? } else { take(4)? };
    let mut out = Vec::new();
    for _ in 0..count.min(10_000) {
        let id = if version < 2 { take(2)? } else { take(4)? };
        let method = if version == 1 || version == 2 {
            take(2)? & 0xF
        } else {
            0
        };
        take(2)?; // data reference index
        let base = take(base_size)?;
        let extent_count = take(2)?;
        let mut extents = Vec::new();
        for _ in 0..extent_count.min(10_000) {
            if (version == 1 || version == 2) && index_size > 0 {
                take(index_size)?;
            }
            extents.push((take(offset_size)?, take(length_size)?));
        }
        out.push(Location {
            id,
            method,
            base,
            extents,
        });
    }
    Some(out)
}

/// Sample files with made-up details (tests and demo mode): box structures from the specs,
/// with placeholder bytes where the video or image data would be.
pub(crate) mod samples {
    use crate::samples::{SAMPLE_AUTHOR, SAMPLE_LAT};

    /// The made-up position, as videos write it.
    pub const SAMPLE_ISO6709: &str = "+30.2550-040.3400+030.000/";
    /// Bytes standing for the video or image data: must come out unchanged.
    pub const MEDIA_DATA: &[u8] = b"MEDIA-DATA-MUST-STAY-UNCHANGED";

    fn bx(kind: &[u8], body: &[u8]) -> Vec<u8> {
        let mut out = ((body.len() + 8) as u32).to_be_bytes().to_vec();
        out.extend_from_slice(kind);
        out.extend_from_slice(body);
        out
    }

    fn cat(parts: &[Vec<u8>]) -> Vec<u8> {
        parts.concat()
    }

    /// Seconds since 1904 for 2001-02-03 04:05:06 UTC.
    const SAMPLE_TIME: u32 = 3_064_017_906;

    fn header_v0(kind: &[u8]) -> Vec<u8> {
        let mut b = vec![0, 0, 0, 0];
        b.extend_from_slice(&SAMPLE_TIME.to_be_bytes());
        b.extend_from_slice(&(SAMPLE_TIME + 60).to_be_bytes());
        b.resize(if kind == b"mvhd" { 100 } else { 84 }, 0);
        bx(kind, &b)
    }

    fn header_v1(kind: &[u8]) -> Vec<u8> {
        let mut b = vec![1, 0, 0, 0];
        b.extend_from_slice(&u64::from(SAMPLE_TIME).to_be_bytes());
        b.extend_from_slice(&u64::from(SAMPLE_TIME).to_be_bytes());
        b.resize(if kind == b"mvhd" { 112 } else { 96 }, 0);
        bx(kind, &b)
    }

    fn handler(kind: &[u8; 4]) -> Vec<u8> {
        let mut b = vec![0; 8];
        b.extend_from_slice(kind);
        b.extend_from_slice(&[0; 13]);
        bx(b"hdlr", &b)
    }

    fn qt_text(s: &str) -> Vec<u8> {
        let mut b = (s.len() as u16).to_be_bytes().to_vec();
        b.extend_from_slice(&[0x15, 0xC7]); // language code
        b.extend_from_slice(s.as_bytes());
        b
    }

    fn data(s: &str) -> Vec<u8> {
        let mut b = vec![0, 0, 0, 1, 0, 0, 0, 0];
        b.extend_from_slice(s.as_bytes());
        bx(b"data", &b)
    }

    fn track(media: &[u8; 4], v1: bool) -> Vec<u8> {
        let head = |k: &[u8]| if v1 { header_v1(k) } else { header_v0(k) };
        bx(
            b"trak",
            &cat(&[
                head(b"tkhd"),
                bx(b"mdia", &cat(&[head(b"mdhd"), handler(media)])),
            ]),
        )
    }

    fn xmp_uuid() -> Vec<u8> {
        let mut b = super::XMP_UUID.to_vec();
        b.extend_from_slice(crate::samples::SAMPLE_XMP.as_bytes());
        bx(b"uuid", &b)
    }

    /// An MP4 from a phone: GPS, camera, software, owner name (QuickTime and iTunes style),
    /// dates in every header, a timed metadata track, XMP.
    #[must_use]
    pub fn mp4() -> Vec<u8> {
        let udta = bx(
            b"udta",
            &cat(&[
                bx(b"\xA9xyz", &qt_text(SAMPLE_ISO6709)),
                bx(b"\xA9mak", &qt_text("ExampleCam")),
                bx(b"\xA9mod", &qt_text("X100")),
                bx(b"\xA9swr", &qt_text("ExampleEdit 1.0")),
                bx(
                    b"meta",
                    &cat(&[
                        vec![0, 0, 0, 0],
                        handler(b"mdir"),
                        bx(b"ilst", &bx(b"\xA9ART", &data(SAMPLE_AUTHOR))),
                    ]),
                ),
                vec![0, 0, 0, 0],
            ]),
        );
        let moov = bx(
            b"moov",
            &cat(&[
                header_v0(b"mvhd"),
                track(b"vide", false),
                track(b"meta", false),
                udta,
            ]),
        );
        cat(&[
            bx(b"ftyp", b"mp42\0\0\0\0mp42isom"),
            moov,
            xmp_uuid(),
            bx(b"mdat", MEDIA_DATA),
        ])
    }

    /// A MOV from a phone: QuickTime keys for location, make, model, software, date, author.
    #[must_use]
    pub fn mov() -> Vec<u8> {
        let names = [
            "com.apple.quicktime.location.ISO6709",
            "com.apple.quicktime.make",
            "com.apple.quicktime.model",
            "com.apple.quicktime.software",
            "com.apple.quicktime.creationdate",
            "com.apple.quicktime.author",
        ];
        let values = [
            SAMPLE_ISO6709,
            "ExampleCam",
            "X100",
            "ExampleEdit 1.0",
            "2001-02-03T04:05:06-0500",
            SAMPLE_AUTHOR,
        ];
        let mut keys = vec![0, 0, 0, 0];
        keys.extend_from_slice(&(names.len() as u32).to_be_bytes());
        for n in names {
            keys.extend_from_slice(&((n.len() + 8) as u32).to_be_bytes());
            keys.extend_from_slice(b"mdta");
            keys.extend_from_slice(n.as_bytes());
        }
        let items: Vec<Vec<u8>> = values
            .iter()
            .enumerate()
            .map(|(i, v)| bx(&((i + 1) as u32).to_be_bytes(), &data(v)))
            .collect();
        let meta = bx(
            b"meta",
            &cat(&[
                handler(b"mdta"),
                bx(b"keys", &keys),
                bx(b"ilst", &items.concat()),
            ]),
        );
        let moov = bx(
            b"moov",
            &cat(&[header_v1(b"mvhd"), track(b"vide", true), meta]),
        );
        cat(&[
            bx(b"ftyp", b"qt  \0\0\0\0qt  "),
            bx(b"wide", b""),
            bx(b"mdat", MEDIA_DATA),
            moov,
        ])
    }

    /// A HEIC photo: an image item (placeholder data), an Exif item with GPS and camera, an
    /// XMP item; all three located in `mdat` by `iloc`.
    #[must_use]
    pub fn heic() -> Vec<u8> {
        let mut exif = vec![0, 0, 0, 0];
        exif.extend(crate::samples::exif_block(SAMPLE_LAT));
        let xmp = crate::samples::SAMPLE_XMP.as_bytes();
        let infe = |id: u16, kind: &[u8; 4], ctype: &str| {
            let mut b = vec![2, 0, 0, 0];
            b.extend_from_slice(&id.to_be_bytes());
            b.extend_from_slice(&[0, 0]);
            b.extend_from_slice(kind);
            b.push(0);
            if !ctype.is_empty() {
                b.extend_from_slice(ctype.as_bytes());
                b.push(0);
            }
            bx(b"infe", &b)
        };
        let iinf = bx(
            b"iinf",
            &cat(&[
                vec![0, 0, 0, 0, 0, 3],
                infe(1, b"hvc1", ""),
                infe(2, b"Exif", ""),
                infe(3, b"mime", "application/rdf+xml"),
            ]),
        );
        let lengths = [MEDIA_DATA.len(), exif.len(), xmp.len()];
        let iloc_for = |start: u32| {
            let mut b = vec![1, 0, 0, 0, 0x44, 0x00, 0, 3];
            let mut offset = start;
            for (i, len) in lengths.iter().enumerate() {
                b.extend_from_slice(&((i + 1) as u16).to_be_bytes());
                b.extend_from_slice(&[0, 0, 0, 0, 0, 1]); // method 0, data ref 0, 1 extent
                b.extend_from_slice(&offset.to_be_bytes());
                b.extend_from_slice(&(*len as u32).to_be_bytes());
                offset += *len as u32;
            }
            bx(b"iloc", &b)
        };
        let ftyp = bx(b"ftyp", b"heic\0\0\0\0mif1heic");
        let meta_for = |start: u32| {
            bx(
                b"meta",
                &cat(&[
                    vec![0, 0, 0, 0],
                    handler(b"pict"),
                    bx(b"pitm", &[0, 0, 0, 0, 0, 1]),
                    iinf.clone(),
                    iloc_for(start),
                ]),
            )
        };
        let start = (ftyp.len() + meta_for(0).len() + 8) as u32;
        cat(&[
            ftyp,
            meta_for(start),
            bx(b"mdat", &cat(&[MEDIA_DATA.to_vec(), exif, xmp.to_vec()])),
        ])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn positions_and_dates_read_as_text() {
        assert_eq!(
            iso6709("+30.2550-040.3400+030.000/").as_deref(),
            Some("30.255000° N, 40.340000° W")
        );
        assert_eq!(
            iso6709("-33.8688+151.2093/").as_deref(),
            Some("33.868800° S, 151.209300° E")
        );
        assert_eq!(iso6709("nonsense"), None);
        assert_eq!(iso6709("+91.0+000.0/"), None);
        assert_eq!(date_1904(3_064_017_906), "2001-02-03 04:05:06 UTC");
        assert_eq!(date_1904(EPOCH_1904), "1970-01-01 00:00:00 UTC");
        assert_eq!(date_1904(5), "5 s");
    }

    #[test]
    fn brands_decide_the_format() {
        let ftyp = |b: &[u8]| {
            let mut v = ((b.len() + 8) as u32).to_be_bytes().to_vec();
            v.extend_from_slice(b"ftyp");
            v.extend_from_slice(b);
            v
        };
        assert_eq!(detect(&ftyp(b"isom\0\0\0\0isomiso2")), Some(Format::Mp4));
        assert_eq!(detect(&ftyp(b"qt  \0\0\0\0qt  ")), Some(Format::Mov));
        assert_eq!(detect(&ftyp(b"mif1\0\0\0\0mif1heic")), Some(Format::Heic));
        assert_eq!(detect(&ftyp(b"avif\0\0\0\0avifmif1")), None);
        assert_eq!(detect(&ftyp(b"abcd\0\0\0\0abcd")), None);
        assert_eq!(detect(b"\0\0\0\x08wide\0\0\0\x08mdat"), Some(Format::Mov));
        assert_eq!(detect(b"\0\0\0\x08abcd"), None);
    }

    #[test]
    fn hostile_boxes_are_refused_or_bounded() {
        use std::io::Cursor;
        for bytes in [
            // Size smaller than its header, size past the end, a child larger than its parent.
            b"\0\0\0\x04moov".to_vec(),
            b"\0\0\x10\0moov\0\0".to_vec(),
            b"\0\0\0\x10moov\0\0\0\x09udta".to_vec(),
            // A 64-bit size past the end.
            b"\0\0\0\x01moov\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF".to_vec(),
        ] {
            let len = bytes.len() as u64;
            assert!(scan(&mut Cursor::new(&bytes), len, Format::Mov).is_err());
        }
        // Deeply nested `trak` boxes stop at the depth limit instead of overflowing the stack.
        let mut nested = Vec::new();
        for _ in 0..200 {
            let mut b = ((nested.len() + 8) as u32).to_be_bytes().to_vec();
            b.extend_from_slice(b"trak");
            b.extend_from_slice(&nested);
            nested = b;
        }
        let mut moov = ((nested.len() + 8) as u32).to_be_bytes().to_vec();
        moov.extend_from_slice(b"moov");
        moov.extend_from_slice(&nested);
        let len = moov.len() as u64;
        assert!(scan(&mut Cursor::new(&moov), len, Format::Mov).is_err());
        // A huge declared `moov` is refused before anything is read.
        let mut big = b"\0\0\0\x01moov".to_vec();
        big.extend_from_slice(&(MAX_HEADER_BOX + 16).to_be_bytes());
        assert_eq!(
            scan(&mut Cursor::new(&big), MAX_HEADER_BOX + 16, Format::Mov).err(),
            Some(CleanProblem::TooBig)
        );
    }
}
