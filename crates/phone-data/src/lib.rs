//! Google libphonenumber's geocoding, carrier and time-zone files, bundled unmodified (no
//! download at run time).
//!
//! Copyright The Libphonenumber Authors, licensed under the Apache License, Version 2.0
//! (`data/LICENSE`). Source, tag and refresh steps: `README.md`.
//!
//! Each file is `prefix|value` lines (the prefix starts with the country calling code) plus
//! `#` comments. This crate only exposes the text; reading it lives in `vestige-phone`.

#![no_std]

include!(concat!(env!("OUT_DIR"), "/files.rs"));

/// `data/timezones/map_data.txt`: `prefix|zone&zone…` (IANA names).
pub const TIMEZONES: &str = include_str!("../data/timezones/map_data.txt");

/// `SHA256SUMS` of every data file (checked by tests, so the files stay unmodified).
pub const SHA256SUMS: &str = include_str!("../data/SHA256SUMS");

/// The libphonenumber release the files come from. Must match the metadata version of the
/// `rlibphonenumber` crate (checked by a test in `vestige-phone`).
pub const LIBPHONENUMBER_VERSION: &str = "9.0.45";

/// Release date of that tag (shown in Advanced).
pub const RELEASE_DATE: &str = "2026-12-04";

/// Credit line.
pub const ATTRIBUTION: &str = "libphonenumber, The Libphonenumber Authors (Google)";
pub const ATTRIBUTION_URL: &str = "https://github.com/google/libphonenumber";
pub const LICENSE_NAME: &str = "Apache-2.0";
