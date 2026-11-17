//! Property tests for the score, over thousands of random (fake) scans.
//!
//! - always 0–100, level consistent with the thresholds
//! - every point is attributed: contributions sum to the total, whole points sum to the score
//! - more exposure never gives a lower score

#![allow(clippy::unwrap_used, clippy::expect_used)]

use fastrand::Rng;
use vestige_core::scoring::{MAX_SCORE, ScoreInput, ScoreReport, ScoringWeights, score};
use vestige_core::{
    Breach, BreachDate, CalendarDate, DataClass, PasswordExposure, PasswordRisk, ProfileExposure,
    ProviderId,
};

const ITERATIONS: usize = 3_000;
const AS_OF: CalendarDate = CalendarDate {
    year: 2026,
    month: 11,
    day: 15,
};

const CLASSES: [DataClass; 16] = [
    DataClass::EmailAddresses,
    DataClass::Passwords,
    DataClass::PasswordHints,
    DataClass::CreditCards,
    DataClass::BankAccounts,
    DataClass::SocialInsuranceNumbers,
    DataClass::PassportNumbers,
    DataClass::HealthInformation,
    DataClass::PhoneNumbers,
    DataClass::PhysicalAddresses,
    DataClass::DatesOfBirth,
    DataClass::Names,
    DataClass::Usernames,
    DataClass::IpAddresses,
    DataClass::Genders,
    DataClass::Employers,
];

#[derive(Debug, Clone)]
struct Scan {
    breaches: Vec<Breach>,
    passwords: Vec<PasswordExposure>,
    profiles: Vec<ProfileExposure>,
}

impl Scan {
    fn score(&self) -> ScoreReport {
        score(
            &ScoreInput {
                breaches: &self.breaches,
                passwords: &self.passwords,
                profiles: &self.profiles,
                as_of: AS_OF,
            },
            &ScoringWeights::DEFAULT,
        )
    }
}

fn random_date(rng: &mut Rng) -> Option<BreachDate> {
    let year = rng.u16(2005..=2026);
    match rng.u8(0..10) {
        0 => None,
        1..=3 => BreachDate::parse(&year.to_string()),
        _ => BreachDate::parse(&format!("{year}-{:02}", rng.u8(1..=12))),
    }
}

fn random_breach(rng: &mut Rng, n: usize) -> Breach {
    let classes: Vec<DataClass> = CLASSES
        .iter()
        .filter(|_| rng.u8(0..3) == 0)
        .cloned()
        .collect();
    Breach {
        // Small name space so duplicates (same breach via two emails) happen.
        id: format!("FakeBreach{}", rng.usize(0..(n + 5))),
        title: format!("FakeBreach{n}"),
        domain: None,
        date: random_date(rng),
        records: None,
        data_classes: classes,
        description: None,
        password_risk: PasswordRisk::Unknown,
        verified: rng.bool(),
        sensitive: rng.u8(0..10) == 0,
        industry: None,
        source: ProviderId::XPOSEDORNOT,
    }
}

fn random_password(rng: &mut Rng) -> PasswordExposure {
    let times_seen = match rng.u8(0..4) {
        0 => 0,
        1 => rng.u64(1..1_000),
        _ => rng.u64(1..60_000_000),
    };
    PasswordExposure { times_seen }
}

fn random_profile(rng: &mut Rng, n: usize) -> ProfileExposure {
    ProfileExposure {
        site: format!("ExampleSite{n}"),
        sensitive: rng.u8(0..5) == 0,
    }
}

fn random_scan(rng: &mut Rng) -> Scan {
    let nb = rng.usize(0..25);
    Scan {
        breaches: (0..nb).map(|n| random_breach(rng, n)).collect(),
        passwords: (0..rng.usize(0..3)).map(|_| random_password(rng)).collect(),
        profiles: (0..rng.usize(0..6))
            .map(|n| random_profile(rng, n))
            .collect(),
    }
}

/// One random "more exposure" change.
fn add_exposure(rng: &mut Rng, scan: &Scan) -> Scan {
    let mut more = scan.clone();
    match rng.u8(0..7) {
        0 => {
            let n = more.breaches.len() + 100;
            more.breaches.push(random_breach(rng, n));
        }
        1 if !more.breaches.is_empty() => {
            let i = rng.usize(0..more.breaches.len());
            more.breaches[i]
                .data_classes
                .push(CLASSES[rng.usize(0..CLASSES.len())].clone());
        }
        2 if !more.breaches.is_empty() => {
            // Make a breach more recent (never past the scan date).
            let i = rng.usize(0..more.breaches.len());
            let newer = match more.breaches[i].date {
                Some(d) if d.year < 2026 => BreachDate::parse(&format!("{}-06", d.year + 1)),
                None => BreachDate::parse("2010"),
                keep => keep,
            };
            more.breaches[i].date = newer;
        }
        6 if more.breaches.iter().any(|b| !b.verified) => {
            // A provider now confirms an unverified breach.
            let i = more.breaches.iter().position(|b| !b.verified).unwrap();
            more.breaches[i].verified = true;
        }
        3 => more.passwords.push(random_password(rng)),
        4 if !more.passwords.is_empty() => {
            let i = rng.usize(0..more.passwords.len());
            more.passwords[i].times_seen += rng.u64(1..10_000);
        }
        _ => {
            let n = more.profiles.len() + 100;
            more.profiles.push(random_profile(rng, n));
        }
    }
    more
}

fn check_invariants(report: &ScoreReport) {
    assert!(report.score <= MAX_SCORE);
    assert!(report.total.hundredths() <= u32::from(MAX_SCORE) * 100);
    assert_eq!(
        report.level,
        vestige_core::scoring::Level::from_score(report.score, &ScoringWeights::DEFAULT.levels)
    );
    let sum: u32 = report.contributions().map(|c| c.points.hundredths()).sum();
    assert_eq!(
        sum,
        report.total.hundredths(),
        "contributions must add up to the total"
    );
    let whole: u32 = report
        .contributions()
        .map(|c| u32::from(c.whole_points))
        .sum();
    assert_eq!(
        whole,
        u32::from(report.score),
        "whole points must add up to the score"
    );
    for f in &report.factors {
        assert!(f.points <= f.cap, "{:?} exceeds its cap", f.factor);
        let fsum: u32 = f.contributions.iter().map(|c| c.points.hundredths()).sum();
        assert_eq!(fsum, f.points.hundredths());
        for c in &f.contributions {
            assert!(c.points <= c.decayed && c.decayed <= c.base);
        }
    }
}

#[test]
fn score_stays_in_range_and_fully_attributed() {
    let mut rng = Rng::with_seed(0x5EED_0001);
    for _ in 0..ITERATIONS {
        check_invariants(&random_scan(&mut rng).score());
    }
}

#[test]
fn more_exposure_never_lowers_the_score() {
    let mut rng = Rng::with_seed(0x5EED_0002);
    for _ in 0..ITERATIONS {
        let base = random_scan(&mut rng);
        let more = add_exposure(&mut rng, &base);
        let (a, b) = (base.score(), more.score());
        check_invariants(&b);
        assert!(
            b.total >= a.total && b.score >= a.score,
            "score went down: {} -> {}\nbefore: {base:#?}\nafter: {more:#?}",
            a.total,
            b.total
        );
    }
}

#[test]
fn chains_of_added_exposure_are_monotonic() {
    let mut rng = Rng::with_seed(0x5EED_0003);
    for _ in 0..200 {
        let mut scan = random_scan(&mut rng);
        let mut last = scan.score().total;
        for _ in 0..30 {
            scan = add_exposure(&mut rng, &scan);
            let now = scan.score().total;
            assert!(now >= last);
            last = now;
        }
    }
}

#[test]
fn same_breach_from_two_emails_counts_once() {
    let mut rng = Rng::with_seed(0x5EED_0004);
    let b = random_breach(&mut rng, 1);
    let once = Scan {
        breaches: vec![b.clone()],
        passwords: vec![],
        profiles: vec![],
    };
    let twice = Scan {
        breaches: vec![b.clone(), b],
        passwords: vec![],
        profiles: vec![],
    };
    assert_eq!(once.score(), twice.score());
}

#[test]
fn empty_scan_scores_zero() {
    let report = Scan {
        breaches: vec![],
        passwords: vec![],
        profiles: vec![],
    }
    .score();
    assert_eq!(report.score, 0);
    assert_eq!(report.contributions().count(), 0);
}
