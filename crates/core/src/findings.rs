//! Stable finding IDs and a confidence level for every scored finding.
//!
//! An ID names *what* was found, not when: the same finding gets the same ID in every scan, so
//! exports can be compared over time and a later import can match them. IDs use only lower-case
//! ASCII letters, digits, `-` and `/`, and never contain an email address, a username or a
//! profile address.
//!
//! | Finding | ID |
//! |---|---|
//! | A checked password found in breach lists | `password` |
//! | A kind of data exposed in breaches | `data/<kind>` (e.g. `data/passwords`) |
//! | An email address listed in a breach | `breach/<breach-id>` |
//! | The same breach, scored for how recent it is | `recent/<breach-id>` |
//! | A public profile | `profile/<site>` |
//!
//! `<breach-id>` is the provider's breach identifier, `<site>` the site's name, both turned
//! into the allowed characters ([`slug`]).

use serde::{Deserialize, Serialize};

use crate::scan::ScanResult;
use crate::scoring::{Factor, Finding};

/// How sure the finding is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Confidence {
    /// Backed by a verified breach, a confirmed password match or a confirmed public profile.
    Confirmed,
    /// Backed only by breaches the provider has not verified (counted at reduced weight).
    Unverified,
}

/// One scored finding with its stable ID.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FindingRecord {
    pub id: String,
    pub factor: Factor,
    pub confidence: Confidence,
    /// Whole points this finding adds to the score (they sum to the score).
    pub points: u8,
    pub finding: Finding,
}

/// Lower-case ASCII letters and digits; anything else becomes `-` (no leading, trailing or
/// doubled dashes). Empty input gives `unknown`.
#[must_use]
pub fn slug(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        let c = c.to_ascii_lowercase();
        if c.is_ascii_lowercase() || c.is_ascii_digit() {
            out.push(c);
        } else if !out.ends_with('-') && !out.is_empty() {
            out.push('-');
        }
    }
    while out.ends_with('-') {
        out.pop();
    }
    if out.is_empty() {
        "unknown".to_owned()
    } else {
        out
    }
}

fn breach_id(scan: &ScanResult, title: &str) -> String {
    scan.breaches
        .iter()
        .find(|b| b.title == title)
        .map_or_else(|| slug(title), |b| slug(&b.id))
}

/// The stable ID of one finding in the context of its scan.
#[must_use]
pub fn finding_id(scan: &ScanResult, finding: &Finding) -> String {
    match finding {
        Finding::ExposedPassword { .. } => "password".to_owned(),
        Finding::ExposedData { kind, .. } => format!("data/{}", kind_id(*kind)),
        Finding::BreachListed { breach, .. } => {
            format!("breach/{}", breach_id(scan, &breach.title))
        }
        Finding::RecentBreach { breach, .. } => {
            format!("recent/{}", breach_id(scan, &breach.title))
        }
        Finding::PublicProfile { site, .. } => format!("profile/{}", slug(site)),
    }
}

/// Fixed names, part of the ID contract: never derived from type names, never renamed.
fn kind_id(kind: crate::scoring::ExposureKind) -> &'static str {
    use crate::scoring::ExposureKind as K;
    match kind {
        K::Passwords => "passwords",
        K::Financial => "financial",
        K::GovernmentId => "government-id",
        K::Sensitive => "sensitive",
        K::Phone => "phone",
        K::Address => "address",
        K::BirthDate => "birth-date",
        K::Name => "name",
        K::Username => "username",
        K::Location => "location",
    }
}

/// Every scored finding of a scan, in the order of the score breakdown, with ID and confidence.
#[must_use]
pub fn findings(scan: &ScanResult) -> Vec<FindingRecord> {
    scan.report
        .factors
        .iter()
        .flat_map(|f| f.contributions.iter().map(move |c| (f.factor, c)))
        .map(|(factor, c)| FindingRecord {
            id: finding_id(scan, &c.finding),
            factor,
            confidence: if c.finding.unverified() {
                Confidence::Unverified
            } else {
                Confidence::Confirmed
            },
            points: c.whole_points,
            finding: c.finding.clone(),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;
    use crate::scan::demo_result;

    #[test]
    fn slugs() {
        assert_eq!(slug("Example Shop 2025!"), "example-shop-2025");
        assert_eq!(slug("--A__b--"), "a-b");
        assert_eq!(slug("Café"), "caf");
        assert_eq!(slug("…"), "unknown");
    }

    #[test]
    fn demo_findings_have_stable_unique_safe_ids() {
        let scan = demo_result();
        let list = findings(&scan);
        assert!(!list.is_empty());
        let mut seen = std::collections::BTreeSet::new();
        for f in &list {
            assert!(seen.insert(f.id.clone()), "duplicate {}", f.id);
            assert!(
                f.id.chars()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-' || c == '/'),
                "{}",
                f.id
            );
            assert!(!f.id.contains('@'));
        }
        // Points add up to the score.
        assert_eq!(
            list.iter().map(|f| u32::from(f.points)).sum::<u32>(),
            u32::from(scan.report.score)
        );
        // Same scan, same IDs.
        let again: Vec<String> = findings(&demo_result()).into_iter().map(|f| f.id).collect();
        assert_eq!(again, list.iter().map(|f| f.id.clone()).collect::<Vec<_>>());
        assert!(list.iter().any(|f| f.id == "password"));
        assert!(list.iter().any(|f| f.id.starts_with("data/")));
        assert!(list.iter().any(|f| f.id.starts_with("breach/")));
        assert!(list.iter().any(|f| f.id.starts_with("profile/")));
    }

    #[test]
    fn unverified_breaches_are_marked() {
        let scan = demo_result();
        for f in findings(&scan) {
            assert_eq!(
                f.confidence == Confidence::Unverified,
                f.finding.unverified(),
                "{}",
                f.id
            );
        }
    }
}
