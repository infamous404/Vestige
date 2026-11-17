//! The unverified-breach rule: one percentage (`unverified_percent`, 50% by default) applied to
//! every item that only unverified breaches back. Unverified breaches are never hidden.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use vestige_core::scoring::{
    ExposureKind, Factor, Finding, Points, ReasonNote, ScoreInput, ScoreReport, ScoringWeights,
    score,
};
use vestige_core::{Breach, BreachDate, CalendarDate, DataClass, PasswordRisk, ProviderId};

const AS_OF: CalendarDate = CalendarDate {
    year: 2026,
    month: 11,
    day: 15,
};

fn breach(id: &str, date: &str, classes: &[DataClass], verified: bool) -> Breach {
    Breach {
        id: id.into(),
        title: id.into(),
        domain: None,
        date: BreachDate::parse(date),
        records: None,
        data_classes: classes.to_vec(),
        description: None,
        password_risk: PasswordRisk::Unknown,
        verified,
        sensitive: false,
        industry: None,
        source: ProviderId::XPOSEDORNOT,
    }
}

fn run(breaches: &[Breach], weights: &ScoringWeights) -> ScoreReport {
    score(
        &ScoreInput {
            breaches,
            passwords: &[],
            profiles: &[],
            as_of: AS_OF,
        },
        weights,
    )
}

fn factor_points(r: &ScoreReport, f: Factor) -> Points {
    r.factor(f).unwrap().points
}

fn exposed(r: &ScoreReport, kind: ExposureKind) -> (Points, bool, Vec<(String, bool)>) {
    r.factor(Factor::ExposedData)
        .unwrap()
        .contributions
        .iter()
        .find_map(|c| match &c.finding {
            Finding::ExposedData {
                kind: k,
                breaches,
                confirmed,
            } if *k == kind => Some((
                c.base,
                *confirmed,
                breaches
                    .iter()
                    .map(|b| (b.title.clone(), b.verified))
                    .collect(),
            )),
            _ => None,
        })
        .unwrap()
}

#[test]
fn unverified_breach_counts_half_in_breach_count_and_recency() {
    let w = ScoringWeights::DEFAULT;
    let classes = [DataClass::EmailAddresses];
    let verified = run(&[breach("FakeShop", "2026-09", &classes, true)], &w);
    let unverified = run(&[breach("FakeShop", "2026-09", &classes, false)], &w);

    assert_eq!(
        factor_points(&verified, Factor::BreachCount),
        Points::whole(6)
    );
    assert_eq!(
        factor_points(&unverified, Factor::BreachCount),
        Points::whole(3)
    );
    assert_eq!(factor_points(&verified, Factor::Recency), Points::whole(10));
    assert_eq!(
        factor_points(&unverified, Factor::Recency),
        Points::whole(5)
    );
}

#[test]
fn data_kind_seen_only_in_unverified_breaches_counts_half() {
    let r = run(
        &[breach(
            "FakeForum",
            "2020",
            &[DataClass::PhoneNumbers],
            false,
        )],
        &ScoringWeights::DEFAULT,
    );
    let (base, confirmed, breaches) = exposed(&r, ExposureKind::Phone);
    assert_eq!(base, Points::from_hundredths(350));
    assert!(!confirmed);
    assert_eq!(breaches, vec![("FakeForum".to_owned(), false)]);
}

#[test]
fn one_verified_breach_confirms_a_data_kind_at_full_weight() {
    let r = run(
        &[
            breach("FakeForum", "2020", &[DataClass::PhoneNumbers], false),
            breach("FakeShop", "2018", &[DataClass::PhoneNumbers], true),
        ],
        &ScoringWeights::DEFAULT,
    );
    let (base, confirmed, breaches) = exposed(&r, ExposureKind::Phone);
    assert_eq!(base, Points::whole(7));
    assert!(confirmed);
    // Both are listed; the unverified one keeps its flag.
    assert_eq!(
        breaches,
        vec![
            ("FakeForum".to_owned(), false),
            ("FakeShop".to_owned(), true)
        ]
    );
}

#[test]
fn a_breach_is_verified_if_any_report_of_it_is() {
    let w = ScoringWeights::DEFAULT;
    let classes = [DataClass::EmailAddresses];
    let mixed = run(
        &[
            breach("FakeShop", "2026-09", &classes, false),
            breach("FakeShop", "2026-09", &classes, true),
        ],
        &w,
    );
    let verified = run(&[breach("FakeShop", "2026-09", &classes, true)], &w);
    assert_eq!(mixed.total, verified.total);
}

#[test]
fn unverified_breaches_are_never_hidden_and_always_labelled() {
    let breaches = [
        breach("FakeA", "2026-01", &[DataClass::Names], false),
        breach("FakeB", "2012", &[DataClass::EmailAddresses], false),
        breach("FakeC", "2024-02", &[DataClass::Passwords], true),
    ];
    let r = run(&breaches, &ScoringWeights::DEFAULT);
    let listed: Vec<(String, bool, Vec<ReasonNote>)> = r
        .factor(Factor::BreachCount)
        .unwrap()
        .contributions
        .iter()
        .filter_map(|c| match &c.finding {
            Finding::BreachListed { breach, .. } => Some((
                breach.title.clone(),
                breach.verified,
                c.finding.reason().notes,
            )),
            _ => None,
        })
        .collect();
    assert_eq!(listed.len(), 3, "every breach is listed, verified or not");
    for (title, verified, notes) in listed {
        if verified {
            assert!(notes.is_empty(), "{title}");
        } else {
            assert_eq!(notes, vec![ReasonNote::UnverifiedBreach], "{title}");
        }
    }
    let (_, confirmed, _) = exposed(&r, ExposureKind::Name);
    assert!(!confirmed);
    let name = r
        .contributions()
        .find(|c| {
            matches!(
                &c.finding,
                Finding::ExposedData {
                    kind: ExposureKind::Name,
                    ..
                }
            )
        })
        .unwrap();
    assert_eq!(
        name.finding.reason().notes,
        vec![ReasonNote::UnverifiedOnly]
    );
}

#[test]
fn the_percentage_is_the_single_knob() {
    let as_verified: Vec<Breach> = (0..6)
        .map(|i| {
            breach(
                &format!("Fake{i}"),
                &format!("{}-03", 2020 + i),
                &[
                    DataClass::Names,
                    DataClass::PhoneNumbers,
                    DataClass::DatesOfBirth,
                ],
                true,
            )
        })
        .collect();
    let as_unverified: Vec<Breach> = as_verified
        .iter()
        .cloned()
        .map(|mut b| {
            b.verified = false;
            b
        })
        .collect();

    // At 100%, unverified breaches score exactly like verified ones…
    let full = ScoringWeights {
        unverified_percent: 100,
        ..ScoringWeights::DEFAULT
    };
    assert_eq!(
        run(&as_unverified, &full).total,
        run(&as_verified, &full).total
    );

    // …and at the default 50%, strictly less.
    let w = ScoringWeights::DEFAULT;
    assert!(run(&as_unverified, &w).total < run(&as_verified, &w).total);
}
