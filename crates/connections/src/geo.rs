//! Offline country and network owner, from the bundled DB-IP Lite databases.
//!
//! Read with `maxminddb` from the bytes embedded in `vestige-dbip-data` (never memory-mapped,
//! never downloaded). A lookup is a local search in those bytes: nothing leaves the computer.
//! Only internet addresses are looked up (the caller, `analyze_with`, skips the others).

use std::collections::BTreeMap;
use std::net::IpAddr;

use maxminddb::Reader;
use serde::Deserialize;
use vestige_core::connections::{Country, Localized, Network, Place};

/// The two databases, ready for lookups.
pub struct Geo {
    country: Reader<&'static [u8]>,
    asn: Reader<&'static [u8]>,
}

impl std::fmt::Debug for Geo {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Geo")
            .field("edition", &vestige_dbip_data::EDITION)
            .finish_non_exhaustive()
    }
}

/// A bundled database could not be opened (prevented by the tests below).
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("the bundled address database could not be read")]
pub struct GeoError;

#[derive(Deserialize)]
struct CountryRecord<'a> {
    #[serde(borrow)]
    country: Option<CountryNames<'a>>,
}

#[derive(Deserialize)]
struct CountryNames<'a> {
    iso_code: Option<&'a str>,
    #[serde(borrow)]
    names: Option<BTreeMap<&'a str, &'a str>>,
}

#[derive(Deserialize)]
struct AsnRecord<'a> {
    autonomous_system_number: Option<u32>,
    autonomous_system_organization: Option<&'a str>,
}

impl Geo {
    /// Opens the databases bundled in this build.
    ///
    /// # Errors
    /// [`GeoError`] if a bundled file is not a valid database.
    pub fn bundled() -> Result<Self, GeoError> {
        Ok(Self {
            country: Reader::from_source(vestige_dbip_data::COUNTRY_MMDB).map_err(|_| GeoError)?,
            asn: Reader::from_source(vestige_dbip_data::ASN_MMDB).map_err(|_| GeoError)?,
        })
    }

    /// Country and network owner of one address, as far as the databases know.
    #[must_use]
    pub fn locate(&self, ip: IpAddr) -> Option<Place> {
        let country = self
            .country
            .lookup(ip)
            .ok()
            .and_then(|r| r.decode::<CountryRecord<'_>>().ok().flatten())
            .and_then(|r| r.country)
            .and_then(|c| {
                let code = c.iso_code?.to_owned();
                let names = c.names.unwrap_or_default();
                let en = names.get("en").copied().unwrap_or(code.as_str()).to_owned();
                let fr = names.get("fr").copied().unwrap_or(en.as_str()).to_owned();
                Some(Country {
                    code,
                    name: Localized { en, fr },
                })
            });
        let network = self
            .asn
            .lookup(ip)
            .ok()
            .and_then(|r| r.decode::<AsnRecord<'_>>().ok().flatten())
            .and_then(|r| {
                Some(Network {
                    asn: r.autonomous_system_number?,
                    owner: r
                        .autonomous_system_organization
                        .unwrap_or_default()
                        .to_owned(),
                })
            });
        (country.is_some() || network.is_some()).then_some(Place { country, network })
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn bundled_databases_open_and_have_the_expected_kind() {
        let geo = Geo::bundled().unwrap();
        let country_type = &geo.country.metadata().database_type;
        let asn_type = &geo.asn.metadata().database_type;
        assert!(
            country_type.to_lowercase().contains("country"),
            "{country_type}"
        );
        assert!(asn_type.to_lowercase().contains("asn"), "{asn_type}");
    }

    #[test]
    fn records_decode_with_french_and_english_names() {
        // Walk the first networks of each database (no address written here): the record shape
        // must be what `locate` expects.
        let geo = Geo::bundled().unwrap();
        let mut countries = 0;
        for item in geo.country.networks(Default::default()).unwrap().take(2000) {
            let item = item.unwrap();
            if let Some(rec) = item.decode::<CountryRecord<'_>>().unwrap()
                && let Some(c) = rec.country
            {
                let names = c.names.unwrap();
                assert!(c.iso_code.is_some_and(|code| code.len() == 2));
                assert!(names.contains_key("en") && names.contains_key("fr"));
                countries += 1;
            }
        }
        assert!(countries > 100, "{countries}");
        let mut networks = 0;
        for item in geo.asn.networks(Default::default()).unwrap().take(2000) {
            if let Some(rec) = item.unwrap().decode::<AsnRecord<'_>>().unwrap() {
                assert!(rec.autonomous_system_number.is_some());
                networks += 1;
            }
        }
        assert!(networks > 100, "{networks}");
    }

    #[test]
    fn attribution_text_names_the_bundled_edition() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../i18n/locales");
        for (file, word) in [("en-CA/main.ftl", "edition"), ("fr-CA/main.ftl", "édition")] {
            let text = std::fs::read_to_string(root.join(file)).unwrap();
            let expected = format!("{word} {}", vestige_dbip_data::EDITION);
            for key in ["attribution-dbip =", "conn-attribution ="] {
                let line = text.lines().find(|l| l.starts_with(key)).unwrap();
                assert!(line.contains(&expected), "{file} {key}: {line}");
            }
        }
    }

    #[test]
    fn documentation_and_private_addresses_are_not_placed() {
        let geo = Geo::bundled().unwrap();
        for ip in ["192.0.2.1", "198.51.100.7", "203.0.113.42", "2001:db8::1"] {
            assert_eq!(geo.locate(ip.parse().unwrap()), None, "{ip}");
        }
        assert_eq!(geo.locate(IpAddr::from([10, 0, 0, 1])), None);
    }
}
