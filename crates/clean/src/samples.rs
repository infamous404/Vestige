//! Sample files built byte by byte from the format specs, with made-up details only (a fake
//! camera "ExampleCam X100", a position in the open Atlantic, far from any address, "Sample Author", dates in 2001).
//! Used by the tests and by demo mode. No real photo or document.

use std::io::Write as _;

/// The made-up position written into the samples (decimal degrees).
pub const SAMPLE_LAT: (u32, u32, u32) = (30, 15, 18); // 30°15'18" N, open Atlantic
pub const SAMPLE_LON: (u32, u32, u32) = (40, 20, 24); // 40°20'24" W
pub const THUMB_LAT: (u32, u32, u32) = (12, 0, 0);
pub const SAMPLE_AUTHOR: &str = "Sample Author";
pub const SAMPLE_SERIAL: &str = "SN000000SAMPLE";

/// One IFD entry before layout: tag, type, count, value bytes (big-endian).
struct Entry(u16, u16, u32, Vec<u8>);

fn ascii(tag: u16, s: &str) -> Entry {
    let mut v = s.as_bytes().to_vec();
    v.push(0);
    Entry(tag, 2, v.len() as u32, v)
}

fn long(tag: u16, v: u32) -> Entry {
    Entry(tag, 4, 1, v.to_be_bytes().to_vec())
}

fn rationals(tag: u16, parts: &[(u32, u32)]) -> Entry {
    let mut v = Vec::new();
    for (a, b) in parts {
        v.extend_from_slice(&a.to_be_bytes());
        v.extend_from_slice(&b.to_be_bytes());
    }
    Entry(tag, 5, parts.len() as u32, v)
}

/// Lays out IFDs one after another (big-endian TIFF). `links[i]` = entry tags in IFD `i` whose
/// value is the offset of IFD `j`; `next` = IFD index chained after IFD0 (IFD1).
struct Tiff {
    ifds: Vec<Vec<Entry>>,
}

impl Tiff {
    /// Returns the TIFF bytes. Placeholder pointer values (`0xFFFF_0000 + n`) are replaced by
    /// the offset of IFD `n`; `0xFFFE_0000` by the offset of the trailing blob.
    fn build(mut self, next_ifd: Option<usize>, blob: &[u8]) -> Vec<u8> {
        let mut sizes = Vec::new();
        for ifd in &self.ifds {
            let extra: usize = ifd
                .iter()
                .map(|e| {
                    if e.3.len() > 4 {
                        e.3.len() + (e.3.len() & 1)
                    } else {
                        0
                    }
                })
                .sum();
            sizes.push(2 + ifd.len() * 12 + 4 + extra);
        }
        let mut offsets = Vec::new();
        let mut at = 8;
        for s in &sizes {
            offsets.push(at);
            at += s;
        }
        let blob_at = at as u32;
        let mut out = b"MM\0\x2a".to_vec();
        out.extend_from_slice(&8u32.to_be_bytes());
        for (i, ifd) in self.ifds.iter_mut().enumerate() {
            for e in ifd.iter_mut() {
                if e.1 == 4 && e.3.len() == 4 {
                    let v = u32::from_be_bytes([e.3[0], e.3[1], e.3[2], e.3[3]]);
                    if v & 0xFFFF_0000 == 0xFFFF_0000 {
                        e.3 = (offsets[(v & 0xFFFF) as usize] as u32)
                            .to_be_bytes()
                            .to_vec();
                    } else if v == 0xFFFE_0000 {
                        e.3 = blob_at.to_be_bytes().to_vec();
                    }
                }
            }
            let base = offsets[i];
            let mut extra_at = base + 2 + ifd.len() * 12 + 4;
            let mut extra = Vec::new();
            out.extend_from_slice(&(ifd.len() as u16).to_be_bytes());
            for e in ifd.iter() {
                out.extend_from_slice(&e.0.to_be_bytes());
                out.extend_from_slice(&e.1.to_be_bytes());
                out.extend_from_slice(&e.2.to_be_bytes());
                if e.3.len() <= 4 {
                    let mut v = e.3.clone();
                    v.resize(4, 0);
                    out.extend_from_slice(&v);
                } else {
                    out.extend_from_slice(&(extra_at as u32).to_be_bytes());
                    extra.extend_from_slice(&e.3);
                    if e.3.len() & 1 == 1 {
                        extra.push(0);
                    }
                    extra_at += e.3.len() + (e.3.len() & 1);
                }
            }
            let next = if i == 0 {
                next_ifd.map_or(0, |n| offsets[n] as u32)
            } else {
                0
            };
            out.extend_from_slice(&next.to_be_bytes());
            out.extend_from_slice(&extra);
        }
        out.extend_from_slice(blob);
        out
    }
}

fn dms(v: (u32, u32, u32)) -> Vec<(u32, u32)> {
    vec![(v.0, 1), (v.1, 1), (v.2, 1)]
}

/// Exif (TIFF) with camera, dates, author, serial number and GPS; with an IFD1 thumbnail when
/// `thumbnail` is given.
fn exif(lat: (u32, u32, u32), thumbnail: Option<&[u8]>) -> Vec<u8> {
    let mut ifd0 = vec![
        ascii(0x010F, "ExampleCam"),
        ascii(0x0110, "X100"),
        ascii(0x0131, "ExampleEdit 1.0"),
        ascii(0x0132, "2001:02:03 04:05:06"),
        ascii(0x013B, SAMPLE_AUTHOR),
        long(0x8769, 0xFFFF_0001),
        long(0x8825, 0xFFFF_0002),
    ];
    ifd0.sort_by_key(|e| e.0);
    let exif_ifd = vec![
        ascii(0x9003, "2001:02:03 04:05:06"),
        ascii(0xA430, SAMPLE_AUTHOR),
        ascii(0xA431, SAMPLE_SERIAL),
    ];
    let gps = vec![
        ascii(1, "N"),
        rationals(2, &dms(lat)),
        ascii(3, "W"),
        rationals(4, &dms(SAMPLE_LON)),
    ];
    let mut ifds = vec![ifd0, exif_ifd, gps];
    let next = thumbnail.map(|t| {
        ifds.push(vec![
            long(0x0201, 0xFFFE_0000),
            long(0x0202, t.len() as u32),
        ]);
        3
    });
    Tiff { ifds }.build(next, thumbnail.unwrap_or_default())
}

fn segment(out: &mut Vec<u8>, marker: u8, payload: &[u8]) {
    out.extend_from_slice(&[0xFF, marker]);
    out.extend_from_slice(&((payload.len() + 2) as u16).to_be_bytes());
    out.extend_from_slice(payload);
}

/// The image part of a sample JPEG: frame header, one Huffman table, one scan of made-up
/// entropy-coded bytes (with a stuffed `FF00` and a restart marker). Never decoded by Vestige.
fn jpeg_image(out: &mut Vec<u8>) {
    segment(out, 0xDB, &[0; 65]);
    segment(out, 0xC0, &[8, 0, 8, 0, 8, 1, 1, 0x11, 0]);
    segment(out, 0xC4, &[0; 17]);
    segment(out, 0xDA, &[1, 1, 0, 0, 63, 0]);
    out.extend_from_slice(&[0x12, 0x34, 0xFF, 0x00, 0x56, 0xFF, 0xD0, 0x78, 0x9A]);
    out.extend_from_slice(&[0xFF, 0xD9]);
}

/// A small JPEG with its own Exif and GPS (used as the thumbnail).
fn thumbnail_jpeg() -> Vec<u8> {
    let mut t = vec![0xFF, 0xD8];
    let mut app1 = b"Exif\0\0".to_vec();
    app1.extend(exif(THUMB_LAT, None));
    segment(&mut t, 0xE1, &app1);
    jpeg_image(&mut t);
    t
}

pub const SAMPLE_XMP: &str = r#"<x:xmpmeta xmlns:x="adobe:ns:meta/"><rdf:RDF xmlns:rdf="http://www.w3.org/1999/02/22-rdf-syntax-ns#"><rdf:Description xmlns:exif="http://ns.adobe.com/exif/1.0/" xmlns:xmp="http://ns.adobe.com/xap/1.0/" xmlns:dc="http://purl.org/dc/elements/1.1/" xmlns:photoshop="http://ns.adobe.com/photoshop/1.0/" exif:GPSLatitude="30,15.3N" exif:GPSLongitude="40,20.4W" xmp:CreatorTool="ExampleEdit 1.0" xmp:CreateDate="2001-02-03T04:05:06"><dc:creator><rdf:Seq><rdf:li>Sample Author</rdf:li></rdf:Seq></dc:creator><photoshop:City>Sample City</photoshop:City></rdf:Description></rdf:RDF></x:xmpmeta>"#;

/// A photo with everything: Exif (camera, dates, author, serial, GPS), an Exif thumbnail with
/// its own Exif and different GPS, XMP, IPTC by-line, a comment, the Adobe APP14 marker and an
/// ICC profile (both must be kept), and data after the end of the image.
#[must_use]
pub fn jpeg() -> Vec<u8> {
    let mut out = vec![0xFF, 0xD8];
    segment(&mut out, 0xE0, b"JFIF\0\x01\x01\0\0\x01\0\x01\0\0");
    let mut app1 = b"Exif\0\0".to_vec();
    app1.extend(exif(SAMPLE_LAT, Some(&thumbnail_jpeg())));
    segment(&mut out, 0xE1, &app1);
    let mut xmp = b"http://ns.adobe.com/xap/1.0/\0".to_vec();
    xmp.extend_from_slice(SAMPLE_XMP.as_bytes());
    segment(&mut out, 0xE1, &xmp);
    let mut icc = b"ICC_PROFILE\0\x01\x01".to_vec();
    icc.extend_from_slice(&[0; 12]);
    icc.extend_from_slice(b"mntr");
    icc.extend_from_slice(&[0; 112]);
    segment(&mut out, 0xE2, &icc);
    let mut iptc_data = vec![0x1C, 2, 80];
    iptc_data.extend_from_slice(&(SAMPLE_AUTHOR.len() as u16).to_be_bytes());
    iptc_data.extend_from_slice(SAMPLE_AUTHOR.as_bytes());
    let mut app13 = b"Photoshop 3.0\08BIM\x04\x04\0\0".to_vec();
    app13.extend_from_slice(&(iptc_data.len() as u32).to_be_bytes());
    app13.extend_from_slice(&iptc_data);
    if iptc_data.len() % 2 == 1 {
        app13.push(0);
    }
    segment(&mut out, 0xED, &app13);
    segment(&mut out, 0xEE, b"Adobe\0\x64\0\0\0\0\x01");
    segment(&mut out, 0xFE, b"Shot by Sample Author at Sample City");
    jpeg_image(&mut out);
    out.extend_from_slice(b"TRAILER Sample Author");
    out
}

fn png_chunk(out: &mut Vec<u8>, kind: &[u8; 4], data: &[u8]) {
    out.extend_from_slice(&(data.len() as u32).to_be_bytes());
    out.extend_from_slice(kind);
    out.extend_from_slice(data);
    out.extend_from_slice(&crate::crc::crc32(&[kind, data]).to_be_bytes());
}

fn zlib(data: &[u8]) -> Vec<u8> {
    let mut z = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::default());
    let _ = z.write_all(data);
    z.finish().unwrap_or_default()
}

/// A real 2×2 grey PNG with author and comment text (plain, compressed, international), XMP in
/// `iTXt`, Exif with GPS in `eXIf`, `tIME`, and data after `IEND`.
#[must_use]
pub fn png() -> Vec<u8> {
    let mut out = vec![0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A];
    png_chunk(&mut out, b"IHDR", &[0, 0, 0, 2, 0, 0, 0, 2, 8, 0, 0, 0, 0]);
    png_chunk(&mut out, b"gAMA", &45455u32.to_be_bytes());
    png_chunk(
        &mut out,
        b"tEXt",
        format!("Author\0{SAMPLE_AUTHOR}").as_bytes(),
    );
    let mut ztxt = b"Comment\0\0".to_vec();
    ztxt.extend(zlib(b"Made at Sample City"));
    png_chunk(&mut out, b"zTXt", &ztxt);
    let mut itxt = b"XML:com.adobe.xmp\0\0\0\0\0".to_vec();
    itxt.extend_from_slice(SAMPLE_XMP.as_bytes());
    png_chunk(&mut out, b"iTXt", &itxt);
    png_chunk(&mut out, b"eXIf", &exif(SAMPLE_LAT, None));
    png_chunk(&mut out, b"tIME", &[0x07, 0xD1, 2, 3, 4, 5, 6]);
    png_chunk(&mut out, b"IDAT", &zlib(&[0, 128, 128, 0, 128, 128]));
    png_chunk(&mut out, b"IEND", &[]);
    out.extend_from_slice(b"after IEND: Sample Author");
    out
}

/// A WebP with `VP8X` (EXIF and XMP flags set), an image chunk, `EXIF` with GPS and `XMP `.
#[must_use]
pub fn webp() -> Vec<u8> {
    let mut body = Vec::new();
    let mut add = |kind: &[u8; 4], data: &[u8]| {
        body.extend_from_slice(kind);
        body.extend_from_slice(&(data.len() as u32).to_le_bytes());
        body.extend_from_slice(data);
        if data.len() & 1 == 1 {
            body.push(0);
        }
    };
    add(b"VP8X", &[0x0C, 0, 0, 0, 1, 0, 0, 1, 0, 0]);
    add(
        b"VP8L",
        &[
            0x2F, 1, 0, 0, 0x10, 0x07, 0x10, 0x11, 0x11, 0x88, 0x88, 0xFE, 0x07, 0,
        ],
    );
    add(b"EXIF", &exif(SAMPLE_LAT, None));
    add(b"XMP ", SAMPLE_XMP.as_bytes());
    let mut out = b"RIFF".to_vec();
    out.extend_from_slice(&((body.len() + 4) as u32).to_le_bytes());
    out.extend_from_slice(b"WEBP");
    out.extend(body);
    out
}

/// The Exif block (from the TIFF header) used by every sample, with the made-up GPS.
pub(crate) fn exif_block(lat: (u32, u32, u32)) -> Vec<u8> {
    exif(lat, None)
}

pub use crate::bmff::samples::{MEDIA_DATA, SAMPLE_ISO6709, heic, mov, mp4};
pub use crate::office::samples::{docx, odt, pptx, xlsx};
pub use crate::pdf::samples::{OLD_AUTHOR, pdf};
