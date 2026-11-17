//! CI check: every remediation card validates against `crates/remediation/schema/guide.schema.json`
//! (both languages for every text, a `last_verified` date, a source for every step).
//! Rules the schema cannot express are tested in `vestige-remediation`.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::fs;
use std::path::Path;

#[test]
fn every_guide_matches_the_json_schema() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../crates/remediation");
    let schema: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(root.join("schema/guide.schema.json")).unwrap())
            .unwrap();
    let mut schemas = boon::Schemas::new();
    let mut compiler = boon::Compiler::new();
    compiler
        .add_resource("vestige:guide.schema.json", schema)
        .unwrap();
    let index = compiler
        .compile("vestige:guide.schema.json", &mut schemas)
        .unwrap();

    let mut checked = 0;
    let mut failures = Vec::new();
    for entry in fs::read_dir(root.join("guides")).unwrap().flatten() {
        let path = entry.path();
        if path.extension().is_none_or(|e| e != "yaml") {
            continue;
        }
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        let yaml = fs::read_to_string(&path).unwrap();
        let value: serde_json::Value = match serde_saphyr::from_str(&yaml) {
            Ok(v) => v,
            Err(e) => {
                failures.push(format!("{name}: not YAML: {e}"));
                continue;
            }
        };
        if let Err(e) = schemas.validate(&value, index) {
            failures.push(format!("{name}: {e:#}"));
        }
        checked += 1;
    }
    assert!(failures.is_empty(), "{}", failures.join("\n\n"));
    assert!(
        checked >= 10,
        "expected at least 10 guides, found {checked}"
    );
}

#[test]
fn the_schema_rejects_a_card_without_french_or_date() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../crates/remediation");
    let schema: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(root.join("schema/guide.schema.json")).unwrap())
            .unwrap();
    let mut schemas = boon::Schemas::new();
    let mut compiler = boon::Compiler::new();
    compiler.add_resource("vestige:test.json", schema).unwrap();
    let index = compiler.compile("vestige:test.json", &mut schemas).unwrap();
    let card = serde_json::json!({
        "id": "x", "name": "X", "domains": ["x.example.com"], "last_verified": "2026-11-15",
        "sources": [{"id": "s", "url": "https://x.example.com/help", "lang": "en",
                     "title": "Help", "checked": "2026-11-15"}],
        "actions": [{"id": "a", "kind": "password",
                     "title": {"en": "T", "fr": "T"}, "body": {"en": "B", "fr": "B"},
                     "verified": {"en": true, "fr": false}, "sources": ["s"]}]
    });
    assert!(schemas.validate(&card, index).is_ok());
    let mut no_fr = card.clone();
    no_fr["actions"][0]["title"] = serde_json::json!({"en": "T"});
    assert!(schemas.validate(&no_fr, index).is_err());
    let mut no_date = card.clone();
    no_date.as_object_mut().unwrap().remove("last_verified");
    assert!(schemas.validate(&no_date, index).is_err());
    let mut bad_url = card;
    bad_url["sources"][0]["url"] = "http://x.example.com".into();
    assert!(schemas.validate(&bad_url, index).is_err());
}

#[test]
fn card_site_names_exist_in_the_bundled_site_list() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let data: serde_json::Value = serde_json::from_str(
        &fs::read_to_string(root.join("crates/wmn-data/data/wmn-data.json")).unwrap(),
    )
    .unwrap();
    let names: Vec<&str> = data["sites"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|s| s["name"].as_str())
        .collect();
    for entry in fs::read_dir(root.join("crates/remediation/guides"))
        .unwrap()
        .flatten()
    {
        let yaml = fs::read_to_string(entry.path()).unwrap();
        let card: serde_json::Value = serde_saphyr::from_str(&yaml).unwrap();
        for site in card["wmn_sites"].as_array().into_iter().flatten() {
            let site = site.as_str().unwrap();
            assert!(
                names.contains(&site),
                "{}: `{site}` is not a WhatsMyName site name, so profile findings would never match",
                entry.path().display()
            );
        }
    }
}
