//! The bundled files are byte for byte the libphonenumber release (SHA256SUMS), and every
//! file is listed and embedded.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use sha2::{Digest, Sha256};
use std::path::Path;

#[test]
fn every_data_file_matches_its_checksum() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("data");
    let mut count = 0;
    for line in vestige_phone_data::SHA256SUMS.lines() {
        let (sum, path) = line.split_once("  ").expect("sha256sum format");
        let bytes = std::fs::read(root.join(path)).expect(path);
        assert_eq!(hex::encode(Sha256::digest(&bytes)), sum, "{path} changed");
        count += 1;
    }
    let embedded = vestige_phone_data::GEOCODING_EN.len()
        + vestige_phone_data::GEOCODING_FR.len()
        + vestige_phone_data::CARRIER_EN.len()
        + 1;
    assert_eq!(
        count, embedded,
        "SHA256SUMS and the embedded files disagree"
    );
    assert_eq!(count, 371);
}

#[test]
fn embedded_text_is_the_file_text() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("data");
    for (code, text) in vestige_phone_data::GEOCODING_EN {
        let file = std::fs::read_to_string(root.join(format!("geocoding/en/{code}.txt"))).unwrap();
        assert_eq!(&file, text);
    }
    assert!(vestige_phone_data::TIMEZONES.contains("1418|America/Toronto"));
}
