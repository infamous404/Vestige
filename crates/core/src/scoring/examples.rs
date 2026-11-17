//! Worked examples from `docs/scoring.md`, built from **fake** data only.
//!
//! Tests check that the documented numbers match the code. Demo mode (step 6) can reuse them.

use crate::{Breach, BreachDate, CalendarDate, DataClass, PasswordExposure, PasswordRisk};
use crate::{ProfileExposure, ProviderId};

use super::ScoreInput;

/// Scan date used by every worked example.
pub const AS_OF: CalendarDate = CalendarDate {
    year: 2026,
    month: 11,
    day: 15,
};

/// A named example scenario.
#[derive(Debug, Clone)]
pub struct Example {
    /// Stable id, used as an anchor in the docs.
    pub id: &'static str,
    pub title: &'static str,
    pub breaches: Vec<Breach>,
    pub passwords: Vec<PasswordExposure>,
    pub profiles: Vec<ProfileExposure>,
}

impl Example {
    #[must_use]
    pub fn input(&self) -> ScoreInput<'_> {
        ScoreInput {
            breaches: &self.breaches,
            passwords: &self.passwords,
            profiles: &self.profiles,
            as_of: AS_OF,
        }
    }
}

/// All worked examples, in the order they appear in the docs.
#[must_use]
pub fn all() -> Vec<Example> {
    vec![clean(), old_breach(), recent_leak(), typical(), heavy()]
}

/// Nothing found.
#[must_use]
pub fn clean() -> Example {
    Example {
        id: "clean",
        title: "Nothing found",
        breaches: vec![],
        passwords: vec![PasswordExposure { times_seen: 0 }],
        profiles: vec![],
    }
}

/// One breach from 2014 with a hashed password.
#[must_use]
pub fn old_breach() -> Example {
    Example {
        id: "old-breach",
        title: "One old breach",
        breaches: vec![breach(
            "OldPhotoSite",
            "2014-05",
            &[D::EmailAddresses, D::Passwords],
        )],
        passwords: vec![],
        profiles: vec![],
    }
}

/// One recent breach with contact details; the checked password is clean.
#[must_use]
pub fn recent_leak() -> Example {
    Example {
        id: "recent-leak",
        title: "One recent leak of contact details",
        breaches: vec![breach(
            "SampleTravel",
            "2026-08-02",
            &[
                D::EmailAddresses,
                D::Names,
                D::PhysicalAddresses,
                D::DatesOfBirth,
                D::PhoneNumbers,
            ],
        )],
        passwords: vec![PasswordExposure { times_seen: 0 }],
        profiles: vec![],
    }
}

/// Three breaches of different ages (one unverified), a reused password that is in breach lists,
/// and three public profiles (one on a dating site).
#[must_use]
pub fn typical() -> Example {
    Example {
        id: "typical",
        title: "Typical: three breaches, a leaked password and three public profiles",
        breaches: vec![
            breach(
                "ExampleShop",
                "2025-03-14",
                &[D::EmailAddresses, D::Passwords, D::Names, D::PhoneNumbers],
            ),
            unverified(breach(
                "DemoForum",
                "2019",
                &[D::EmailAddresses, D::Usernames, D::IpAddresses],
            )),
            breach(
                "SampleTravel",
                "2026-08-02",
                &[
                    D::EmailAddresses,
                    D::Names,
                    D::PhysicalAddresses,
                    D::DatesOfBirth,
                ],
            ),
        ],
        passwords: vec![PasswordExposure { times_seen: 3_120 }],
        profiles: vec![
            profile("ExampleDating", true),
            profile("ExampleSocial", false),
            profile("SampleCode", false),
        ],
    }
}

/// Twelve breaches exposing everything, recent ones included, a very common password and five
/// public profiles (two on sensitive sites).
/// Every factor reaches its cap and the hard cap applies.
#[must_use]
pub fn heavy() -> Example {
    let all_kinds = [
        D::EmailAddresses,
        D::Passwords,
        D::CreditCards,
        D::SocialInsuranceNumbers,
        D::HealthInformation,
        D::PhoneNumbers,
        D::PhysicalAddresses,
        D::DatesOfBirth,
        D::Names,
        D::Usernames,
        D::IpAddresses,
    ];
    let dates = [
        "2026-10", "2026-06", "2026-01", "2025-09", "2025-02", "2024-05", "2023-03", "2022",
        "2020", "2018", "2015", "2012",
    ];
    let breaches = dates
        .iter()
        .enumerate()
        .map(|(i, date)| {
            // Spread the data kinds so no single breach has all of them.
            let classes: Vec<DataClass> = all_kinds
                .iter()
                .enumerate()
                .filter(|(k, _)| *k == 0 || (k + i) % 3 != 0)
                .map(|(_, c)| c.clone())
                .collect();
            breach(&format!("FakeBreach{:02}", i + 1), date, &classes)
        })
        .collect();
    Example {
        id: "heavy",
        title: "Heavy exposure (hits every cap)",
        breaches,
        passwords: vec![PasswordExposure {
            times_seen: 52_000_000,
        }],
        profiles: vec![
            profile("FakeDating", true),
            profile("FakeHealthForum", true),
            profile("FakeSocial01", false),
            profile("FakeSocial02", false),
            profile("FakeSocial03", false),
        ],
    }
}

use DataClass as D;

/// Marks a breach as not verified by its provider.
fn unverified(mut breach: Breach) -> Breach {
    breach.verified = false;
    breach
}

fn profile(site: &str, sensitive: bool) -> ProfileExposure {
    ProfileExposure {
        site: site.to_owned(),
        sensitive,
    }
}

fn breach(name: &str, date: &str, classes: &[DataClass]) -> Breach {
    Breach {
        id: name.to_owned(),
        title: name.to_owned(),
        domain: Some(format!("{}.test", name.to_ascii_lowercase())),
        date: BreachDate::parse(date),
        records: Some(10_000),
        data_classes: classes.to_vec(),
        description: None,
        password_risk: PasswordRisk::Unknown,
        verified: true,
        sensitive: false,
        industry: None,
        source: ProviderId::XPOSEDORNOT,
    }
}
