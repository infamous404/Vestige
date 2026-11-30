//! PNG (ISO/IEC 15948): walks the chunks, checks every CRC, lists the metadata chunks and copies
//! the others byte for byte. Dropped: text chunks (`tEXt`, `zTXt`, `iTXt`, XMP included), `eXIf`,
//! `tIME`, C2PA `caBX`, every other ancillary chunk Vestige does not know, and data after
//! `IEND`. Kept: the critical chunks, colour chunks, `pHYs`, transparency, and the APNG
//! animation chunks.

use std::io::Read as _;

use vestige_core::clean::{Action, CleanProblem, Finding, Group};

use crate::crc::crc32;
use crate::{push, tiff, xmp};

const SIGNATURE: &[u8] = &[0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A];
/// Ancillary chunks kept because they change how the image looks or plays.
const KEEP: [&[u8; 4]; 16] = [
    b"gAMA", b"cHRM", b"sRGB", b"iCCP", b"sBIT", b"pHYs", b"bKGD", b"hIST", b"tRNS", b"sPLT",
    b"cICP", b"mDCV", b"cLLI", b"acTL", b"fcTL", b"fdAT",
];
/// Largest inflated text Vestige reads, to show it.
const MAX_TEXT: u64 = 1024 * 1024;

struct Chunk<'a> {
    kind: [u8; 4],
    data: &'a [u8],
    /// The whole chunk as stored (length, type, data, CRC).
    raw: &'a [u8],
}

/// Chunks up to and including `IEND`, and whether something follows it.
fn chunks(data: &[u8]) -> Result<(Vec<Chunk<'_>>, usize), CleanProblem> {
    if !data.starts_with(SIGNATURE) {
        return Err(CleanProblem::Unreadable);
    }
    let mut out = Vec::new();
    let mut i = SIGNATURE.len();
    loop {
        let head = data.get(i..i + 8).ok_or(CleanProblem::Unreadable)?;
        let len = u32::from_be_bytes([head[0], head[1], head[2], head[3]]) as usize;
        let kind = [head[4], head[5], head[6], head[7]];
        let end = i
            .checked_add(12)
            .and_then(|v| v.checked_add(len))
            .ok_or(CleanProblem::Unreadable)?;
        let raw = data.get(i..end).ok_or(CleanProblem::Unreadable)?;
        let body = &raw[8..8 + len];
        let stored = u32::from_be_bytes([raw[8 + len], raw[9 + len], raw[10 + len], raw[11 + len]]);
        if crc32(&[&kind, body]) != stored {
            return Err(CleanProblem::Unreadable);
        }
        out.push(Chunk {
            kind,
            data: body,
            raw,
        });
        i = end;
        if &kind == b"IEND" {
            return Ok((out, data.len() - i));
        }
    }
}

fn removed(kind: &[u8; 4]) -> bool {
    // Lowercase first letter = ancillary (not needed to show the image).
    kind[0].is_ascii_lowercase() && !KEEP.contains(&kind)
}

fn inflate(data: &[u8]) -> Option<Vec<u8>> {
    let mut out = Vec::new();
    flate2::read::ZlibDecoder::new(data)
        .take(MAX_TEXT)
        .read_to_end(&mut out)
        .ok()?;
    Some(out)
}

fn latin1(b: &[u8]) -> String {
    b.iter().map(|c| char::from(*c)).collect()
}

pub(crate) fn inspect(data: &[u8]) -> Result<Vec<Finding>, CleanProblem> {
    let (chunks, trailing) = chunks(data)?;
    let mut out = Vec::new();
    for c in &chunks {
        let kind = String::from_utf8_lossy(&c.kind).into_owned();
        match &c.kind {
            b"tEXt" | b"zTXt" | b"iTXt" => text_chunk(c, &kind, &mut out),
            b"eXIf" => {
                if let Some(thumb) = tiff::read(c.data, "eXIf", &mut out)
                    && let Ok(inner) = crate::jpeg::inspect(thumb.jpeg, "thumbnail ")
                {
                    out.extend(inner);
                }
            }
            b"tIME" if c.data.len() == 7 => {
                let d = c.data;
                let value = format!(
                    "{:04}-{:02}-{:02} {:02}:{:02}:{:02}",
                    u16::from_be_bytes([d[0], d[1]]),
                    d[2],
                    d[3],
                    d[4],
                    d[5],
                    d[6]
                );
                push(
                    &mut out,
                    Group::Dates,
                    "tIME",
                    &value,
                    "tIME",
                    Action::Remove,
                );
            }
            b"caBX" => push(
                &mut out,
                Group::Software,
                "caBX (C2PA)",
                &format!("content credentials, {} bytes", c.data.len()),
                "caBX",
                Action::Remove,
            ),
            b"iCCP" => {
                let name = latin1(c.data.split(|b| *b == 0).next().unwrap_or_default());
                push(&mut out, Group::Colour, "iCCP", &name, "iCCP", Action::Keep);
            }
            k if removed(k) => push(
                &mut out,
                Group::Extras,
                &kind,
                &format!("{} bytes", c.data.len()),
                &kind,
                Action::Remove,
            ),
            _ => {}
        }
    }
    if trailing > 0 {
        push(
            &mut out,
            Group::Extras,
            "Data after the image",
            &format!("{trailing} bytes"),
            "end of file",
            Action::Remove,
        );
    }
    Ok(out)
}

fn text_chunk(c: &Chunk<'_>, kind: &str, out: &mut Vec<Finding>) {
    let mut parts = c.data.splitn(2, |b| *b == 0);
    let keyword = latin1(parts.next().unwrap_or_default());
    let rest = parts.next().unwrap_or_default();
    let text: Option<Vec<u8>> = match &c.kind {
        b"tEXt" => Some(rest.to_vec()),
        b"zTXt" => rest.split_first().and_then(|(_, z)| inflate(z)),
        _ => {
            // iTXt: compression flag, method, language\0, translated keyword\0, text.
            let (flag, after) = rest.split_first().map_or((0, &[][..]), |(f, a)| (*f, a));
            let after = after.get(1..).unwrap_or_default();
            let mut fields = after.splitn(3, |b| *b == 0);
            let _lang = fields.next();
            let _translated = fields.next();
            let body = fields.next().unwrap_or_default();
            if flag == 1 {
                inflate(body)
            } else {
                Some(body.to_vec())
            }
        }
    };
    let Some(text) = text else {
        push(
            out,
            Group::Extras,
            kind,
            &format!("{keyword}: compressed text Vestige could not read"),
            kind,
            Action::Remove,
        );
        return;
    };
    if keyword == "XML:com.adobe.xmp" {
        xmp::read(&text, "XMP (iTXt)", out);
        return;
    }
    let value = if c.kind == *b"tEXt" || c.kind == *b"zTXt" {
        latin1(&text)
    } else {
        String::from_utf8_lossy(&text).into_owned()
    };
    let group = match keyword.to_ascii_lowercase().as_str() {
        "author" | "copyright" => Group::People,
        "software" | "source" => Group::Software,
        "creation time" => Group::Dates,
        "title" | "description" | "comment" | "disclaimer" | "warning" => Group::Comments,
        _ => Group::Extras,
    };
    push(
        out,
        group,
        &format!("{kind} {keyword}"),
        &value,
        kind,
        Action::Remove,
    );
}

pub(crate) fn clean(data: &[u8]) -> Result<Vec<u8>, CleanProblem> {
    let (chunks, _) = chunks(data)?;
    let mut out = Vec::with_capacity(data.len());
    out.extend_from_slice(SIGNATURE);
    for c in chunks.iter().filter(|c| !removed(&c.kind)) {
        out.extend_from_slice(c.raw);
    }
    Ok(out)
}
