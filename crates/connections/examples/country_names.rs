//! Writes the country-name table derived from the bundled DB-IP country database (developer
//! step, run after each DB-IP refresh; see `docs/release-checklist.md`):
//!
//! `cargo run --release -p vestige-connections --example country_names > crates/dbip-data/data/country-names.tsv`
//!
//! One line per ISO code: `code<TAB>English<TAB>French` (French falls back to English when
//! DB-IP has none). Reading the whole database takes a few seconds, which is why the app uses
//! this table instead of walking the database at run time.
#![allow(clippy::unwrap_used, clippy::print_stdout)]

use std::collections::BTreeMap;

#[derive(serde::Deserialize)]
struct Record {
    country: Option<Country>,
}

#[derive(serde::Deserialize)]
struct Country {
    iso_code: Option<String>,
    names: Option<BTreeMap<String, String>>,
}

fn main() {
    let reader = maxminddb::Reader::from_source(vestige_dbip_data::COUNTRY_MMDB).unwrap();
    let mut names: BTreeMap<String, (String, String)> = BTreeMap::new();
    for item in reader.networks(Default::default()).unwrap() {
        let Some(country) = item
            .unwrap()
            .decode::<Record>()
            .unwrap()
            .and_then(|r| r.country)
        else {
            continue;
        };
        let (Some(code), Some(n)) = (country.iso_code, country.names) else {
            continue;
        };
        names.entry(code).or_insert_with(|| {
            let en = n.get("en").cloned().unwrap_or_default();
            let fr = n.get("fr").cloned().unwrap_or_else(|| en.clone());
            (en, fr)
        });
    }
    println!(
        "# Country names derived from {} (DB-IP Lite {}, CC BY 4.0), by",
        vestige_dbip_data::ATTRIBUTION,
        vestige_dbip_data::EDITION
    );
    println!("# crates/connections/examples/country_names.rs. Do not edit by hand.");
    for (code, (en, fr)) in names {
        if !en.is_empty() {
            println!("{code}\t{en}\t{fr}");
        }
    }
}
