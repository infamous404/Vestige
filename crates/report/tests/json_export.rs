//! Every JSON export matches its documented schema and carries nothing private.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::path::Path;

use vestige_core::CalendarDate;
use vestige_core::plan::build_plan;
use vestige_core::scan::demo_result;
use vestige_report::json::{JsonOptions, export, export_text};

fn schema() -> (boon::Schemas, boon::SchemaIndex) {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/schema/vestige-export-v1.schema.json");
    let value: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    let mut schemas = boon::Schemas::new();
    let mut compiler = boon::Compiler::new();
    compiler
        .add_resource("urn:vestige:export:v1", value)
        .unwrap();
    let index = compiler
        .compile("urn:vestige:export:v1", &mut schemas)
        .unwrap();
    (schemas, index)
}

fn options(full_details: bool) -> JsonOptions {
    JsonOptions {
        full_details,
        resolved: std::iter::once("password-manager".to_owned()).collect(),
        app_version: "0.1.0".into(),
        exported_on: Some(CalendarDate {
            year: 2026,
            month: 11,
            day: 18,
        }),
        phones: vec![fake_phone()],
    }
}

/// A Quebec number in NANPA's fiction range, as `vestige-phone` reads it.
fn fake_phone() -> vestige_core::phone::PhoneFacts {
    use vestige_core::connections::Localized;
    let quebec = Localized {
        en: "Quebec".into(),
        fr: "Québec".into(),
    };
    vestige_core::phone::PhoneFacts {
        masked: "+1 ••• ••• ••23".into(),
        valid: true,
        possible: true,
        country_code: 1,
        region: Some("CA".into()),
        country: Some(Localized {
            en: "Canada".into(),
            fr: "Canada".into(),
        }),
        area: Some(quebec.clone()),
        area_broad: Some(quebec),
        line_type: vestige_core::phone::LineType::FixedLineOrMobile,
        carrier: None,
        time_zones: vec!["America/Toronto".into()],
        read_as_plus_one: true,
    }
}

#[test]
fn exports_match_the_schema_with_and_without_full_details() {
    let (schemas, index) = schema();
    let scan = demo_result();
    let plan = build_plan(&scan, &[]);
    for full in [false, true] {
        let value = export(&scan, &plan.steps, &options(full));
        if let Err(e) = schemas.validate(&value, index) {
            panic!("export (full details {full}) does not match the schema: {e}");
        }
        let found = &value["profiles"]["found"];
        assert!(found.as_array().is_some_and(|a| !a.is_empty()));
        // Profile addresses only with full details.
        assert_eq!(found[0].get("url").is_some(), full);
        // Phones: masked always; area, carrier and time zones only with full details.
        let phone = &value["phones"][0];
        assert_eq!(phone["masked"], "+1 ••• ••• ••23");
        assert_eq!(phone["line_type"], "fixed-or-mobile");
        assert_eq!(phone.get("area").is_some(), full);
        assert_eq!(phone.get("time_zones").is_some(), full);
        assert!(!value.to_string().contains("5550123"));
    }
}

#[test]
fn nothing_private_is_exported() {
    let scan = demo_result();
    let plan = build_plan(&scan, &[]);
    let text = export_text(&scan, &plan.steps, &options(false));
    // Every email-looking string is masked.
    for word in text.split(|c: char| c == '"' || c.is_whitespace()) {
        if word.contains('@') {
            assert!(word.contains('•'), "unmasked address-like text: {word}");
        }
    }
    for forbidden in [
        "user_ref",
        "email_ref",
        "password_hash",
        "sha1",
        "http://",
        "https://",
    ] {
        assert!(!text.contains(forbidden), "{forbidden}");
    }
    // Stable IDs and confidence are there.
    let value: serde_json::Value = serde_json::from_str(&text).unwrap();
    let findings = value["findings"].as_array().unwrap();
    assert!(findings.iter().any(|f| f["id"] == "password"));
    assert!(findings.iter().all(|f| f["confidence"].is_string()));
    assert_eq!(value["format"], "vestige-export");
    assert_eq!(value["schema_version"], 1);
    // Plan steps carry their kind, not a field name.
    let kinds: Vec<&str> = value["plan"]
        .as_array()
        .unwrap()
        .iter()
        .map(|s| s["kind"].as_str().unwrap())
        .collect();
    assert!(kinds.contains(&"leaked_password"), "{kinds:?}");
    assert!(kinds.iter().all(|k| !k.is_empty() && *k != "type"));
}

#[test]
fn the_same_result_gives_the_same_export() {
    let scan = demo_result();
    let plan = build_plan(&scan, &[]);
    assert_eq!(
        export_text(&scan, &plan.steps, &options(false)),
        export_text(&scan, &plan.steps, &options(false))
    );
}
