//! DB-IP Lite databases, bundled unmodified (no download at runtime).
//!
//! IP Geolocation by DB-IP (<https://db-ip.com>), licensed under the Creative Commons
//! Attribution 4.0 International License (<https://creativecommons.org/licenses/by/4.0/>).
//! DB-IP's terms say part of its data comes from GeoNames (<https://www.geonames.org>), under
//! CC BY 3.0. See `README.md`.
//!
//! This crate only exposes the files as bytes. Reading them (with `maxminddb`, from bytes)
//! lives in `vestige-connections` (Vestige's own code, Apache-2.0).

#![no_std]

/// `dbip-country-lite-2026-12.mmdb`, byte for byte as published (after un-gzipping).
pub const COUNTRY_MMDB: &[u8] = include_bytes!("../data/dbip-country-lite-2026-12.mmdb");

/// `dbip-asn-lite-2026-12.mmdb`, byte for byte as published (after un-gzipping).
pub const ASN_MMDB: &[u8] = include_bytes!("../data/dbip-asn-lite-2026-12.mmdb");

/// SHA-256 of [`COUNTRY_MMDB`] and [`ASN_MMDB`] (checked by tests, so the files stay unmodified).
pub const COUNTRY_SHA256: &str = "83d74f5ddede7aa8a842e4025318f5428e06db969593a9210b92c80b17c09c1d";
pub const ASN_SHA256: &str = "c9d3c3f57a9dc394e754094f5ff8d596857066efd4a5a862afe817bc97b98f66";

/// ISO code → English and French country names, derived from [`COUNTRY_MMDB`] by
/// `crates/connections/examples/country_names.rs` (`code<TAB>en<TAB>fr` lines, `#` comments).
/// Same licence and attribution as the database.
pub const COUNTRY_NAMES: &str = include_str!("../data/country-names.tsv");

/// Edition (DB-IP releases the Lite databases monthly).
pub const EDITION: &str = "2026-12";

/// Attribution text and link, as DB-IP suggests.
pub const ATTRIBUTION: &str = "IP Geolocation by DB-IP";
pub const ATTRIBUTION_URL: &str = "https://db-ip.com";

/// License of the databases.
pub const LICENSE_NAME: &str = "CC BY 4.0";
pub const LICENSE_URL: &str = "https://creativecommons.org/licenses/by/4.0/";

/// GeoNames, named by DB-IP's terms of service as a source of part of its data.
pub const GEONAMES_ATTRIBUTION: &str = "GeoNames";
pub const GEONAMES_URL: &str = "https://www.geonames.org";
pub const GEONAMES_LICENSE_NAME: &str = "CC BY 3.0";
pub const GEONAMES_LICENSE_URL: &str = "https://creativecommons.org/licenses/by/3.0/";
