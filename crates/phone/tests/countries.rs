//! Fake or example numbers from several countries, with every field checked. Numbers used:
//! - North America: the 555-0100 to 555-0199 range NANPA keeps for fiction, in real area codes;
//! - United Kingdom: Ofcom's drama ranges (020 7946 0xxx London, 07700 900xxx mobile);
//! - France, Malaysia, Japan, and the UK mobile: libphonenumber's own example numbers.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use vestige_core::phone::{LineType, PhoneFacts};

fn read(raw: &str) -> PhoneFacts {
    let p = vestige_phone::parse(raw).expect(raw);
    vestige_phone::facts(&p.e164, p.read_as_plus_one).expect(raw)
}

fn area(f: &PhoneFacts) -> Option<(&str, &str)> {
    f.area.as_ref().map(|a| (a.en.as_str(), a.fr.as_str()))
}

#[test]
fn canada_reads_without_plus_and_gets_french_province_names() {
    let f = read("514 555 0123");
    assert!(f.read_as_plus_one && f.valid && f.possible);
    assert_eq!(f.masked, "+1 ••• ••• ••23");
    assert_eq!(f.region.as_deref(), Some("CA"));
    assert_eq!(f.country.as_ref().map(|c| c.fr.as_str()), Some("Canada"));
    assert_eq!(area(&f), Some(("Quebec", "Québec")));
    assert_eq!(f.line_type, LineType::FixedLineOrMobile);
    assert_eq!(f.carrier, None, "no carrier data for Canada");
    assert_eq!(f.time_zones, ["America/Toronto"]);
    // 819 and 418 are Quebec too (checked in Google's data, 2026-11-28).
    assert_eq!(area(&read("819-555-0100")), Some(("Quebec", "Québec")));
    assert_eq!(area(&read("(418) 555-0199")), Some(("Quebec", "Québec")));
    // Joined names keep each official French name; cities stay as the data writes them.
    let bc = read("+1 604 555 0101");
    assert_eq!(
        bc.area_broad.as_ref().map(|a| a.fr.as_str()),
        Some("Colombie-Britannique")
    );
    assert_eq!(
        area(&read("+1 902 555 0102")).map(|a| a.1),
        Some("Nouvelle-Écosse/Île-du-Prince-Édouard")
    );
    assert_eq!(
        area(&read("+1 867 555 0103")).map(|a| a.1),
        Some("Territoires du Nord-Ouest/Nunavut/Yukon")
    );
    let f = vestige_phone::formats("+15145550123").unwrap();
    assert_eq!(
        (
            f.international.as_str(),
            f.national.as_str(),
            f.e164.as_str()
        ),
        ("+1 514-555-0123", "(514) 555-0123", "+15145550123")
    );
}

#[test]
fn united_states() {
    let f = read("+1 201-555-0123");
    assert!(!f.read_as_plus_one && f.valid);
    assert_eq!(f.region.as_deref(), Some("US"));
    assert_eq!(
        f.country.as_ref().map(|c| c.fr.as_str()),
        Some("États-Unis")
    );
    assert_eq!(area(&f), Some(("New Jersey", "New Jersey")));
    assert_eq!(f.time_zones, ["America/New_York"]);
}

#[test]
fn france_has_carrier_but_no_area_data() {
    let f = read("+33 6 12 34 56 78");
    assert!(f.valid);
    assert_eq!(f.line_type, LineType::Mobile);
    assert_eq!(f.region.as_deref(), Some("FR"));
    assert_eq!(f.carrier.as_deref(), Some("SFR"));
    assert_eq!(f.area, None, "Google has no area file for +33");
    assert_eq!(f.time_zones, ["Europe/Paris"]);
    let fixed = read("+33 1 23 45 67 89");
    assert_eq!(
        (fixed.line_type, fixed.carrier.as_deref()),
        (LineType::FixedLine, None)
    );
    assert_eq!(
        vestige_phone::formats("+33612345678").unwrap().national,
        "06 12 34 56 78"
    );
}

#[test]
fn malaysia() {
    let f = read("+60 12-345 6789");
    assert_eq!((f.valid, f.line_type), (true, LineType::Mobile));
    assert_eq!(
        f.country.as_ref().map(|c| (c.en.as_str(), c.fr.as_str())),
        Some(("Malaysia", "Malaisie"))
    );
    assert_eq!(f.carrier.as_deref(), Some("Maxis"));
    assert_eq!(f.area, None);
    assert_eq!(
        f.time_zones,
        ["Asia/Kuching"],
        "as Google's data has it for +60"
    );
}

#[test]
fn united_kingdom_drama_and_example_numbers() {
    let london = read("+44 20 7946 0958");
    assert_eq!(
        (london.valid, london.line_type),
        (true, LineType::FixedLine)
    );
    assert_eq!(area(&london), Some(("London", "London")));
    assert_eq!(london.time_zones, ["Europe/London"]);
    let mobile = read("+44 7400 123456");
    assert_eq!(mobile.carrier.as_deref(), Some("Three"));
    assert_eq!(mobile.area, None, "UK mobiles are not geographical");
    // Ofcom's drama mobile range is not in use: not valid, but the country still shows.
    let drama = read("+44 7700 900123");
    assert!(!drama.valid);
    assert_eq!(drama.region.as_deref(), Some("GB"));
    assert_eq!(
        drama.country.as_ref().map(|c| c.en.as_str()),
        Some("United Kingdom")
    );
    assert!(drama.carrier.is_none() && drama.time_zones.is_empty() && drama.area.is_none());
}

#[test]
fn japan() {
    let tokyo = read("+81 3-1234-5678");
    assert_eq!(area(&tokyo), Some(("Tokyo", "Tokyo")));
    assert_eq!(tokyo.time_zones, ["Asia/Tokyo"]);
    let mobile = read("+81 90-1234-5678");
    assert_eq!(
        (mobile.line_type, mobile.carrier.as_deref()),
        (LineType::Mobile, Some("KDDI"))
    );
}

#[test]
fn bad_input_is_refused() {
    for raw in [
        "",
        "abc",
        "514-555-01x3",
        "1+514",
        "++15145550123",
        "<script>",
        &"1".repeat(41),
    ] {
        assert!(vestige_phone::parse(raw).is_err(), "{raw:?}");
    }
    let p = vestige_phone::parse("+15145550123").unwrap();
    assert!(
        !format!("{p:?}").contains("5550123"),
        "Debug never shows the number"
    );
}

#[test]
fn data_versions_match() {
    // The bundled files and rlibphonenumber's metadata come from the same libphonenumber tag.
    assert_eq!(vestige_phone_data::LIBPHONENUMBER_VERSION, "9.0.44");
    let lock = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../Cargo.lock"));
    assert!(
        lock.contains("name = \"rlibphonenumber\"\nversion = \"2.2.17\""),
        "bump both together"
    );
}
