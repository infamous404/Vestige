//! The WhatsMyName dataset, bundled unmodified (no download at runtime).
//!
//! Source: <https://github.com/WebBreacher/WhatsMyName>, commit
//! `abcb19d6809f0e963e353819c571133b45b6a106` (final dataset, 2026-11-09).
//! Copyright (C) 2015-2026 Micah Hoffman and the WhatsMyName contributors, licensed under the
//! Creative Commons Attribution-ShareAlike 4.0 International License
//! (<https://creativecommons.org/licenses/by-sa/4.0/>). See `README.md` and `LICENSE.md`.
//!
//! This crate only exposes the file as text. Parsing and filtering live in
//! `vestige-providers` (Vestige's own code, MIT OR Apache-2.0).

#![no_std]

/// `wmn-data.json`, byte for byte as published.
pub const WMN_DATA_JSON: &str = include_str!("../data/wmn-data.json");

/// SHA-256 of [`WMN_DATA_JSON`] (checked by tests, so the file stays unmodified).
pub const WMN_DATA_SHA256: &str =
    "a8b8385bee4b4c79f1fcdd458749ec89ba9d8dab94230353d09020b90b436324";

/// Upstream commit the file was taken from.
pub const SOURCE_COMMIT: &str = "abcb19d6809f0e963e353819c571133b45b6a106";

/// Date of that dataset (the project's final update).
pub const DATASET_DATE: &str = "2026-11-09";

/// Upstream repository.
pub const SOURCE_URL: &str = "https://github.com/WebBreacher/WhatsMyName";

/// License of the dataset.
pub const LICENSE_NAME: &str = "CC BY-SA 4.0";

/// License text link.
pub const LICENSE_URL: &str = "https://creativecommons.org/licenses/by-sa/4.0/";
