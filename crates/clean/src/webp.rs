//! WebP (RIFF container, Google's "WebP Container Specification"): drops the `EXIF` and `XMP `
//! chunks, clears their flags in `VP8X` and fixes the RIFF size. Image chunks are copied byte
//! for byte; unknown chunks are kept and shown.

use vestige_core::clean::{Action, CleanProblem, Finding, Group};

use crate::{push, tiff, xmp};

/// `VP8X` flag bits.
const FLAG_EXIF: u8 = 0x08;
const FLAG_XMP: u8 = 0x04;
const KNOWN: [&[u8; 4]; 8] = [
    b"VP8 ", b"VP8L", b"VP8X", b"ALPH", b"ANIM", b"ANMF", b"ICCP", b"FRGM",
];

struct Chunk<'a> {
    kind: [u8; 4],
    data: &'a [u8],
}

fn chunks(data: &[u8]) -> Result<Vec<Chunk<'_>>, CleanProblem> {
    if data.len() < 12 || &data[0..4] != b"RIFF" || &data[8..12] != b"WEBP" {
        return Err(CleanProblem::Unreadable);
    }
    let riff = u32::from_le_bytes([data[4], data[5], data[6], data[7]]) as usize;
    let end = riff
        .checked_add(8)
        .filter(|e| *e <= data.len())
        .ok_or(CleanProblem::Unreadable)?;
    let mut out = Vec::new();
    let mut i = 12;
    while i < end {
        let head = data.get(i..i + 8).ok_or(CleanProblem::Unreadable)?;
        let len = u32::from_le_bytes([head[4], head[5], head[6], head[7]]) as usize;
        let body = data
            .get(i + 8..i + 8 + len)
            .filter(|_| i + 8 + len <= end)
            .ok_or(CleanProblem::Unreadable)?;
        out.push(Chunk {
            kind: [head[0], head[1], head[2], head[3]],
            data: body,
        });
        i += 8 + len + (len & 1);
    }
    if out.is_empty() {
        return Err(CleanProblem::Unreadable);
    }
    Ok(out)
}

pub(crate) fn inspect(data: &[u8]) -> Result<Vec<Finding>, CleanProblem> {
    let mut out = Vec::new();
    for c in chunks(data)? {
        match &c.kind {
            b"EXIF" => {
                // Some writers keep the "Exif\0\0" prefix.
                let tiff_data = c.data.strip_prefix(b"Exif\0\0").unwrap_or(c.data);
                if let Some(thumb) = tiff::read(tiff_data, "EXIF", &mut out)
                    && let Ok(inner) = crate::jpeg::inspect(thumb.jpeg, "thumbnail ")
                {
                    out.extend(inner);
                }
            }
            b"XMP " => xmp::read(c.data, "XMP", &mut out),
            b"ICCP" => push(
                &mut out,
                Group::Colour,
                "ICCP",
                &format!("colour profile, {} bytes", c.data.len()),
                "ICCP",
                Action::Keep,
            ),
            k if !KNOWN.contains(&k) => {
                let kind = String::from_utf8_lossy(k).into_owned();
                push(
                    &mut out,
                    Group::Extras,
                    &kind,
                    &format!("{} bytes", c.data.len()),
                    &kind,
                    Action::Report,
                );
            }
            _ => {}
        }
    }
    Ok(out)
}

pub(crate) fn clean(data: &[u8]) -> Result<Vec<u8>, CleanProblem> {
    let mut body = Vec::with_capacity(data.len());
    for c in chunks(data)?
        .into_iter()
        .filter(|c| &c.kind != b"EXIF" && &c.kind != b"XMP ")
    {
        body.extend_from_slice(&c.kind);
        body.extend_from_slice(
            &u32::try_from(c.data.len())
                .map_err(|_| CleanProblem::Unreadable)?
                .to_le_bytes(),
        );
        let start = body.len();
        body.extend_from_slice(c.data);
        if &c.kind == b"VP8X"
            && let Some(flags) = body.get_mut(start)
        {
            *flags &= !(FLAG_EXIF | FLAG_XMP);
        }
        if c.data.len() & 1 == 1 {
            body.push(0);
        }
    }
    let mut out = Vec::with_capacity(body.len() + 12);
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(
        &u32::try_from(body.len() + 4)
            .map_err(|_| CleanProblem::Unreadable)?
            .to_le_bytes(),
    );
    out.extend_from_slice(b"WEBP");
    out.extend_from_slice(&body);
    Ok(out)
}
