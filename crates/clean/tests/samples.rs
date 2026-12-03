//! Every format with its generated sample (made-up details only): what is found, what the
//! clean copy still holds (nothing removable), what must be kept byte for byte, and broken files.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use vestige_clean::samples::{self, SAMPLE_AUTHOR, SAMPLE_SERIAL};
use vestige_clean::{Action, Format, Group, Lang, clean_bytes, inspect_bytes};

/// Searches the bytes, or every inflated part of a ZIP-based document.
fn has(bytes: &[u8], needle: &str) -> bool {
    let raw = |b: &[u8]| b.windows(needle.len()).any(|w| w == needle.as_bytes());
    match vestige_clean::package_parts(bytes) {
        Some(parts) => parts
            .iter()
            .any(|(name, data)| name.contains(needle) || raw(data)),
        None => raw(bytes),
    }
}

fn groups(
    findings: &[vestige_clean::Finding],
    action: Action,
) -> std::collections::BTreeSet<Group> {
    findings
        .iter()
        .filter(|f| f.action == action)
        .map(|f| f.group)
        .collect()
}

/// Cleans, then reads the copy: nothing removable may be left, and no made-up personal string.
fn clean_and_check(original: &[u8], format: Format, gone: &[&str]) -> Vec<u8> {
    let copy = clean_bytes(original, Lang::En).unwrap();
    let after = inspect_bytes(&copy).unwrap();
    assert_eq!(after.format, format);
    let left: Vec<_> = after
        .findings
        .iter()
        .filter(|f| f.action == Action::Remove)
        .collect();
    assert!(left.is_empty(), "{format:?} still has: {left:#?}");
    for s in gone {
        assert!(!has(&copy, s), "{format:?} copy still contains {s:?}");
    }
    copy
}

/// The JPEG scan data (from SOS to the end-of-image marker) of a file.
fn scan(jpeg: &[u8]) -> &[u8] {
    // The last scan is the main image (the thumbnail inside Exif has its own).
    let sos = jpeg.windows(2).rposition(|w| w == [0xFF, 0xDA]).unwrap();
    let eoi = jpeg.windows(2).rposition(|w| w == [0xFF, 0xD9]).unwrap();
    &jpeg[sos..eoi + 2]
}

#[test]
fn jpeg_gps_thumbnail_with_its_own_gps_xmp_iptc_and_comment() {
    let original = samples::jpeg();
    let r = inspect_bytes(&original).unwrap();
    assert_eq!(r.format, Format::Jpeg);
    let f = &r.findings;
    let field = |name: &str| {
        f.iter()
            .find(|x| x.field == name)
            .unwrap_or_else(|| panic!("{name} not found"))
    };
    assert_eq!(field("GPS position").value, "30.255000° N, 40.340000° W");
    assert_eq!(field("BodySerialNumber").value, SAMPLE_SERIAL);
    assert_eq!(field("Artist").value, SAMPLE_AUTHOR);
    assert!(
        f.iter().any(|x| x.location == "thumbnail Exif"
            && x.field == "GPS position"
            && x.value.starts_with("12.000000° N")),
        "the thumbnail's own GPS"
    );
    assert!(
        f.iter()
            .any(|x| x.location == "XMP" && x.field == "exif:GPSLatitude")
    );
    assert!(
        f.iter()
            .any(|x| x.location == "IPTC" && x.value == SAMPLE_AUTHOR)
    );
    assert!(f.iter().any(|x| x.field == "COM"));
    assert!(f.iter().any(|x| x.field == "Data after the image"));
    assert_eq!(groups(f, Action::Keep), [Group::Colour].into());
    for g in [
        Group::Place,
        Group::Dates,
        Group::Device,
        Group::People,
        Group::Software,
        Group::Thumbnail,
        Group::Comments,
    ] {
        assert!(groups(f, Action::Remove).contains(&g), "{g:?}");
    }

    let copy = clean_and_check(
        &original,
        Format::Jpeg,
        &[
            SAMPLE_AUTHOR,
            SAMPLE_SERIAL,
            "ExampleCam",
            "Sample City",
            "TRAILER",
        ],
    );
    assert_eq!(
        scan(&copy),
        scan(&original),
        "image data copied byte for byte"
    );
    assert!(has(&copy, "Adobe"), "APP14 kept");
    assert!(has(&copy, "ICC_PROFILE"), "colour profile kept");
    assert!(has(&copy, "JFIF"));
}

#[test]
fn png_text_xmp_exif_time_and_trailer() {
    let original = samples::png();
    let r = inspect_bytes(&original).unwrap();
    let fields: Vec<&str> = r.findings.iter().map(|f| f.field.as_str()).collect();
    for want in [
        "tEXt Author",
        "zTXt Comment",
        "exif:GPSLatitude",
        "GPS position",
        "tIME",
        "Data after the image",
    ] {
        assert!(fields.contains(&want), "{want} in {fields:?}");
    }
    assert!(
        r.findings
            .iter()
            .any(|f| f.field == "zTXt Comment" && f.value == "Made at Sample City"),
        "compressed text read"
    );
    let copy = clean_and_check(
        &original,
        Format::Png,
        &[SAMPLE_AUTHOR, "Sample City", "ExampleCam"],
    );
    // Image chunks identical; every kept chunk's CRC still valid (checked again by the reader).
    let idat = |b: &[u8]| {
        let i = b.windows(4).position(|w| w == b"IDAT").unwrap();
        b[i - 4..].to_vec()
    };
    assert_eq!(idat(&copy), idat(&original)[..idat(&copy).len()]);
    assert!(has(&copy, "gAMA") && has(&copy, "IHDR") && copy.ends_with(&[0xAE, 0x42, 0x60, 0x82]));
}

#[test]
fn webp_exif_and_xmp_with_flags() {
    let original = samples::webp();
    let r = inspect_bytes(&original).unwrap();
    assert!(r.findings.iter().any(|f| f.field == "GPS position"));
    assert!(r.findings.iter().any(|f| f.field == "dc:creator"));
    let copy = clean_and_check(&original, Format::Webp, &[SAMPLE_AUTHOR, "ExampleCam"]);
    let vp8x = copy.windows(4).position(|w| w == b"VP8X").unwrap();
    assert_eq!(copy[vp8x + 8] & 0x0C, 0, "EXIF and XMP flags cleared");
    let size = u32::from_le_bytes([copy[4], copy[5], copy[6], copy[7]]) as usize;
    assert_eq!(size + 8, copy.len(), "RIFF size fixed");
    let lossless = |b: &[u8]| {
        let i = b.windows(4).position(|w| w == b"VP8L").unwrap();
        b[i..i + 22].to_vec()
    };
    assert_eq!(lossless(&copy), lossless(&original));
}

#[test]
fn pdf_info_xmp_in_three_places_and_an_older_version() {
    let original = samples::pdf();
    assert!(
        has(&original, samples::OLD_AUTHOR),
        "the sample keeps the old author in an earlier version"
    );
    let r = inspect_bytes(&original).unwrap();
    let f = &r.findings;
    assert!(
        f.iter()
            .any(|x| x.field == "/Author" && x.value == SAMPLE_AUTHOR),
        "the current author"
    );
    let xmp_objects: std::collections::BTreeSet<&str> = f
        .iter()
        .filter(|x| x.location.starts_with("XMP (object"))
        .map(|x| x.location.as_str())
        .collect();
    assert_eq!(
        xmp_objects.len(),
        3,
        "catalog, page and image XMP: {xmp_objects:?}"
    );
    assert!(
        f.iter()
            .any(|x| x.group == Group::Versions && x.value == "1")
    );
    assert!(f.iter().any(|x| x.field == "/PieceInfo"));
    assert!(f.iter().any(|x| x.field == "/ID"));
    assert!(
        f.iter()
            .any(|x| x.field == "attached files" && x.action == Action::Report)
    );
    assert!(
        f.iter()
            .any(|x| x.field == "annotations" && x.action == Action::Report)
    );

    let copy = clean_and_check(
        &original,
        Format::Pdf,
        &[
            samples::OLD_AUTHOR,
            "ExamplePDF",
            "ExampleWriter",
            "Sample City",
            "xmpmeta",
        ],
    );
    assert_eq!(
        copy.windows(5).filter(|w| *w == b"%%EOF").count(),
        1,
        "one version only"
    );
    let after = inspect_bytes(&copy).unwrap();
    assert!(
        after.findings.iter().any(|x| x.field == "attached files"),
        "attachments kept and said so"
    );
}

#[test]
fn encrypted_pdf_is_refused() {
    let mut pdf = samples::pdf();
    let at = pdf.windows(9).rposition(|w| w == b"/Root 1 0").unwrap();
    pdf.splice(
        at..at,
        b"/Encrypt << /Filter /Standard /V 1 /R 2 /O <00> /U <00> /P -4 >> "
            .iter()
            .copied(),
    );
    assert_eq!(
        inspect_bytes(&pdf).err(),
        Some(vestige_clean::CleanProblem::Encrypted)
    );
}

#[test]
fn docx_properties_comments_people_rsids_template_thumbnail_and_inner_photo() {
    let original = samples::docx();
    let r = inspect_bytes(&original).unwrap();
    assert_eq!(r.format, Format::Docx);
    let f = &r.findings;
    for (field, value) in [
        ("dc:creator", SAMPLE_AUTHOR),
        ("cp:lastModifiedBy", "Second Sample"),
        ("Company", "Sample Company"),
        ("Template", r"C:\Templates\Sample.dotm"),
    ] {
        assert!(
            f.iter().any(|x| x.field == field && x.value == value),
            "{field}"
        );
    }
    assert!(f.iter().any(|x| x.field == "custom property ClientName"));
    assert!(f.iter().any(|x| x.field == "comments" && x.value == "2"));
    assert!(
        f.iter()
            .any(|x| x.field == "comment author" && x.value == "Second Sample")
    );
    assert!(f.iter().any(|x| x.field == "editing session ids (rsid)"));
    assert!(
        f.iter()
            .any(|x| x.field == "tracked changes" && x.value == "2" && x.action == Action::Report)
    );
    assert!(
        f.iter()
            .any(|x| x.location.starts_with("word/media/image1.jpeg") && x.field == "GPS position"),
        "the photo inside"
    );
    assert!(f.iter().any(|x| x.group == Group::Thumbnail));

    let copy = clean_and_check(
        &original,
        Format::Docx,
        &[
            SAMPLE_AUTHOR,
            "Second Sample",
            "2001-02-03T04:05:06",
            "Sample Company",
            "Sample Manager",
            "Sample Client",
            "Please check this",
            "Templates",
            "00A1B2C3",
            "ExampleCam",
        ],
    );
    let after = inspect_bytes(&copy).unwrap();
    assert!(
        after.findings.iter().any(|x| x.field == "tracked changes"),
        "tracked changes kept and reported"
    );
    // Still a valid package: every relationship target that is not external exists.
    let parts = vestige_clean::package_parts(&copy).unwrap();
    let names: Vec<&str> = parts.iter().map(|(n, _)| n.as_str()).collect();
    for gone in [
        "word/comments.xml",
        "word/people.xml",
        "docProps/custom.xml",
        "docProps/thumbnail.jpeg",
    ] {
        assert!(!names.contains(&gone), "{gone}");
    }
    for (rel, target) in [
        ("comments.xml\"", ""),
        ("people.xml\"", ""),
        ("custom.xml\"", ""),
        ("thumbnail.jpeg\"", ""),
    ] {
        assert!(
            !has(&copy, rel),
            "a relationship still points to {rel}{target}"
        );
    }
    assert!(has(&copy, "https://example.com/"), "external link kept");
    assert!(has(&copy, "Sample text."), "the text itself is unchanged");
    assert!(has(&copy, "settings.xml"), "settings kept");
}

/// Owner's rule: tracked changes stay, but every author becomes "Author" / "Auteur" and every
/// date goes (ODF requires one: a fixed 1970 date).
#[test]
fn tracked_changes_keep_their_text_with_a_neutral_author_and_no_date() {
    let docx = samples::docx();
    let f = inspect_bytes(&docx).unwrap().findings;
    for who in [SAMPLE_AUTHOR, "Second Sample"] {
        assert!(f.iter().any(|x| x.field == "tracked change author"
            && x.value == who
            && x.action == Action::Remove));
    }
    assert!(
        f.iter()
            .any(|x| x.field == "tracked change dates" && x.value == "2")
    );
    for (lang, name) in [(Lang::En, "Author"), (Lang::Fr, "Auteur")] {
        let copy = clean_bytes(&docx, lang).unwrap();
        let parts = vestige_clean::package_parts(&copy).unwrap();
        let body = parts
            .iter()
            .find(|(n, _)| n == "word/document.xml")
            .unwrap();
        let body = String::from_utf8_lossy(&body.1);
        assert_eq!(
            body.matches(&format!(r#"w:author="{name}""#)).count(),
            2,
            "{body}"
        );
        assert!(!body.contains("w:date") && !body.contains("2001"), "{body}");
        assert!(
            body.contains("<w:ins ") && body.contains("<w:del "),
            "changes kept"
        );
        assert!(
            body.contains(" Added.") && body.contains(" Removed."),
            "their text kept"
        );
        let after = inspect_bytes(&copy).unwrap().findings;
        assert!(
            !after.iter().any(|x| x.action == Action::Remove),
            "{after:#?}"
        );
        assert!(after.iter().any(|x| x.field == "tracked changes"));
    }

    let odt = samples::odt();
    let f = inspect_bytes(&odt).unwrap().findings;
    assert!(
        f.iter()
            .any(|x| x.field == "tracked change author" && x.value == SAMPLE_AUTHOR)
    );
    assert!(
        f.iter()
            .any(|x| x.field == "tracked change dates" && x.value == "1")
    );
    for (lang, name) in [(Lang::En, "Author"), (Lang::Fr, "Auteur")] {
        let copy = clean_bytes(&odt, lang).unwrap();
        let parts = vestige_clean::package_parts(&copy).unwrap();
        let body = parts.iter().find(|(n, _)| n == "content.xml").unwrap();
        let body = String::from_utf8_lossy(&body.1);
        assert!(
            body.contains(&format!(
                "<office:change-info><dc:creator>{name}</dc:creator><dc:date>1970-01-01T00:00:00</dc:date></office:change-info>"
            )),
            "{body}"
        );
        assert!(body.contains("<text:insertion>"), "change kept");
        let after = inspect_bytes(&copy).unwrap().findings;
        assert!(
            !after.iter().any(|x| x.action == Action::Remove),
            "{after:#?}"
        );
    }
}

#[test]
fn xlsx_pptx_and_odt() {
    for (bytes, format) in [
        (samples::xlsx(), Format::Xlsx),
        (samples::pptx(), Format::Pptx),
    ] {
        let r = inspect_bytes(&bytes).unwrap();
        assert_eq!(r.format, format);
        assert!(
            r.findings
                .iter()
                .any(|x| x.group == Group::People && x.value == SAMPLE_AUTHOR),
            "{format:?}"
        );
        assert!(
            r.findings.iter().any(|x| x.group == Group::Comments),
            "{format:?}"
        );
        clean_and_check(
            &bytes,
            format,
            &[
                SAMPLE_AUTHOR,
                "Sample Company",
                "Check this cell",
                "Change the title",
            ],
        );
    }
    let odt = samples::odt();
    let r = inspect_bytes(&odt).unwrap();
    assert_eq!(r.format, Format::Odt);
    let f = &r.findings;
    assert!(
        f.iter()
            .any(|x| x.field == "meta:initial-creator" && x.value == SAMPLE_AUTHOR)
    );
    assert!(f.iter().any(|x| x.field == "custom property Client"));
    assert!(f.iter().any(|x| x.group == Group::Thumbnail));
    assert!(f.iter().any(|x| x.field == "comments with their authors"));
    assert!(
        f.iter()
            .any(|x| x.field == "tracked changes" && x.action == Action::Report)
    );
    let copy = clean_and_check(
        &odt,
        Format::Odt,
        &[
            SAMPLE_AUTHOR,
            "2001-02-03T04:05:06",
            "Please check this",
            "ExampleOffice",
            "Sample Client",
            "Thumbnails/thumbnail.png",
            "ExampleCam",
        ],
    );
    assert!(has(&copy, "Sample text.") && has(&copy, "Pictures/photo.jpg"));
    // ODF rule: `mimetype` first and stored.
    assert_eq!(&copy[30..38], b"mimetype");
    assert_eq!(u16::from_le_bytes([copy[8], copy[9]]), 0, "stored");
}

#[test]
fn broken_and_truncated_files_never_panic() {
    for (name, bytes) in [
        ("jpeg", samples::jpeg()),
        ("png", samples::png()),
        ("webp", samples::webp()),
        ("pdf", samples::pdf()),
        ("docx", samples::docx()),
        ("odt", samples::odt()),
        ("mp4", samples::mp4()),
        ("mov", samples::mov()),
        ("heic", samples::heic()),
    ] {
        for cut in (0..bytes.len()).step_by((bytes.len() / 97).max(1)) {
            let _ = inspect_bytes(&bytes[..cut]);
            let _ = clean_bytes(&bytes[..cut], Lang::En);
        }
        let mut flipped = bytes.clone();
        for i in (20..flipped.len()).step_by(37) {
            flipped[i] ^= 0x5A;
        }
        let _ = inspect_bytes(&flipped);
        let _ = clean_bytes(&flipped, Lang::En);
        assert!(inspect_bytes(&bytes).is_ok(), "{name}");
    }
    assert_eq!(
        inspect_bytes(b"hello").err(),
        Some(vestige_clean::CleanProblem::Unsupported)
    );
}

/// Videos and HEIC: cleaned in place, so the copy has the same size, the media data is
/// untouched, and only the personal boxes and dates change.
#[test]
fn mp4_mov_and_heic_are_cleaned_in_place() {
    use vestige_clean::samples::{MEDIA_DATA, heic, mov, mp4};
    for (bytes, format) in [
        (mp4(), Format::Mp4),
        (mov(), Format::Mov),
        (heic(), Format::Heic),
    ] {
        let r = inspect_bytes(&bytes).unwrap();
        assert_eq!(r.format, format);
        let f = &r.findings;
        assert!(
            f.iter()
                .any(|x| x.field == "GPS position" && x.value.starts_with("30.25")),
            "{format:?}: {f:#?}"
        );
        assert!(
            f.iter()
                .any(|x| x.group == Group::Device && x.value.contains("ExampleCam")),
            "{format:?}"
        );
        assert!(
            f.iter().any(|x| x.value.contains(SAMPLE_AUTHOR)),
            "{format:?}"
        );
        assert!(f.iter().any(|x| x.group == Group::Dates), "{format:?}");
        let copy = clean_and_check(
            &bytes,
            format,
            &[
                SAMPLE_AUTHOR,
                "ExampleCam",
                "ExampleEdit",
                "+30.2550",
                "Sample City",
            ],
        );
        assert_eq!(copy.len(), bytes.len(), "{format:?}: same size");
        let at = |b: &[u8]| b.windows(MEDIA_DATA.len()).position(|w| w == MEDIA_DATA);
        assert_eq!(at(&copy), at(&bytes), "{format:?}: media data in place");
        assert_ne!(copy, bytes, "{format:?}");
    }
    // The timed metadata track is reported, not removed (it lives in the video data).
    let after = inspect_bytes(&clean_bytes(&mp4(), Lang::En).unwrap()).unwrap();
    assert!(
        after
            .findings
            .iter()
            .any(|x| x.field == "timed metadata track" && x.action == Action::Report)
    );
    // The HEIC keeps its structure: every box and item, the Exif item now an empty TIFF.
    let copy = clean_bytes(&heic(), Lang::En).unwrap();
    assert!(has(&copy, "MM\0*\0\0\0\x08"));
    assert!(has(&copy, "<?xpacket end=\"w\"?>"));
    assert!(has(&copy, "infe") && has(&copy, "iloc") && has(&copy, "Exif"));
}
