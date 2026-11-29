//! Google's own example numbers (libphonenumber metadata) for every region and every type:
//! each must read back as valid, with the same type and region, and every field must come from
//! the data. Catches a wrong mapping or a data file that does not match the metadata.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::print_stdout)]

use vestige_core::phone::LineType;

#[test]
fn every_example_number_reads_back() {
    let mut checked = 0;
    let mut problems = Vec::new();
    let mut no_name = std::collections::BTreeSet::new();
    for region in vestige_phone::regions() {
        for t in LineType::ALL {
            // Not a metadata type: libphonenumber answers with a fixed-line example.
            if matches!(t, LineType::Unknown | LineType::FixedLineOrMobile) {
                continue;
            }
            let Some(e164) = vestige_phone::example(&region, t) else {
                continue;
            };
            checked += 1;
            let f = vestige_phone::facts(&e164, false).expect("example parses");
            let type_ok = f.line_type == t
                // libphonenumber says "fixed line or mobile" when both patterns match.
                || (matches!(t, LineType::FixedLine | LineType::Mobile)
                    && f.line_type == LineType::FixedLineOrMobile);
            if !f.valid || !f.possible || !type_ok {
                problems.push(format!(
                    "{region} {t:?} {}: valid={} type={:?}",
                    f.masked, f.valid, f.line_type
                ));
            }
            // Regions that share a calling code (+1, +7, +44, +47, +61...): a number that
            // belongs to the whole plan (toll-free, mobile in some) reads as the main region.
            let same_plan = f.region.as_deref().map(calling_code) == Some(calling_code(&region));
            if f.region.as_deref() != Some(region.as_str()) && !same_plan {
                problems.push(format!("{region} {t:?}: region {:?}", f.region));
            }
            if f.country.is_none() {
                no_name.insert(region.clone());
            }
            if f.time_zones.is_empty() {
                problems.push(format!("{region} {t:?}: no time zone"));
            }
        }
    }
    println!("checked {checked} example numbers");
    // Regions DB-IP has no name for: the window shows the code. Kept short on purpose.
    let no_name: Vec<_> = no_name.into_iter().collect();
    assert_eq!(no_name, ["AC", "TA"], "regions without a country name");
    assert!(checked > 1000, "only {checked} examples");
    assert!(
        problems.is_empty(),
        "{} problems:\n{}",
        problems.len(),
        problems.join("\n")
    );
}

fn calling_code(region: &str) -> i32 {
    let util = &rlibphonenumber::PHONE_NUMBER_UTIL;
    let r = util
        .get_supported_regions()
        .find(|r| format!("{r:?}") == region)
        .unwrap();
    util.get_country_code_for_region(r).unwrap()
}
