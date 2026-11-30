//! PDF (ISO 32000): shows the document information, every XMP metadata stream (catalog, pages,
//! images), Photoshop/Illustrator data, the file identifiers and the older versions kept by
//! incremental updates. Cleaning removes those and **writes a completely new file** with only
//! the objects still in use, so older versions are gone. Attached files, annotations, forms and
//! scripts are only reported: removing them changes the document. Password-protected files are
//! refused. Parsing and writing use `lopdf` (owner-approved, 2026-11-30).

use lopdf::{Dictionary, Document, Object};
use vestige_core::clean::{Action, CleanProblem, Finding, Group};

use crate::{push, xmp};

/// Largest metadata stream Vestige inflates to show.
const MAX_STREAM: usize = 4 * 1024 * 1024;

fn load(bytes: &[u8]) -> Result<Document, CleanProblem> {
    let encrypted = || bytes.windows(8).any(|w| w == b"/Encrypt");
    let doc = Document::load_mem(bytes).map_err(|_| {
        if encrypted() {
            CleanProblem::Encrypted
        } else {
            CleanProblem::Unreadable
        }
    })?;
    if doc.is_encrypted()
        || doc.trailer.get(b"Encrypt").is_ok()
        || encrypted() && doc.trailer.has(b"Encrypt")
    {
        return Err(CleanProblem::Encrypted);
    }
    Ok(doc)
}

/// Text of a PDF string (UTF-16BE with a byte-order mark, else PDFDocEncoding, read as Latin-1).
fn text(o: &Object) -> String {
    match o {
        Object::String(b, _) => {
            if let Some(rest) = b.strip_prefix(&[0xFE, 0xFF]) {
                let units: Vec<u16> = rest
                    .as_chunks::<2>()
                    .0
                    .iter()
                    .map(|c| u16::from_be_bytes([c[0], c[1]]))
                    .collect();
                String::from_utf16_lossy(&units)
            } else {
                b.iter().map(|c| char::from(*c)).collect()
            }
        }
        Object::Name(n) => String::from_utf8_lossy(n).into_owned(),
        Object::Integer(i) => i.to_string(),
        Object::Real(r) => r.to_string(),
        Object::Boolean(b) => b.to_string(),
        Object::Reference((n, g)) => format!("{n} {g} R"),
        _ => String::new(),
    }
}

fn deref<'a>(doc: &'a Document, o: &'a Object) -> Option<&'a Object> {
    match o {
        Object::Reference(id) => doc.get_object(*id).ok(),
        other => Some(other),
    }
}

fn dicts(doc: &Document) -> impl Iterator<Item = (u32, &Dictionary)> {
    doc.objects.iter().filter_map(|((n, _), o)| match o {
        Object::Dictionary(d) => Some((*n, d)),
        Object::Stream(s) => Some((*n, &s.dict)),
        _ => None,
    })
}

fn is_name(d: &Dictionary, key: &[u8], value: &[u8]) -> bool {
    matches!(d.get(key), Ok(Object::Name(n)) if n == value)
}

pub(crate) fn inspect(bytes: &[u8]) -> Result<Vec<Finding>, CleanProblem> {
    let doc = load(bytes)?;
    let mut out = Vec::new();
    if let Ok(info) = doc.trailer.get(b"Info")
        && let Some(Object::Dictionary(info)) = deref(&doc, info)
    {
        for (key, value) in info {
            let name = String::from_utf8_lossy(key).into_owned();
            let group = match name.as_str() {
                "Author" => Group::People,
                "Creator" | "Producer" => Group::Software,
                "CreationDate" | "ModDate" => Group::Dates,
                "Title" | "Subject" | "Keywords" => Group::Comments,
                "Trapped" => continue,
                _ => Group::Extras,
            };
            let shown = deref(&doc, value).map(text).unwrap_or_default();
            push(
                &mut out,
                group,
                &format!("/{name}"),
                &shown,
                "document information",
                Action::Remove,
            );
        }
    }
    if doc.trailer.get(b"ID").is_ok() {
        push(
            &mut out,
            Group::Extras,
            "/ID",
            "file identifiers (new ones are made)",
            "trailer",
            Action::Remove,
        );
    }
    let (mut annots, mut files, mut scripts) = (0usize, 0usize, false);
    let mut annot_authors = std::collections::BTreeSet::new();
    for ((n, _), o) in &doc.objects {
        if let Object::Stream(s) = o
            && is_name(&s.dict, b"Type", b"Metadata")
        {
            let xml = s
                .decompressed_content_with_limit(MAX_STREAM)
                .unwrap_or_else(|_| s.content.clone());
            xmp::read(&xml, &format!("XMP (object {n})"), &mut out);
        }
    }
    for (n, d) in dicts(&doc) {
        if d.has(b"PieceInfo") {
            push(
                &mut out,
                Group::Software,
                "/PieceInfo",
                "editing program data",
                &format!("object {n}"),
                Action::Remove,
            );
        }
        if is_name(d, b"Type", b"Annot")
            || d.has(b"Subtype") && d.has(b"Rect") && d.has(b"Contents")
        {
            annots += 1;
            if let Ok(t) = d.get(b"T") {
                annot_authors.insert(text(t));
            }
        }
        if is_name(d, b"Type", b"EmbeddedFile") {
            files += 1;
        }
        if d.has(b"JS") || is_name(d, b"S", b"JavaScript") {
            scripts = true;
        }
    }
    if annots > 0 {
        push(
            &mut out,
            Group::Comments,
            "annotations",
            &annots.to_string(),
            "pages",
            Action::Report,
        );
        for a in annot_authors {
            push(
                &mut out,
                Group::People,
                "annotation author",
                &a,
                "pages",
                Action::Report,
            );
        }
    }
    if files > 0 {
        push(
            &mut out,
            Group::Extras,
            "attached files",
            &files.to_string(),
            "document",
            Action::Report,
        );
    }
    if scripts {
        push(
            &mut out,
            Group::Extras,
            "JavaScript",
            "present",
            "document",
            Action::Report,
        );
    }
    if let Ok(catalog) = doc.catalog()
        && catalog.has(b"AcroForm")
    {
        push(
            &mut out,
            Group::Extras,
            "form",
            "present",
            "document",
            Action::Report,
        );
    }
    let ends = bytes.windows(5).filter(|w| *w == b"%%EOF").count();
    if ends > 1 {
        push(
            &mut out,
            Group::Versions,
            "incremental updates",
            &(ends - 1).to_string(),
            "file",
            Action::Remove,
        );
    }
    Ok(out)
}

pub(crate) fn clean(bytes: &[u8]) -> Result<Vec<u8>, CleanProblem> {
    let mut doc = load(bytes)?;
    doc.trailer.remove(b"Info");
    doc.trailer.remove(b"ID");
    for o in doc.objects.values_mut() {
        let d = match o {
            Object::Dictionary(d) => d,
            Object::Stream(s) => &mut s.dict,
            _ => continue,
        };
        d.remove(b"Metadata");
        d.remove(b"PieceInfo");
    }
    // Only what the pages still use stays; the old revisions and the removed streams go.
    doc.prune_objects();
    let mut out = Vec::new();
    doc.save_to(&mut out)
        .map_err(|_| CleanProblem::Unreadable)?;
    Ok(out)
}

/// A sample PDF built by hand: document information, XMP in the catalog, on the page and on an
/// image, an attached file, an annotation, file identifiers, and an incremental update that
/// changed the author (the old author must not survive cleaning).
pub(crate) mod samples {
    use crate::samples::{SAMPLE_AUTHOR, SAMPLE_XMP};

    pub const OLD_AUTHOR: &str = "Old Author Name";

    fn stream(dict: &str, body: &[u8]) -> Vec<u8> {
        let mut s = format!("<< {dict} /Length {} >>\nstream\n", body.len()).into_bytes();
        s.extend_from_slice(body);
        s.extend_from_slice(b"\nendstream");
        s
    }

    #[must_use]
    pub fn pdf() -> Vec<u8> {
        let xmp = SAMPLE_XMP.as_bytes();
        let objects: Vec<Vec<u8>> = vec![
            b"<< /Type /Catalog /Pages 2 0 R /Metadata 5 0 R /Names << /EmbeddedFiles 8 0 R >> >>".to_vec(),
            b"<< /Type /Pages /Kids [3 0 R] /Count 1 >>".to_vec(),
            b"<< /Type /Page /Parent 2 0 R /MediaBox [0 0 200 200] /Contents 4 0 R /Metadata 6 0 R /Annots [9 0 R] /Resources << /XObject << /Im1 7 0 R >> >> /PieceInfo << /ExampleApp << /Private (x) >> >> >>".to_vec(),
            stream("", b"q 10 0 0 10 0 0 cm /Im1 Do Q"),
            stream("/Type /Metadata /Subtype /XML", xmp),
            stream("/Type /Metadata /Subtype /XML", xmp),
            stream("/Type /XObject /Subtype /Image /Width 1 /Height 1 /ColorSpace /DeviceGray /BitsPerComponent 8 /Metadata 10 0 R", b"\x80"),
            b"<< /Names [(note.txt) 11 0 R] >>".to_vec(),
            format!("<< /Type /Annot /Subtype /Text /Rect [0 0 10 10] /Contents (Check this) /T ({SAMPLE_AUTHOR}) >>").into_bytes(),
            stream("/Type /Metadata /Subtype /XML", xmp),
            b"<< /Type /Filespec /F (note.txt) /EF << /F 12 0 R >> >>".to_vec(),
            stream("/Type /EmbeddedFile", b"sample attachment"),
            format!("<< /Author ({OLD_AUTHOR}) /Creator (ExampleWriter) /Producer (ExamplePDF 1.0) /CreationDate (D:20010203040506) /Title (Sample report) >>").into_bytes(),
        ];
        let id = "/ID [<00112233445566778899AABBCCDDEEFF> <00112233445566778899AABBCCDDEEFF>]";
        let mut out = b"%PDF-1.7\n%\xE2\xE3\xCF\xD3\n".to_vec();
        let mut offsets = Vec::new();
        for (i, body) in objects.iter().enumerate() {
            offsets.push(out.len());
            out.extend_from_slice(format!("{} 0 obj\n", i + 1).as_bytes());
            out.extend_from_slice(body);
            out.extend_from_slice(b"\nendobj\n");
        }
        let xref1 = out.len();
        out.extend_from_slice(
            format!("xref\n0 {}\n0000000000 65535 f \n", objects.len() + 1).as_bytes(),
        );
        for o in &offsets {
            out.extend_from_slice(format!("{o:010} 00000 n \n").as_bytes());
        }
        out.extend_from_slice(format!("trailer\n<< /Size {} /Root 1 0 R /Info 13 0 R {id} >>\nstartxref\n{xref1}\n%%EOF\n", objects.len() + 1).as_bytes());
        // Incremental update: a new author for object 13; the old one stays in the bytes.
        let new_info = out.len();
        out.extend_from_slice(format!("13 0 obj\n<< /Author ({SAMPLE_AUTHOR}) /Creator (ExampleWriter) /Producer (ExamplePDF 1.0) /CreationDate (D:20010203040506) /ModDate (D:20010204040506) /Title (Sample report) >>\nendobj\n").as_bytes());
        let xref2 = out.len();
        out.extend_from_slice(format!("xref\n13 1\n{new_info:010} 00000 n \ntrailer\n<< /Size {} /Root 1 0 R /Info 13 0 R /Prev {xref1} {id} >>\nstartxref\n{xref2}\n%%EOF\n", objects.len() + 1).as_bytes());
        out
    }
}
