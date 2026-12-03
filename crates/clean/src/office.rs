//! Office Open XML (docx, xlsx, pptx; ECMA-376) and OpenDocument (odt, ods, odp; OASIS ODF 1.3):
//! ZIP packages of XML parts. Shows the document properties, comments and their authors,
//! tracked changes, thumbnails, editing ids and the images inside; writes a new package
//! without them. Tracked changes are kept (accepting or rejecting them changes the text), but
//! their authors become a neutral "Author" / "Auteur" and their dates are removed (ODF, which
//! requires a date, gets a fixed 1970 one). Images inside are cleaned with the image cleaners.

use std::collections::BTreeSet;

use quick_xml::events::{BytesStart, BytesText, Event};
use quick_xml::{Reader, Writer};
use vestige_core::clean::{Action, CleanProblem, Finding, Format, Group};

use crate::zip::{self, Entry};
use crate::{Lang, NEUTRAL_AUTHORS, push};

const MAX_DEPTH: usize = 256;

/// Which family a package is.
fn kind(entries: &[Entry]) -> Option<Format> {
    if let Some(first) = entries.first()
        && first.name == "mimetype"
    {
        return match first.data.as_slice() {
            b"application/vnd.oasis.opendocument.text" => Some(Format::Odt),
            b"application/vnd.oasis.opendocument.spreadsheet" => Some(Format::Ods),
            b"application/vnd.oasis.opendocument.presentation" => Some(Format::Odp),
            _ => None,
        };
    }
    let has = |n: &str| entries.iter().any(|e| e.name == n);
    if !has("[Content_Types].xml") {
        return None;
    }
    if has("word/document.xml") {
        Some(Format::Docx)
    } else if has("xl/workbook.xml") {
        Some(Format::Xlsx)
    } else if has("ppt/presentation.xml") {
        Some(Format::Pptx)
    } else {
        None
    }
}

pub(crate) fn detect(bytes: &[u8]) -> Option<Format> {
    kind(&zip::read(bytes).ok()?.entries)
}

fn open(bytes: &[u8], format: Format) -> Result<zip::Archive, CleanProblem> {
    let archive = zip::read(bytes).map_err(|_| CleanProblem::Unreadable)?;
    if kind(&archive.entries) != Some(format) {
        return Err(CleanProblem::Unreadable);
    }
    Ok(archive)
}

fn odf(format: Format) -> bool {
    matches!(format, Format::Odt | Format::Ods | Format::Odp)
}

/// Parts removed whole.
fn removed_part(name: &str, format: Format) -> bool {
    if odf(format) {
        return name.starts_with("Thumbnails/");
    }
    let file = name.rsplit('/').next().unwrap_or(name);
    name == "docProps/custom.xml"
        || name.starts_with("docProps/thumbnail")
        || (name.starts_with("word/") && (file.starts_with("comments") || file == "people.xml"))
        || (name.starts_with("xl/")
            && (file.starts_with("comments")
                || name.starts_with("xl/threadedComments/")
                || name.starts_with("xl/persons/")))
        || name.starts_with("ppt/comments/")
        || name == "ppt/commentAuthors.xml"
        || name == "ppt/authors.xml"
}

/// Image parts inside the package that get the image cleaner.
fn is_media(name: &str) -> bool {
    name.starts_with("word/media/")
        || name.starts_with("xl/media/")
        || name.starts_with("ppt/media/")
        || name.starts_with("Pictures/")
}

/// Leaf elements (name, text, parent element) and every attribute (element name, attribute
/// name, value).
struct Xml {
    leaves: Vec<(String, String, String)>,
    attrs: Vec<(String, String, String)>,
    counts: std::collections::HashMap<String, usize>,
}

fn parse(xml: &[u8]) -> Xml {
    let mut reader = Reader::from_reader(xml);
    let mut out = Xml {
        leaves: Vec::new(),
        attrs: Vec::new(),
        counts: std::collections::HashMap::new(),
    };
    let mut stack: Vec<String> = Vec::new();
    let mut text = String::new();
    let mut buf = Vec::new();
    let note = |e: &BytesStart<'_>, out: &mut Xml| {
        let name = e.name().as_ref().to_owned();
        *out.counts.entry(name.clone()).or_default() += 1;
        if out.attrs.len() < 20_000 {
            for a in e.attributes().flatten() {
                out.attrs
                    .push((name.clone(), a.key.as_ref().to_owned(), a.value.to_string()));
            }
        }
        name
    };
    loop {
        match reader.read_event_into(&mut buf) {
            Ok(Event::Start(e)) => {
                if stack.len() >= MAX_DEPTH {
                    break;
                }
                let name = note(&e, &mut out);
                stack.push(name);
                text.clear();
            }
            Ok(Event::Empty(e)) => {
                note(&e, &mut out);
            }
            Ok(Event::Text(t)) => {
                if text.len() < 4096 {
                    text.push_str(&t);
                }
            }
            Ok(Event::End(_)) => {
                let Some(name) = stack.pop() else { break };
                if !text.trim().is_empty() && out.leaves.len() < 20_000 {
                    let parent = stack.last().cloned().unwrap_or_default();
                    out.leaves.push((name, std::mem::take(&mut text), parent));
                }
                text.clear();
            }
            Ok(Event::Eof) | Err(_) => break,
            _ => {}
        }
        buf.clear();
    }
    out
}

fn local(name: &str) -> &str {
    name.rsplit(':').next().unwrap_or(name)
}

pub(crate) fn inspect(bytes: &[u8], format: Format) -> Result<Vec<Finding>, CleanProblem> {
    let archive = open(bytes, format)?;
    let mut out = Vec::new();
    for e in &archive.entries {
        let name = e.name.as_str();
        if name == "docProps/core.xml"
            || name == "docProps/app.xml"
            || name == "meta.xml"
            || name == "docProps/custom.xml"
        {
            properties(&parse(&e.data), name, &mut out);
        } else if removed_part(name, format) {
            if name.contains("humbnail") {
                push(
                    &mut out,
                    Group::Thumbnail,
                    name,
                    &format!("{} bytes", e.data.len()),
                    name,
                    Action::Remove,
                );
            } else {
                comments_part(&parse(&e.data), name, &mut out);
            }
        } else if is_media(name) {
            if let Ok(report) = crate::inspect_bytes(&e.data)
                && report.format.is_image()
            {
                for mut f in report.findings {
                    f.location = format!("{name}: {}", f.location);
                    out.push(f);
                }
            }
        } else if name.ends_with(".xml") {
            body_part(&parse(&e.data), name, format, &mut out);
        }
    }
    if archive.dated > 0 {
        push(
            &mut out,
            Group::Dates,
            "ZIP entry dates",
            &format!("{} parts dated", archive.dated),
            "ZIP",
            Action::Remove,
        );
    }
    if !archive.comment.is_empty() {
        push(
            &mut out,
            Group::Comments,
            "ZIP comment",
            &archive.comment,
            "ZIP",
            Action::Remove,
        );
    }
    if archive.extras > 0 {
        push(
            &mut out,
            Group::Extras,
            "ZIP extra fields",
            &format!("{} parts", archive.extras),
            "ZIP",
            Action::Remove,
        );
    }
    Ok(out)
}

fn properties(xml: &Xml, part: &str, out: &mut Vec<Finding>) {
    for (name, value, _) in &xml.leaves {
        let group = match local(name) {
            "creator" | "lastModifiedBy" | "initial-creator" | "printed-by" | "Manager"
            | "Company" => Group::People,
            "created" | "modified" | "lastPrinted" | "creation-date" | "date" | "print-date"
            | "TotalTime" | "editing-duration" => Group::Dates,
            "Application" | "AppVersion" | "generator" | "Template" | "revision"
            | "editing-cycles" | "DocSecurity" => Group::Software,
            "title" | "subject" | "keywords" | "keyword" | "description" | "category"
            | "contentStatus" => Group::Comments,
            "HyperlinkBase" => Group::Extras,
            // Counts and layout facts Office writes (pages, words...): not personal.
            "Pages"
            | "Words"
            | "Characters"
            | "Lines"
            | "Paragraphs"
            | "CharactersWithSpaces"
            | "ScaleCrop"
            | "LinksUpToDate"
            | "SharedDoc"
            | "HyperlinksChanged"
            | "Slides"
            | "Notes"
            | "HiddenSlides"
            | "MMClips"
            | "PresentationFormat"
            | "vt:lpstr"
            | "vt:i4"
            | "lpstr"
            | "i4" => continue,
            _ if part == "docProps/custom.xml" => Group::Extras,
            _ => continue,
        };
        push(out, group, name, value, part, Action::Remove);
    }
    // Custom properties and ODF user-defined fields carry their name in an attribute.
    for (element, attr, value) in &xml.attrs {
        if (local(element) == "property" && attr == "name")
            || (local(element) == "user-defined" && attr == "meta:name")
        {
            push(
                out,
                Group::Extras,
                &format!("custom property {value}"),
                value,
                part,
                Action::Remove,
            );
        }
    }
}

fn comments_part(xml: &Xml, part: &str, out: &mut Vec<Finding>) {
    let mut authors = BTreeSet::new();
    for (_, attr, value) in &xml.attrs {
        if matches!(
            local(attr),
            "author" | "initials" | "displayName" | "name" | "userId"
        ) && !value.is_empty()
        {
            authors.insert(value.clone());
        }
    }
    for (name, value, _) in &xml.leaves {
        if matches!(local(name), "author" | "creator") {
            authors.insert(value.clone());
        }
    }
    for a in &authors {
        push(
            out,
            Group::People,
            "comment author",
            a,
            part,
            Action::Remove,
        );
    }
    let count: usize = ["w:comment", "comment", "threadedComment", "p:cm", "p188:cm"]
        .iter()
        .map(|n| xml.counts.get(*n).copied().unwrap_or(0))
        .sum();
    if count > 0 {
        push(
            out,
            Group::Comments,
            "comments",
            &count.to_string(),
            part,
            Action::Remove,
        );
    } else if authors.is_empty() {
        push(
            out,
            Group::Comments,
            "comment data",
            part,
            part,
            Action::Remove,
        );
    }
}

fn body_part(xml: &Xml, part: &str, format: Format, out: &mut Vec<Finding>) {
    let count = |n: &str| xml.counts.get(n).copied().unwrap_or(0);
    let rsids = xml
        .attrs
        .iter()
        .filter(|(_, a, _)| a.starts_with("w:rsid"))
        .count()
        + count("w:rsids");
    if rsids > 0 {
        push(
            out,
            Group::Software,
            "editing session ids (rsid)",
            &rsids.to_string(),
            part,
            Action::Remove,
        );
    }
    for (element, attr, value) in &xml.attrs {
        if element == "w:attachedTemplate" && attr == "r:id" {
            push(
                out,
                Group::Software,
                "attached template",
                value,
                part,
                Action::Remove,
            );
        }
    }
    if odf(format) {
        let notes = count("office:annotation");
        if notes > 0 {
            // Each annotation holds its author's name (dc:creator), removed with it.
            push(
                out,
                Group::Comments,
                "comments with their authors",
                &notes.to_string(),
                part,
                Action::Remove,
            );
        }
        let changes = count("text:changed-region");
        if changes > 0 {
            push(
                out,
                Group::Changes,
                "tracked changes",
                &changes.to_string(),
                part,
                Action::Report,
            );
        }
        let mut authors = BTreeSet::new();
        let mut dates = 0usize;
        for (name, value, parent) in &xml.leaves {
            if parent == "office:change-info" {
                match name.as_str() {
                    "dc:creator" if !NEUTRAL_AUTHORS.contains(&value.trim()) => {
                        authors.insert(value.clone());
                    }
                    "dc:date" if value.trim() != NEUTRAL_DATE => dates += 1,
                    _ => {}
                }
            }
        }
        change_people(out, part, authors, dates);
    } else {
        let changes = count("w:ins") + count("w:del") + count("w:moveFrom") + count("w:moveTo");
        if changes > 0 {
            push(
                out,
                Group::Changes,
                "tracked changes",
                &changes.to_string(),
                part,
                Action::Report,
            );
        }
        // Every revision element (insertions, deletions, moves, format changes...) names
        // its author and usually a date.
        let mut authors = BTreeSet::new();
        let mut dates = 0usize;
        for (_, attr, value) in &xml.attrs {
            if attr == "w:author" && !NEUTRAL_AUTHORS.contains(&value.as_str()) {
                authors.insert(value.clone());
            } else if is_revision_date(attr) {
                dates += 1;
            }
        }
        change_people(out, part, authors, dates);
        let markers = count("w:commentReference");
        if markers > 0 {
            push(
                out,
                Group::Comments,
                "comment markers",
                &markers.to_string(),
                part,
                Action::Remove,
            );
        }
    }
    if part.starts_with("xl/revisions/") {
        push(
            out,
            Group::Changes,
            "shared workbook revisions",
            part,
            part,
            Action::Report,
        );
    }
}

/// Put on ODF tracked changes in place of their date: the format requires one.
const NEUTRAL_DATE: &str = "1970-01-01T00:00:00";

/// `w:date` and Word 2021's `w16du:dateUtc` on revision elements (comments are removed).
fn is_revision_date(attr: &str) -> bool {
    attr == "w:date" || local(attr) == "dateUtc"
}

/// Tracked-change authors and dates: replaced by a neutral name and no date in the copy.
fn change_people(out: &mut Vec<Finding>, part: &str, authors: BTreeSet<String>, dates: usize) {
    for a in authors {
        push(
            out,
            Group::People,
            "tracked change author",
            &a,
            part,
            Action::Remove,
        );
    }
    if dates > 0 {
        push(
            out,
            Group::Dates,
            "tracked change dates",
            &dates.to_string(),
            part,
            Action::Remove,
        );
    }
}

/// What to do with an element while rewriting a part.
enum Verdict {
    Keep,
    DropSubtree,
    /// Kept with its attributes, its content replaced by this text.
    Text(&'static str),
}

/// What to do with an attribute while rewriting a part.
enum Attr {
    Keep,
    Drop,
    Set(&'static str),
}

/// Rewrites an XML part: elements for which `element` says so are left out with everything
/// inside them (or get new text), and attributes are kept, removed or given a new value.
fn rewrite(
    xml: &[u8],
    element: &dyn Fn(&str, &BytesStart<'_>) -> Verdict,
    attr: &dyn Fn(&str) -> Attr,
) -> Result<Vec<u8>, CleanProblem> {
    let mut reader = Reader::from_reader(xml);
    let mut writer = Writer::new(Vec::with_capacity(xml.len()));
    let mut buf = Vec::new();
    let mut skipping = 0usize;
    let mut depth = 0usize;
    let filtered = |e: &BytesStart<'_>| -> BytesStart<'static> {
        let name = e.name().as_ref().to_owned();
        let mut out = BytesStart::new(name);
        for a in e.attributes().flatten() {
            match attr(a.key.as_ref()) {
                Attr::Keep => out.push_attribute(a),
                Attr::Drop => {}
                Attr::Set(v) => out.push_attribute((a.key.as_ref(), v)),
            }
        }
        out.into_owned()
    };
    loop {
        let event = reader
            .read_event_into(&mut buf)
            .map_err(|_| CleanProblem::Unreadable)?;
        match event {
            Event::Eof => break,
            Event::Start(e) => {
                depth += 1;
                if depth > MAX_DEPTH {
                    return Err(CleanProblem::Unreadable);
                }
                if skipping > 0 {
                    skipping += 1;
                } else {
                    let name = e.name().as_ref().to_owned();
                    match element(&name, &e) {
                        Verdict::DropSubtree => skipping = 1,
                        Verdict::Keep => writer
                            .write_event(Event::Start(filtered(&e)))
                            .map_err(|_| CleanProblem::Unreadable)?,
                        Verdict::Text(t) => {
                            // Write the element and its new text now; skip the old content,
                            // and its end tag closes it.
                            writer
                                .write_event(Event::Start(filtered(&e)))
                                .and_then(|()| writer.write_event(Event::Text(BytesText::new(t))))
                                .and_then(|()| {
                                    writer.write_event(Event::End(e.to_end().into_owned()))
                                })
                                .map_err(|_| CleanProblem::Unreadable)?;
                            skipping = 1;
                        }
                    }
                }
            }
            Event::End(e) => {
                depth = depth.saturating_sub(1);
                if skipping > 0 {
                    skipping -= 1;
                } else {
                    writer
                        .write_event(Event::End(e))
                        .map_err(|_| CleanProblem::Unreadable)?;
                }
            }
            Event::Empty(e) => {
                if skipping == 0 {
                    let name = e.name().as_ref().to_owned();
                    if !matches!(element(&name, &e), Verdict::DropSubtree) {
                        writer
                            .write_event(Event::Empty(filtered(&e)))
                            .map_err(|_| CleanProblem::Unreadable)?;
                    }
                }
            }
            other => {
                if skipping == 0 {
                    writer
                        .write_event(other)
                        .map_err(|_| CleanProblem::Unreadable)?;
                }
            }
        }
        buf.clear();
    }
    Ok(writer.into_inner())
}

fn attribute(e: &BytesStart<'_>, key: &str) -> Option<String> {
    e.attributes()
        .flatten()
        .find(|a| a.key.as_ref() == key)
        .map(|a| a.value.to_string())
}

/// The part a relationship points to, from the `.rels` file's own location.
fn rel_target(rels_name: &str, target: &str) -> String {
    if let Some(abs) = target.strip_prefix('/') {
        return abs.to_owned();
    }
    // `dir/_rels/file.rels` describes `dir/file`; targets are relative to `dir`.
    let dir = rels_name.rsplit_once("_rels/").map_or("", |(d, _)| d);
    let mut parts: Vec<&str> = dir.split('/').filter(|p| !p.is_empty()).collect();
    for seg in target.split('/') {
        match seg {
            "." | "" => {}
            ".." => {
                parts.pop();
            }
            s => parts.push(s),
        }
    }
    parts.join("/")
}

const EMPTY_CORE: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<cp:coreProperties xmlns:cp="http://schemas.openxmlformats.org/package/2006/metadata/core-properties" xmlns:dc="http://purl.org/dc/elements/1.1/" xmlns:dcterms="http://purl.org/dc/terms/" xmlns:dcmitype="http://purl.org/dc/dcmitype/" xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance"></cp:coreProperties>"#;
const EMPTY_APP: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Properties xmlns="http://schemas.openxmlformats.org/officeDocument/2006/extended-properties" xmlns:vt="http://schemas.openxmlformats.org/officeDocument/2006/docPropsVTypes"></Properties>"#;
const EMPTY_META: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<office:document-meta xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0" office:version="1.3"><office:meta/></office:document-meta>"#;

pub(crate) fn clean(bytes: &[u8], format: Format, lang: Lang) -> Result<Vec<u8>, CleanProblem> {
    let archive = open(bytes, format)?;
    let gone: BTreeSet<String> = archive
        .entries
        .iter()
        .filter(|e| removed_part(&e.name, format))
        .map(|e| e.name.clone())
        .collect();
    let no_attr = |_: &str| Attr::Keep;
    let mut out = Vec::with_capacity(archive.entries.len());
    for e in &archive.entries {
        let name = e.name.as_str();
        if gone.contains(name) {
            continue;
        }
        let data = match name {
            "docProps/core.xml" => EMPTY_CORE.as_bytes().to_vec(),
            "docProps/app.xml" => EMPTY_APP.as_bytes().to_vec(),
            "meta.xml" if odf(format) => EMPTY_META.as_bytes().to_vec(),
            "[Content_Types].xml" => rewrite(
                &e.data,
                &|n, el| {
                    if n == "Override"
                        && attribute(el, "PartName")
                            .is_some_and(|p| gone.contains(p.trim_start_matches('/')))
                    {
                        Verdict::DropSubtree
                    } else {
                        Verdict::Keep
                    }
                },
                &no_attr,
            )?,
            "META-INF/manifest.xml" => rewrite(
                &e.data,
                &|n, el| {
                    if n == "manifest:file-entry"
                        && attribute(el, "manifest:full-path").is_some_and(|p| gone.contains(&p))
                    {
                        Verdict::DropSubtree
                    } else {
                        Verdict::Keep
                    }
                },
                &no_attr,
            )?,
            n if n.ends_with(".rels") => rewrite(
                &e.data,
                &|el_name, el| {
                    let external = attribute(el, "TargetMode").is_some_and(|m| m == "External");
                    if el_name == "Relationship"
                        && !external
                        && attribute(el, "Target")
                            .is_some_and(|t| gone.contains(&rel_target(n, &t)))
                    {
                        Verdict::DropSubtree
                    } else {
                        Verdict::Keep
                    }
                },
                &no_attr,
            )?,
            n if n.starts_with("word/") && n.ends_with(".xml") => rewrite(
                &e.data,
                &|el_name, _| match el_name {
                    "w:commentRangeStart"
                    | "w:commentRangeEnd"
                    | "w:commentReference"
                    | "w:rsids"
                    | "w:attachedTemplate" => Verdict::DropSubtree,
                    _ => Verdict::Keep,
                },
                &|a| {
                    if a.starts_with("w:rsid") || is_revision_date(a) {
                        Attr::Drop
                    } else if a == "w:author" {
                        Attr::Set(lang.author())
                    } else {
                        Attr::Keep
                    }
                },
            )?,
            "content.xml" | "styles.xml" if odf(format) => rewrite(
                &e.data,
                &|el_name, _| match el_name {
                    "office:annotation" | "office:annotation-end" => Verdict::DropSubtree,
                    // Outside annotations (dropped above), these sit only in tracked changes.
                    "dc:creator" => Verdict::Text(lang.author()),
                    "dc:date" => Verdict::Text(NEUTRAL_DATE),
                    _ => Verdict::Keep,
                },
                &no_attr,
            )?,
            n if is_media(n) && crate::detect(&e.data).is_some_and(Format::is_image) => {
                crate::clean_bytes(&e.data, lang)?
            }
            _ => e.data.clone(),
        };
        out.push(Entry {
            name: e.name.clone(),
            data,
            stored: e.stored,
        });
    }
    zip::write(&out).map_err(|_| CleanProblem::Unreadable)
}

/// Sample packages with made-up details (tests and demo mode).
pub(crate) mod samples {
    use super::Entry;
    use crate::samples::SAMPLE_AUTHOR;

    fn e(name: &str, data: &str) -> Entry {
        Entry {
            name: name.into(),
            data: data.as_bytes().to_vec(),
            stored: false,
        }
    }

    fn package(entries: Vec<Entry>) -> Vec<u8> {
        crate::zip::write(&entries).unwrap_or_default()
    }

    fn core() -> String {
        format!(
            r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><cp:coreProperties xmlns:cp="http://schemas.openxmlformats.org/package/2006/metadata/core-properties" xmlns:dc="http://purl.org/dc/elements/1.1/" xmlns:dcterms="http://purl.org/dc/terms/" xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance"><dc:title>Sample report</dc:title><dc:creator>{SAMPLE_AUTHOR}</dc:creator><cp:lastModifiedBy>Second Sample</cp:lastModifiedBy><cp:revision>7</cp:revision><dcterms:created xsi:type="dcterms:W3CDTF">2001-02-03T04:05:06Z</dcterms:created><dcterms:modified xsi:type="dcterms:W3CDTF">2001-02-04T04:05:06Z</dcterms:modified></cp:coreProperties>"#
        )
    }

    const APP: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><Properties xmlns="http://schemas.openxmlformats.org/officeDocument/2006/extended-properties"><Template>C:\Templates\Sample.dotm</Template><TotalTime>42</TotalTime><Pages>1</Pages><Application>ExampleOffice</Application><Company>Sample Company</Company><Manager>Sample Manager</Manager><AppVersion>1.0</AppVersion></Properties>"#;
    const CUSTOM: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><Properties xmlns="http://schemas.openxmlformats.org/officeDocument/2006/custom-properties" xmlns:vt="http://schemas.openxmlformats.org/officeDocument/2006/docPropsVTypes"><property fmtid="{D5CDD505-2E9C-101B-9397-08002B2CF9AE}" pid="2" name="ClientName"><vt:lpwstr>Sample Client</vt:lpwstr></property></Properties>"#;

    fn rels(extra: &str) -> String {
        format!(
            r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="{extra}"/><Relationship Id="rId2" Type="http://schemas.openxmlformats.org/package/2006/relationships/metadata/core-properties" Target="docProps/core.xml"/><Relationship Id="rId3" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/extended-properties" Target="docProps/app.xml"/><Relationship Id="rId4" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/custom-properties" Target="docProps/custom.xml"/><Relationship Id="rId5" Type="http://schemas.openxmlformats.org/package/2006/relationships/metadata/thumbnail" Target="docProps/thumbnail.jpeg"/></Relationships>"#
        )
    }

    fn content_types(main: &str, extra: &str) -> String {
        format!(
            r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Default Extension="xml" ContentType="application/xml"/><Default Extension="jpeg" ContentType="image/jpeg"/><Default Extension="png" ContentType="image/png"/><Override PartName="/{main}" ContentType="application/xml"/><Override PartName="/docProps/core.xml" ContentType="application/vnd.openxmlformats-package.core-properties+xml"/><Override PartName="/docProps/app.xml" ContentType="application/vnd.openxmlformats-officedocument.extended-properties+xml"/><Override PartName="/docProps/custom.xml" ContentType="application/vnd.openxmlformats-officedocument.custom-properties+xml"/>{extra}</Types>"#
        )
    }

    /// Word: author, last saved by, company, manager, template, custom property, thumbnail,
    /// two comments by two authors, people list, tracked insertion and deletion, editing ids,
    /// an attached template, and an image with Exif GPS inside.
    #[must_use]
    pub fn docx() -> Vec<u8> {
        let document = format!(
            r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships"><w:body><w:p w:rsidR="00A1B2C3" w:rsidRDefault="00A1B2C3"><w:commentRangeStart w:id="0"/><w:r w:rsidR="00D4E5F6"><w:t>Sample text.</w:t></w:r><w:commentRangeEnd w:id="0"/><w:r><w:commentReference w:id="0"/></w:r><w:ins w:id="1" w:author="{SAMPLE_AUTHOR}" w:date="2001-02-03T04:05:06Z"><w:r><w:t> Added.</w:t></w:r></w:ins><w:del w:id="2" w:author="Second Sample" w:date="2001-02-03T04:05:06Z"><w:r><w:delText> Removed.</w:delText></w:r></w:del></w:p><w:p><w:r><w:drawing><a:blip xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" r:embed="rId9"/></w:drawing></w:r></w:p></w:body></w:document>"#
        );
        let comments = format!(
            r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><w:comments xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main"><w:comment w:id="0" w:author="{SAMPLE_AUTHOR}" w:initials="SA"><w:p><w:r><w:t>Please check this.</w:t></w:r></w:p></w:comment><w:comment w:id="1" w:author="Second Sample" w:initials="SS"><w:p><w:r><w:t>Done.</w:t></w:r></w:p></w:comment></w:comments>"#
        );
        let people = format!(
            r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><w15:people xmlns:w15="http://schemas.microsoft.com/office/word/2012/wordml"><w15:person w15:author="{SAMPLE_AUTHOR}"/></w15:people>"#
        );
        let settings = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><w:settings xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships"><w:attachedTemplate r:id="rId1"/><w:rsids><w:rsidRoot w:val="00A1B2C3"/><w:rsid w:val="00D4E5F6"/></w:rsids></w:settings>"#;
        let doc_rels = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/comments" Target="comments.xml"/><Relationship Id="rId2" Type="http://schemas.microsoft.com/office/2011/relationships/people" Target="people.xml"/><Relationship Id="rId3" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/settings" Target="settings.xml"/><Relationship Id="rId9" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/image" Target="media/image1.jpeg"/><Relationship Id="rId10" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/hyperlink" Target="https://example.com/" TargetMode="External"/></Relationships>"#;
        let types = content_types(
            "word/document.xml",
            r#"<Override PartName="/word/comments.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.comments+xml"/><Override PartName="/word/people.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.people+xml"/><Override PartName="/word/settings.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.settings+xml"/>"#,
        );
        let mut thumb = e("docProps/thumbnail.jpeg", "");
        thumb.data = crate::samples::jpeg();
        let mut image = e("word/media/image1.jpeg", "");
        image.data = crate::samples::jpeg();
        package(vec![
            e("[Content_Types].xml", &types),
            e("_rels/.rels", &rels("word/document.xml")),
            e("docProps/core.xml", &core()),
            e("docProps/app.xml", APP),
            e("docProps/custom.xml", CUSTOM),
            thumb,
            e("word/document.xml", &document),
            e("word/_rels/document.xml.rels", doc_rels),
            e("word/comments.xml", &comments),
            e("word/people.xml", &people),
            e("word/settings.xml", settings),
            image,
        ])
    }

    /// Excel: author, company, one comment with its author list.
    #[must_use]
    pub fn xlsx() -> Vec<u8> {
        let comments = format!(
            r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><comments xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main"><authors><author>{SAMPLE_AUTHOR}</author></authors><commentList><comment ref="A1" authorId="0"><text><t>Check this cell.</t></text></comment></commentList></comments>"#
        );
        let sheet_rels = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/comments" Target="../comments1.xml"/></Relationships>"#;
        package(vec![
            e(
                "[Content_Types].xml",
                &content_types(
                    "xl/workbook.xml",
                    r#"<Override PartName="/xl/comments1.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.comments+xml"/>"#,
                ),
            ),
            e("_rels/.rels", &rels("xl/workbook.xml")),
            e("docProps/core.xml", &core()),
            e("docProps/app.xml", APP),
            e(
                "xl/workbook.xml",
                r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><workbook xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main"><sheets><sheet name="Sheet1" sheetId="1"/></sheets></workbook>"#,
            ),
            e(
                "xl/worksheets/sheet1.xml",
                r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><worksheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main"><sheetData/></worksheet>"#,
            ),
            e("xl/worksheets/_rels/sheet1.xml.rels", sheet_rels),
            e("xl/comments1.xml", &comments),
        ])
    }

    /// PowerPoint: author, company, a comment author list and one comment.
    #[must_use]
    pub fn pptx() -> Vec<u8> {
        package(vec![
            e(
                "[Content_Types].xml",
                &content_types("ppt/presentation.xml", ""),
            ),
            e("_rels/.rels", &rels("ppt/presentation.xml")),
            e("docProps/core.xml", &core()),
            e("docProps/app.xml", APP),
            e(
                "ppt/presentation.xml",
                r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><p:presentation xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main"/>"#,
            ),
            e(
                "ppt/commentAuthors.xml",
                &format!(
                    r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><p:cmAuthorLst xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main"><p:cmAuthor id="0" name="{SAMPLE_AUTHOR}" initials="SA" lastIdx="1" clrIdx="0"/></p:cmAuthorLst>"#
                ),
            ),
            e(
                "ppt/comments/comment1.xml",
                r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><p:cmLst xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main"><p:cm authorId="0" idx="1"><p:text>Change the title.</p:text></p:cm></p:cmLst>"#,
            ),
        ])
    }

    /// OpenDocument text: author and dates in `meta.xml`, a user-defined field, a thumbnail,
    /// an annotation with its author, a tracked change, and an image with Exif GPS.
    #[must_use]
    pub fn odt() -> Vec<u8> {
        let meta = format!(
            r#"<?xml version="1.0" encoding="UTF-8"?><office:document-meta xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0" xmlns:meta="urn:oasis:names:tc:opendocument:xmlns:meta:1.0" xmlns:dc="http://purl.org/dc/elements/1.1/" office:version="1.3"><office:meta><meta:initial-creator>{SAMPLE_AUTHOR}</meta:initial-creator><dc:creator>Second Sample</dc:creator><meta:creation-date>2001-02-03T04:05:06</meta:creation-date><dc:date>2001-02-04T04:05:06</dc:date><meta:editing-cycles>9</meta:editing-cycles><meta:generator>ExampleOffice/1.0</meta:generator><meta:user-defined meta:name="Client">Sample Client</meta:user-defined></office:meta></office:document-meta>"#
        );
        let content = format!(
            r#"<?xml version="1.0" encoding="UTF-8"?><office:document-content xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0" xmlns:text="urn:oasis:names:tc:opendocument:xmlns:text:1.0" xmlns:dc="http://purl.org/dc/elements/1.1/" office:version="1.3"><office:body><office:text><text:tracked-changes><text:changed-region text:id="c1"><text:insertion><office:change-info><dc:creator>{SAMPLE_AUTHOR}</dc:creator><dc:date>2001-02-03T04:05:06</dc:date></office:change-info></text:insertion></text:changed-region></text:tracked-changes><text:p>Sample text.<office:annotation office:name="n1"><dc:creator>{SAMPLE_AUTHOR}</dc:creator><dc:date>2001-02-03T04:05:06</dc:date><text:p>Please check this.</text:p></office:annotation>More.<office:annotation-end office:name="n1"/></text:p></office:text></office:body></office:document-content>"#
        );
        let manifest = r#"<?xml version="1.0" encoding="UTF-8"?><manifest:manifest xmlns:manifest="urn:oasis:names:tc:opendocument:xmlns:manifest:1.0" manifest:version="1.3"><manifest:file-entry manifest:full-path="/" manifest:media-type="application/vnd.oasis.opendocument.text"/><manifest:file-entry manifest:full-path="content.xml" manifest:media-type="text/xml"/><manifest:file-entry manifest:full-path="meta.xml" manifest:media-type="text/xml"/><manifest:file-entry manifest:full-path="Thumbnails/thumbnail.png" manifest:media-type="image/png"/><manifest:file-entry manifest:full-path="Pictures/photo.jpg" manifest:media-type="image/jpeg"/></manifest:manifest>"#;
        let mut mimetype = e("mimetype", "application/vnd.oasis.opendocument.text");
        mimetype.stored = true;
        let mut thumb = e("Thumbnails/thumbnail.png", "");
        thumb.data = crate::samples::png();
        let mut photo = e("Pictures/photo.jpg", "");
        photo.data = crate::samples::jpeg();
        package(vec![
            mimetype,
            e("META-INF/manifest.xml", manifest),
            e("meta.xml", &meta),
            e("content.xml", &content),
            thumb,
            photo,
        ])
    }
}
