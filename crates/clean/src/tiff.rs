//! Exif reader (TIFF 6.0 structure, Exif 2.32 tags), only to *show* what an Exif block holds.
//! Cleaning never edits Exif: the whole block is dropped. Bounded: offsets checked, each IFD read
//! once, at most `MAX_IFDS` IFDs and `MAX_ENTRIES` entries each.

use std::collections::HashSet;

use vestige_core::clean::{Action, Finding, Group};

use crate::push;

const MAX_IFDS: usize = 12;
const MAX_ENTRIES: usize = 1000;

#[derive(Clone, Copy)]
struct Reader<'a> {
    data: &'a [u8],
    little: bool,
}

impl<'a> Reader<'a> {
    fn u16(&self, at: usize) -> Option<u16> {
        let b = self.data.get(at..at.checked_add(2)?)?;
        Some(if self.little {
            u16::from_le_bytes([b[0], b[1]])
        } else {
            u16::from_be_bytes([b[0], b[1]])
        })
    }
    fn u32(&self, at: usize) -> Option<u32> {
        let b = self.data.get(at..at.checked_add(4)?)?;
        let a = [b[0], b[1], b[2], b[3]];
        Some(if self.little {
            u32::from_le_bytes(a)
        } else {
            u32::from_be_bytes(a)
        })
    }
    fn bytes(&self, at: usize, len: usize) -> Option<&'a [u8]> {
        self.data.get(at..at.checked_add(len)?)
    }
}

/// Which IFD an entry came from (decides the tag table).
#[derive(Clone, Copy, PartialEq, Eq)]
enum Ifd {
    Main,
    Exif,
    Gps,
    Interop,
    Thumb,
}

/// A thumbnail found in IFD1 (offset and length inside the TIFF block).
pub(crate) struct Thumbnail<'a> {
    pub(crate) jpeg: &'a [u8],
}

/// Reads the Exif block (starting at the TIFF header) and adds its findings. Returns the
/// embedded thumbnail, if any, so the caller can read its own metadata too.
pub(crate) fn read<'a>(
    tiff: &'a [u8],
    location: &str,
    out: &mut Vec<Finding>,
) -> Option<Thumbnail<'a>> {
    let little = match tiff.get(0..4)? {
        [b'I', b'I', 42, 0] => true,
        [b'M', b'M', 0, 42] => false,
        _ => return None,
    };
    let r = Reader { data: tiff, little };
    let mut seen = HashSet::new();
    let mut queue = vec![(r.u32(4)? as usize, Ifd::Main)];
    let mut gps = Gps::default();
    let mut thumb = (None, None);
    while let Some((offset, kind)) = queue.pop() {
        if seen.len() >= MAX_IFDS || !seen.insert(offset) {
            continue;
        }
        let Some(count) = r.u16(offset) else { continue };
        let count = usize::from(count).min(MAX_ENTRIES);
        for i in 0..count {
            let at = offset + 2 + i * 12;
            let (Some(tag), Some(ty), Some(n)) = (r.u16(at), r.u16(at + 2), r.u32(at + 4)) else {
                break;
            };
            let Some(size) = type_size(ty).and_then(|s| s.checked_mul(n as usize)) else {
                continue;
            };
            let value_at = if size <= 4 {
                at + 8
            } else {
                let Some(o) = r.u32(at + 8) else { continue };
                o as usize
            };
            let Some(raw) = r.bytes(value_at, size) else {
                continue;
            };
            match (kind, tag) {
                (Ifd::Main | Ifd::Thumb, 0x8769) => {
                    queue.extend(r.u32(value_at).map(|o| (o as usize, Ifd::Exif)))
                }
                (Ifd::Main | Ifd::Thumb, 0x8825) => {
                    queue.extend(r.u32(value_at).map(|o| (o as usize, Ifd::Gps)))
                }
                (Ifd::Exif, 0xA005) => {
                    queue.extend(r.u32(value_at).map(|o| (o as usize, Ifd::Interop)))
                }
                (Ifd::Thumb, 0x0201) => thumb.0 = r.u32(value_at),
                (Ifd::Thumb, 0x0202) => thumb.1 = r.u32(value_at),
                _ => {
                    let text = if (0x9C9B..=0x9C9F).contains(&tag) {
                        xp_text(raw)
                    } else {
                        format_value(&r, ty, n as usize, raw)
                    };
                    if kind == Ifd::Gps {
                        gps.take(tag, ty, raw, &r);
                    }
                    let (group, name) = describe(kind, tag);
                    let shown = if tag == 0x927C && kind == Ifd::Exif {
                        format!("{} bytes", raw.len())
                    } else {
                        text
                    };
                    push(out, group, &name, &shown, location, Action::Remove);
                }
            }
        }
        // IFD0's "next" is IFD1, the thumbnail's IFD.
        if kind == Ifd::Main
            && let Some(next) = r.u32(offset + 2 + count * 12)
            && next != 0
        {
            queue.push((next as usize, Ifd::Thumb));
        }
    }
    if let Some(place) = gps.decimal() {
        push(
            out,
            Group::Place,
            "GPS position",
            &place,
            location,
            Action::Remove,
        );
    }
    let (Some(start), Some(len)) = thumb else {
        return None;
    };
    let jpeg = r.bytes(start as usize, len as usize)?;
    push(
        out,
        Group::Thumbnail,
        "JPEGInterchangeFormat",
        &format!("{} bytes", jpeg.len()),
        location,
        Action::Remove,
    );
    Some(Thumbnail { jpeg })
}

fn type_size(ty: u16) -> Option<usize> {
    Some(match ty {
        1 | 2 | 6 | 7 => 1,
        3 | 8 => 2,
        4 | 9 | 11 => 4,
        5 | 10 | 12 => 8,
        _ => return None,
    })
}

fn format_value(r: &Reader<'_>, ty: u16, n: usize, raw: &[u8]) -> String {
    let n = n.min(64);
    match ty {
        2 => {
            String::from_utf8_lossy(raw.split(|b| *b == 0).next().unwrap_or_default()).into_owned()
        }
        1 | 6 => raw
            .iter()
            .take(n)
            .map(u8::to_string)
            .collect::<Vec<_>>()
            .join(" "),
        3 | 8 => (0..n)
            .filter_map(|i| r_at(r, raw, i * 2, 2))
            .collect::<Vec<_>>()
            .join(" "),
        4 | 9 => (0..n)
            .filter_map(|i| r_at(r, raw, i * 4, 4))
            .collect::<Vec<_>>()
            .join(" "),
        5 | 10 => (0..n)
            .filter_map(|i| {
                let a = sub_u32(r, raw, i * 8)?;
                let b = sub_u32(r, raw, i * 8 + 4)?;
                Some(if b == 0 {
                    "0".to_owned()
                } else if b == 1 {
                    a.to_string()
                } else {
                    format!("{a}/{b}")
                })
            })
            .collect::<Vec<_>>()
            .join(" "),
        7 => {
            // Windows XP tags are UTF-16LE; UserComment starts with an 8-byte charset code.
            let printable = raw
                .iter()
                .filter(|b| b.is_ascii_graphic() || **b == b' ')
                .count();
            if !raw.is_empty() && printable * 2 >= raw.len() {
                String::from_utf8_lossy(raw).into_owned()
            } else {
                format!("{} bytes", raw.len())
            }
        }
        _ => format!("{} bytes", raw.len()),
    }
}

fn r_at(r: &Reader<'_>, raw: &[u8], at: usize, len: usize) -> Option<String> {
    let sub = Reader {
        data: raw,
        little: r.little,
    };
    if len == 2 {
        sub.u16(at).map(|v| v.to_string())
    } else {
        sub.u32(at).map(|v| v.to_string())
    }
}

fn sub_u32(r: &Reader<'_>, raw: &[u8], at: usize) -> Option<u32> {
    Reader {
        data: raw,
        little: r.little,
    }
    .u32(at)
}

/// Windows XP tags (0x9C9B–0x9C9F) hold UTF-16LE text.
fn xp_text(raw: &[u8]) -> String {
    let units: Vec<u16> = raw
        .as_chunks::<2>()
        .0
        .iter()
        .map(|c| u16::from_le_bytes([c[0], c[1]]))
        .take_while(|u| *u != 0)
        .collect();
    String::from_utf16_lossy(&units)
}

fn describe(kind: Ifd, tag: u16) -> (Group, String) {
    let named = |g: Group, n: &str| (g, n.to_owned());
    match (kind, tag) {
        (Ifd::Gps, t) => (Group::Place, gps_name(t)),
        (_, 0x010F) => named(Group::Device, "Make"),
        (_, 0x0110) => named(Group::Device, "Model"),
        (_, 0x0131) => named(Group::Software, "Software"),
        (_, 0x0132) => named(Group::Dates, "DateTime"),
        (_, 0x013B) => named(Group::People, "Artist"),
        (_, 0x8298) => named(Group::People, "Copyright"),
        (_, 0x010E) => named(Group::Comments, "ImageDescription"),
        (_, 0x9C9B) => named(Group::Comments, "XPTitle"),
        (_, 0x9C9C) => named(Group::Comments, "XPComment"),
        (_, 0x9C9D) => named(Group::People, "XPAuthor"),
        (_, 0x9C9E) => named(Group::Comments, "XPKeywords"),
        (_, 0x9C9F) => named(Group::Comments, "XPSubject"),
        (_, 0x9003) => named(Group::Dates, "DateTimeOriginal"),
        (_, 0x9004) => named(Group::Dates, "DateTimeDigitized"),
        (_, 0x9010..=0x9012) => named(Group::Dates, "OffsetTime"),
        (_, 0x9290..=0x9292) => named(Group::Dates, "SubSecTime"),
        (_, 0xA430) => named(Group::People, "CameraOwnerName"),
        (_, 0xA431) => named(Group::Device, "BodySerialNumber"),
        (_, 0xA432) => named(Group::Device, "LensSpecification"),
        (_, 0xA433) => named(Group::Device, "LensMake"),
        (_, 0xA434) => named(Group::Device, "LensModel"),
        (_, 0xA435) => named(Group::Device, "LensSerialNumber"),
        (_, 0x927C) => named(Group::Device, "MakerNote"),
        (_, 0x9286) => named(Group::Comments, "UserComment"),
        (_, 0xA420) => named(Group::Device, "ImageUniqueID"),
        (Ifd::Thumb, t) => (Group::Thumbnail, format!("Thumbnail tag 0x{t:04X}")),
        (_, t) => (Group::Device, format!("Exif tag 0x{t:04X}")),
    }
}

fn gps_name(tag: u16) -> String {
    match tag {
        0 => "GPSVersionID".into(),
        1 => "GPSLatitudeRef".into(),
        2 => "GPSLatitude".into(),
        3 => "GPSLongitudeRef".into(),
        4 => "GPSLongitude".into(),
        5 => "GPSAltitudeRef".into(),
        6 => "GPSAltitude".into(),
        7 => "GPSTimeStamp".into(),
        0x1D => "GPSDateStamp".into(),
        t => format!("GPS tag 0x{t:04X}"),
    }
}

/// Collects the latitude and longitude to show one decimal position.
#[derive(Default)]
struct Gps {
    lat: Option<f64>,
    lat_ref: Option<u8>,
    lon: Option<f64>,
    lon_ref: Option<u8>,
}

impl Gps {
    fn take(&mut self, tag: u16, ty: u16, raw: &[u8], r: &Reader<'_>) {
        match (tag, ty) {
            (1, 2) => self.lat_ref = raw.first().copied(),
            (3, 2) => self.lon_ref = raw.first().copied(),
            (2, 5) => self.lat = dms(r, raw),
            (4, 5) => self.lon = dms(r, raw),
            _ => {}
        }
    }

    fn decimal(&self) -> Option<String> {
        let (lat, lon) = (self.lat?, self.lon?);
        let ns = if self.lat_ref == Some(b'S') { 'S' } else { 'N' };
        let ew = if self.lon_ref == Some(b'W') { 'W' } else { 'E' };
        Some(format!("{lat:.6}° {ns}, {lon:.6}° {ew}"))
    }
}

fn dms(r: &Reader<'_>, raw: &[u8]) -> Option<f64> {
    let part = |i: usize| -> Option<f64> {
        let a = f64::from(sub_u32(r, raw, i * 8)?);
        let b = f64::from(sub_u32(r, raw, i * 8 + 4)?);
        (b != 0.0).then(|| a / b)
    };
    Some(part(0)? + part(1).unwrap_or(0.0) / 60.0 + part(2).unwrap_or(0.0) / 3600.0)
}
