//! JSON export of the latest result (format `vestige-export`, schema version 1).
//!
//! The format is documented in `docs/export-format.md` and described by the JSON Schema
//! `docs/schema/vestige-export-v1.schema.json`; a test validates every export against it.
//!
//! Same privacy rules as the PDF: email addresses are always masked ("Email 1 (j•••@e•••.com)"),
//! usernames are masked, a checked password is never included (only whether it was found and
//! how often), and public profile addresses appear only when the user ticks "include full
//! details". Built on this computer, no network.

use serde_json::{Value, json};
use vestige_core::breach::BreachDate;
use vestige_core::date::CalendarDate;
use vestige_core::findings::findings;
use vestige_core::plan::PlanStep;
use vestige_core::scan::{PasswordOutcome, ScanResult};

/// Format name and version written in every export.
pub const FORMAT: &str = "vestige-export";
pub const SCHEMA_VERSION: u32 = 1;

/// What goes into the export besides the result.
#[derive(Debug, Clone, Default)]
pub struct JsonOptions {
    /// Include public profile addresses (they contain the username).
    pub full_details: bool,
    /// Keys of the plan steps the user marked resolved.
    pub resolved: std::collections::BTreeSet<String>,
    /// Vestige's version.
    pub app_version: String,
    /// The day of the export (no time of day).
    pub exported_on: Option<CalendarDate>,
    /// Facts of the user's phone numbers (masked; area, carrier and time zones only with
    /// `full_details`).
    pub phones: Vec<vestige_core::phone::PhoneFacts>,
}

fn calendar(d: CalendarDate) -> String {
    format!("{:04}-{:02}-{:02}", d.year, d.month, d.day)
}

fn breach_date(d: Option<BreachDate>) -> Value {
    match d {
        None => Value::Null,
        Some(BreachDate {
            year, month: None, ..
        }) => json!(format!("{year:04}")),
        Some(BreachDate {
            year,
            month: Some(m),
            day: None,
        }) => json!(format!("{year:04}-{m:02}")),
        Some(BreachDate {
            year,
            month: Some(m),
            day: Some(d),
        }) => json!(format!("{year:04}-{m:02}-{d:02}")),
    }
}

/// Serde name of a value that serialises to a plain string (enums with `rename_all`).
fn name<T: serde::Serialize>(value: &T) -> Value {
    serde_json::to_value(value).unwrap_or(Value::Null)
}

/// The export as a JSON value.
#[must_use]
pub fn export(scan: &ScanResult, plan: &[PlanStep], options: &JsonOptions) -> Value {
    let emails: Vec<Value> = scan
        .emails
        .iter()
        .enumerate()
        .map(|(i, e)| {
            let status = if e.problem.is_none() && !e.from_cache {
                "checked"
            } else if e.fetched_at.is_some() {
                "saved_result"
            } else {
                "not_checked"
            };
            json!({
                "label": format!("Email {}", i + 1),
                "masked": e.masked,
                "breaches": e.breach_count,
                "status": status,
            })
        })
        .collect();

    let password = match &scan.password {
        None => Value::Null,
        Some(PasswordOutcome::Checked { times_seen }) => {
            json!({ "checked": true, "found": *times_seen > 0, "times_seen": times_seen })
        }
        Some(PasswordOutcome::NotChecked { .. }) => {
            json!({ "checked": false, "found": false, "times_seen": 0 })
        }
    };

    let findings: Vec<Value> = findings(scan)
        .into_iter()
        .map(|f| {
            json!({
                "id": f.id,
                "factor": name(&f.factor),
                "confidence": name(&f.confidence),
                "points": f.points,
            })
        })
        .collect();

    let mut seen = std::collections::BTreeSet::new();
    let breaches: Vec<Value> = scan
        .breaches
        .iter()
        .filter(|b| seen.insert(b.id.clone()))
        .map(|b| {
            json!({
                "id": vestige_core::findings::slug(&b.id),
                "title": b.title,
                "date": breach_date(b.date),
                "verified": b.verified,
                "data": b.data_classes.iter().map(name).collect::<Vec<_>>(),
            })
        })
        .collect();

    let profiles = scan.profiles.as_ref().map_or(Value::Null, |p| {
        let found: Vec<Value> = p
            .found()
            .map(|h| {
                let mut entry = json!({
                    "site": h.site,
                    "category": h.category,
                    "sensitive": h.sensitive,
                    "username": h.username,
                });
                if options.full_details {
                    entry["url"] = json!(h.url);
                }
                entry
            })
            .collect();
        json!({
            "dataset": p.dataset,
            "checked_at": p.checked_at,
            "planned": p.planned,
            "checked": p.checked,
            "found": found,
            "uncertain": p.uncertain().count(),
        })
    });

    let plan: Vec<Value> = plan
        .iter()
        .map(|s| {
            let kind = serde_json::to_value(&s.kind)
                .ok()
                .and_then(|v| match v {
                    Value::String(k) => Some(k),
                    // Internally tagged (`{"type": "leaked_password", ...}`).
                    Value::Object(map) => {
                        map.get("type").and_then(Value::as_str).map(str::to_owned)
                    }
                    _ => None,
                })
                .unwrap_or_default();
            json!({
                "key": s.key,
                "kind": kind,
                "resolved": options.resolved.contains(&s.key),
            })
        })
        .collect();

    let phones: Vec<Value> = options
        .phones
        .iter()
        .enumerate()
        .map(|(i, f)| {
            let mut v = json!({
                "label": format!("Phone {}", i + 1),
                "masked": f.masked,
                "valid": f.valid,
                "country_code": f.country_code,
                "region": f.region,
                "line_type": f.line_type.id(),
            });
            if options.full_details {
                v["area"] = json!(f.area.as_ref().map(|a| &a.en));
                v["original_carrier"] = json!(f.carrier);
                v["time_zones"] = json!(f.time_zones);
            }
            v
        })
        .collect();

    json!({
        "format": FORMAT,
        "schema_version": SCHEMA_VERSION,
        "app_version": options.app_version,
        "exported_on": options.exported_on.map(calendar),
        "demo": scan.demo,
        "score": {
            "value": scan.report.score,
            "level": name(&scan.report.level),
            "weights_version": scan.report.weights_version,
            "as_of": calendar(scan.as_of),
        },
        "checks": {
            "breaches_checked_at": scan.breaches_checked_at,
            "usernames_checked_at": scan.profiles.as_ref().map(|p| p.checked_at),
        },
        "emails": emails,
        "password": password,
        "findings": findings,
        "breaches": breaches,
        "profiles": profiles,
        "phones": phones,
        "plan": plan,
    })
}

/// The export as pretty-printed text.
#[must_use]
pub fn export_text(scan: &ScanResult, plan: &[PlanStep], options: &JsonOptions) -> String {
    serde_json::to_string_pretty(&export(scan, plan, options)).unwrap_or_default()
}
