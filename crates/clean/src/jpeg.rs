//! JPEG (ITU T.81, JFIF, Exif 2.32 APP1): walks the segments, lists the metadata ones and copies
//! everything else byte for byte. The compressed image data is never decoded.
//!
//! Dropped: APP1 (Exif, XMP, extended XMP), APP3–APP13 and APP15 (IPTC/Photoshop, Ducky,
//! C2PA/JUMBF, maker data...), APP2 multi-picture data, JFIF extension thumbnails, comments,
//! and anything after the end-of-image marker. Kept: JFIF APP0, the APP2 ICC colour profile,
//! the APP14 Adobe marker (needed to decode some files) and every image segment.

use vestige_core::clean::{Action, CleanProblem, Finding, Group};

use crate::{push, tiff, xmp};

const EXIF: &[u8] = b"Exif\0\0";
const XMP: &[u8] = b"http://ns.adobe.com/xap/1.0/\0";
const XMP_EXT: &[u8] = b"http://ns.adobe.com/xmp/extension/\0";
const ICC: &[u8] = b"ICC_PROFILE\0";
const MPF: &[u8] = b"MPF\0";
const PHOTOSHOP: &[u8] = b"Photoshop 3.0\0";
const JFXX: &[u8] = b"JFXX\0";

/// One part of the file, as found.
enum Part<'a> {
    /// A marker segment: marker byte and payload (without the 2 length bytes).
    Segment(u8, &'a [u8]),
    /// Bytes copied as they are (SOI, entropy-coded data, restart markers, EOI).
    Raw(&'a [u8]),
    /// Bytes after EOI.
    Trailer(&'a [u8]),
}

fn parts(data: &[u8]) -> Result<Vec<Part<'_>>, CleanProblem> {
    if !data.starts_with(&[0xFF, 0xD8]) {
        return Err(CleanProblem::Unreadable);
    }
    let mut out = vec![Part::Raw(&data[..2])];
    let mut i = 2;
    let mut in_scan = false;
    while i < data.len() {
        if in_scan {
            // Entropy-coded data: runs until a marker other than stuffing (FF00), restarts
            // (FFD0–FFD7) or fill bytes (FFFF).
            let start = i;
            while i + 1 < data.len() {
                if data[i] == 0xFF && !matches!(data[i + 1], 0x00 | 0xD0..=0xD7 | 0xFF) {
                    break;
                }
                i += 1;
            }
            if i + 1 >= data.len() {
                return Err(CleanProblem::Unreadable);
            }
            out.push(Part::Raw(&data[start..i]));
            in_scan = false;
            continue;
        }
        if data[i] != 0xFF {
            return Err(CleanProblem::Unreadable);
        }
        let marker = *data.get(i + 1).ok_or(CleanProblem::Unreadable)?;
        match marker {
            0xFF => i += 1, // fill byte before a marker
            0xD9 => {
                out.push(Part::Raw(&data[i..i + 2]));
                if i + 2 < data.len() {
                    out.push(Part::Trailer(&data[i + 2..]));
                }
                return Ok(out);
            }
            0x01 | 0xD0..=0xD7 => {
                out.push(Part::Raw(&data[i..i + 2]));
                i += 2;
            }
            _ => {
                let len = usize::from(u16::from_be_bytes([
                    *data.get(i + 2).ok_or(CleanProblem::Unreadable)?,
                    *data.get(i + 3).ok_or(CleanProblem::Unreadable)?,
                ]));
                if len < 2 {
                    return Err(CleanProblem::Unreadable);
                }
                let payload = data
                    .get(i + 4..i + 2 + len)
                    .ok_or(CleanProblem::Unreadable)?;
                out.push(Part::Segment(marker, payload));
                i += 2 + len;
                if marker == 0xDA {
                    in_scan = true;
                }
            }
        }
    }
    // No end-of-image marker: refuse rather than guess.
    Err(CleanProblem::Unreadable)
}

/// Is this segment metadata Vestige removes?
fn removed(marker: u8, payload: &[u8]) -> bool {
    match marker {
        0xE0 => payload.starts_with(JFXX),
        0xE1 | 0xE3..=0xED | 0xEF | 0xFE => true,
        0xE2 => !payload.starts_with(ICC),
        _ => false,
    }
}

/// What a JPEG reveals. `prefix` names where it sits (empty for the file itself,
/// "thumbnail " for an Exif thumbnail).
pub(crate) fn inspect(data: &[u8], prefix: &str) -> Result<Vec<Finding>, CleanProblem> {
    let mut out = Vec::new();
    let mut extended_xmp = Vec::new();
    for part in parts(data)? {
        match part {
            Part::Segment(0xE1, p) if p.starts_with(EXIF) => {
                let location = format!("{prefix}Exif");
                if let Some(thumb) = tiff::read(&p[EXIF.len()..], &location, &mut out)
                    && prefix.is_empty()
                {
                    // A thumbnail is a JPEG of its own and may carry its own Exif and GPS.
                    if let Ok(inner) = inspect(thumb.jpeg, "thumbnail ") {
                        out.extend(inner);
                    }
                }
            }
            Part::Segment(0xE1, p) if p.starts_with(XMP) => {
                xmp::read(&p[XMP.len()..], &format!("{prefix}XMP"), &mut out)
            }
            Part::Segment(0xE1, p) if p.starts_with(XMP_EXT) => {
                extended_xmp.extend_from_slice(p.get(XMP_EXT.len() + 40..).unwrap_or_default())
            }
            Part::Segment(0xE2, p) if p.starts_with(ICC) => {
                push(
                    &mut out,
                    Group::Colour,
                    "ICC_PROFILE",
                    &icc_name(p.get(ICC.len() + 2..).unwrap_or_default()),
                    &format!("{prefix}APP2"),
                    Action::Keep,
                );
            }
            Part::Segment(0xE2, p) if p.starts_with(MPF) => {
                push(
                    &mut out,
                    Group::Thumbnail,
                    "MPF",
                    "other images stored after this one",
                    &format!("{prefix}APP2"),
                    Action::Remove,
                );
            }
            Part::Segment(0xED, p) if p.starts_with(PHOTOSHOP) => iptc(p, prefix, &mut out),
            Part::Segment(0xEB, p) => push(
                &mut out,
                Group::Software,
                "JUMBF (C2PA)",
                &format!("content credentials, {} bytes", p.len()),
                &format!("{prefix}APP11"),
                Action::Remove,
            ),
            Part::Segment(0xFE, p) => push(
                &mut out,
                Group::Comments,
                "COM",
                &String::from_utf8_lossy(p),
                &format!("{prefix}comment"),
                Action::Remove,
            ),
            Part::Segment(0xE0, p) if p.starts_with(JFXX) => push(
                &mut out,
                Group::Thumbnail,
                "JFXX",
                &format!("{} bytes", p.len()),
                &format!("{prefix}APP0"),
                Action::Remove,
            ),
            Part::Segment(m, p) if removed(m, p) => {
                let name = format!("APP{}", m - 0xE0);
                let label = String::from_utf8_lossy(
                    &p[..p.iter().position(|b| *b == 0).unwrap_or(0).min(40)],
                )
                .into_owned();
                let value = if label.is_empty() {
                    format!("{} bytes", p.len())
                } else {
                    format!("{label}, {} bytes", p.len())
                };
                push(
                    &mut out,
                    Group::Extras,
                    &name,
                    &value,
                    &format!("{prefix}{name}"),
                    Action::Remove,
                );
            }
            Part::Trailer(t) if t.iter().any(|b| *b != 0) => {
                push(
                    &mut out,
                    Group::Extras,
                    "Data after the image",
                    &format!("{} bytes", t.len()),
                    &format!("{prefix}end of file"),
                    Action::Remove,
                );
            }
            _ => {}
        }
    }
    if !extended_xmp.is_empty() {
        xmp::read(&extended_xmp, &format!("{prefix}extended XMP"), &mut out);
    }
    Ok(out)
}

/// The clean bytes: every removed segment and the trailer left out, the rest copied.
pub(crate) fn clean(data: &[u8]) -> Result<Vec<u8>, CleanProblem> {
    let mut out = Vec::with_capacity(data.len());
    for part in parts(data)? {
        match part {
            Part::Segment(m, p) if removed(m, p) => {}
            Part::Segment(m, p) => {
                out.extend_from_slice(&[0xFF, m]);
                out.extend_from_slice(
                    &u16::try_from(p.len() + 2)
                        .map_err(|_| CleanProblem::Unreadable)?
                        .to_be_bytes(),
                );
                out.extend_from_slice(p);
            }
            Part::Raw(r) => out.extend_from_slice(r),
            Part::Trailer(_) => {}
        }
    }
    Ok(out)
}

/// The profile's description is not parsed: its size and device class are enough to show.
fn icc_name(profile: &[u8]) -> String {
    let class = profile
        .get(12..16)
        .map(String::from_utf8_lossy)
        .unwrap_or_default();
    format!("colour profile ({} bytes, class {class})", profile.len())
}

/// IPTC records inside Photoshop's APP13 (8BIM resource 0x0404): a few named datasets.
fn iptc(payload: &[u8], prefix: &str, out: &mut Vec<Finding>) {
    let location = format!("{prefix}IPTC");
    let mut i = PHOTOSHOP.len();
    let mut any = false;
    while i + 12 <= payload.len() && &payload[i..i + 4] == b"8BIM" {
        let id = u16::from_be_bytes([payload[i + 4], payload[i + 5]]);
        let name_len = usize::from(payload[i + 6]);
        let mut j = i + 7 + name_len;
        if (name_len + 1) % 2 == 1 {
            j += 1;
        }
        let Some(size) = payload
            .get(j..j + 4)
            .map(|b| u32::from_be_bytes([b[0], b[1], b[2], b[3]]) as usize)
        else {
            break;
        };
        let Some(data) = payload.get(j + 4..j + 4 + size) else {
            break;
        };
        if id == 0x0404 {
            let mut k = 0;
            while k + 5 <= data.len() && data[k] == 0x1C {
                let (record, dataset) = (data[k + 1], data[k + 2]);
                let len = usize::from(u16::from_be_bytes([data[k + 3], data[k + 4]]));
                let Some(value) = data.get(k + 5..k + 5 + len) else {
                    break;
                };
                if record == 2 {
                    let (group, name) = match dataset {
                        80 | 85 | 116 | 122 => (Group::People, "By-line / credit"),
                        90 | 92 | 95 | 100 | 101 => (Group::Place, "City / location / country"),
                        55 | 60 | 62 | 63 => (Group::Dates, "Date / time"),
                        25 | 105 | 120 | 5 => (Group::Comments, "Keywords / caption / title"),
                        _ => (Group::Extras, "IPTC field"),
                    };
                    push(
                        out,
                        group,
                        &format!("{name} (2:{dataset})"),
                        &String::from_utf8_lossy(value),
                        &location,
                        Action::Remove,
                    );
                    any = true;
                }
                k += 5 + len;
            }
        }
        i = j + 4 + size + size % 2;
    }
    if !any {
        push(
            out,
            Group::Extras,
            "Photoshop",
            &format!("{} bytes", payload.len()),
            &location,
            Action::Remove,
        );
    }
}
