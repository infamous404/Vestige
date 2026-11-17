//! The privacy risk score: 0–100, fully explainable.
//!
//! How it works (details and worked examples in `docs/scoring.md`):
//!
//! 1. Findings become **items**, each with base points, grouped into five [`Factor`]s.
//! 2. **Diminishing returns:** within a factor, items are sorted by base points (highest first)
//!    and the n-th item counts at the n-th percentage of the factor's [`Decay`].
//! 3. **Factor cap:** a factor never adds more than its cap.
//! 4. **Hard cap:** the total never passes [`MAX_SCORE`].
//!
//! Every point that reaches the final score is attributed to exactly one [`Contribution`],
//! which names its [`Finding`] and has a translatable [`Reason`].
//!
//! The score is a pure function of scan results and the scan date. Nothing else (in particular,
//! marking an action plan step "resolved") can change it: only a new scan can.
//!
//! **Monotonic:** more exposure never lowers the score. Items are sorted descending and decay
//! percentages are non-increasing, so each factor's sum can only grow when an item is added or
//! increased; caps are `min()`, which preserves that. Property tests check it.

pub mod examples;
mod exposure;
mod reason;
mod weights;

use std::collections::BTreeMap;
use std::fmt;

use serde::{Deserialize, Serialize};

pub use exposure::ExposureKind;
pub use reason::{Reason, ReasonArg, ReasonKey, ReasonNote};
pub use weights::{
    BreachCountWeights, Decay, ExposedDataWeights, ExposedPasswordWeights, LevelThresholds,
    MAX_SCORE, PublicProfileWeights, RecencyWeights, ScoringWeights,
};

use crate::{Breach, BreachDate, CalendarDate, PasswordExposure, ProfileExposure};

// ---------------------------------------------------------------------------------------------
// Public types
// ---------------------------------------------------------------------------------------------

/// Points with two decimals, stored exactly as hundredths (no floating point anywhere).
#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize,
)]
#[serde(transparent)]
pub struct Points(u32);

impl Points {
    pub const ZERO: Self = Self(0);

    #[must_use]
    pub const fn whole(points: u16) -> Self {
        Self(points as u32 * 100)
    }

    #[must_use]
    pub const fn from_hundredths(hundredths: u32) -> Self {
        Self(hundredths)
    }

    #[must_use]
    pub const fn hundredths(self) -> u32 {
        self.0
    }

    /// Rounded to the nearest whole point (halves round up).
    #[must_use]
    pub const fn rounded(self) -> u32 {
        self.0.saturating_add(50) / 100
    }

    fn percent(self, percent: u8) -> Self {
        Self(self.0 * u32::from(percent) / 100)
    }
}

impl std::ops::Add for Points {
    type Output = Self;
    fn add(self, rhs: Self) -> Self {
        Self(self.0 + rhs.0)
    }
}

impl std::iter::Sum for Points {
    fn sum<I: Iterator<Item = Self>>(iter: I) -> Self {
        iter.fold(Self::ZERO, |a, b| a + b)
    }
}

impl fmt::Display for Points {
    /// `14`, `5.25`, `0.2`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (whole, frac) = (self.0 / 100, self.0 % 100);
        match frac {
            0 => write!(f, "{whole}"),
            f2 if f2 % 10 == 0 => write!(f, "{whole}.{}", f2 / 10),
            f2 => write!(f, "{whole}.{f2:02}"),
        }
    }
}

/// The five groups points come from, in evaluation order (also the order used when the hard
/// cap trims points).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Factor {
    ExposedData,
    ExposedPassword,
    Recency,
    BreachCount,
    PublicProfiles,
}

impl Factor {
    pub const ALL: [Self; 5] = [
        Self::ExposedData,
        Self::ExposedPassword,
        Self::Recency,
        Self::BreachCount,
        Self::PublicProfiles,
    ];

    /// Fluent message id of the factor's display name.
    #[must_use]
    pub fn message_id(self) -> &'static str {
        match self {
            Self::ExposedData => "factor-exposed-data",
            Self::ExposedPassword => "factor-exposed-password",
            Self::Recency => "factor-recency",
            Self::BreachCount => "factor-breach-count",
            Self::PublicProfiles => "factor-public-profiles",
        }
    }

    /// Fluent message id of a one-sentence explanation of the factor (tooltip / help text).
    #[must_use]
    pub fn help_message_id(self) -> &'static str {
        match self {
            Self::ExposedData => "factor-exposed-data-help",
            Self::ExposedPassword => "factor-exposed-password-help",
            Self::Recency => "factor-recency-help",
            Self::BreachCount => "factor-breach-count-help",
            Self::PublicProfiles => "factor-public-profiles-help",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Level {
    Low,
    Medium,
    High,
}

impl Level {
    pub const ALL: [Self; 3] = [Self::Low, Self::Medium, Self::High];

    #[must_use]
    pub fn from_score(score: u8, thresholds: &LevelThresholds) -> Self {
        if score >= thresholds.high_from {
            Self::High
        } else if score >= thresholds.medium_from {
            Self::Medium
        } else {
            Self::Low
        }
    }

    #[must_use]
    pub fn message_id(self) -> &'static str {
        match self {
            Self::Low => "level-low",
            Self::Medium => "level-medium",
            Self::High => "level-high",
        }
    }
}

/// How old a breach was at scan time.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RecencyBucket {
    Under1Year,
    From1To2Years,
    From2To4Years,
    From4To8Years,
    Older,
    Unknown,
}

impl RecencyBucket {
    #[must_use]
    pub fn of(date: Option<BreachDate>, as_of: CalendarDate) -> Self {
        match date.map(|d| as_of.months_since(d)) {
            None => Self::Unknown,
            Some(m) if m < 12 => Self::Under1Year,
            Some(m) if m < 24 => Self::From1To2Years,
            Some(m) if m < 48 => Self::From2To4Years,
            Some(m) if m < 96 => Self::From4To8Years,
            Some(_) => Self::Older,
        }
    }

    fn points(self, w: &RecencyWeights) -> u16 {
        match self {
            Self::Under1Year => w.under_1_year,
            Self::From1To2Years => w.from_1_to_2_years,
            Self::From2To4Years => w.from_2_to_4_years,
            Self::From4To8Years => w.from_4_to_8_years,
            Self::Older => w.older,
            Self::Unknown => w.unknown_date,
        }
    }
}

/// A breach named in an explanation, with its verification status. Unverified breaches are
/// always shown, labelled as such.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BreachRef {
    pub title: String,
    pub verified: bool,
}

/// A named finding that earns points.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Finding {
    /// A kind of data exposed in at least one breach (most recent breaches first).
    /// `confirmed` is true if at least one *verified* breach exposed it; otherwise the item
    /// counts at the unverified percentage.
    ExposedData {
        kind: ExposureKind,
        breaches: Vec<BreachRef>,
        confirmed: bool,
    },
    /// A checked password was found in Pwned Passwords.
    ExposedPassword { times_seen: u64, common: bool },
    /// A breach, scored for how recent it is.
    RecentBreach {
        breach: BreachRef,
        date: Option<BreachDate>,
        bucket: RecencyBucket,
    },
    /// A breach the email appears in.
    BreachListed {
        breach: BreachRef,
        date: Option<BreachDate>,
    },
    /// A public profile (from step 4).
    PublicProfile { site: String, sensitive: bool },
}

impl Finding {
    /// True if the item counts at reduced weight because no verified breach backs it.
    #[must_use]
    pub fn unverified(&self) -> bool {
        match self {
            Self::ExposedData { confirmed, .. } => !confirmed,
            Self::RecentBreach { breach, .. } | Self::BreachListed { breach, .. } => {
                !breach.verified
            }
            Self::ExposedPassword { .. } | Self::PublicProfile { .. } => false,
        }
    }

    /// The plain-language reason, as a translation key plus arguments.
    #[must_use]
    pub fn reason(&self) -> Reason {
        let notes = match self {
            Self::ExposedData {
                confirmed: false, ..
            } => vec![ReasonNote::UnverifiedOnly],
            Self::RecentBreach { breach, .. } | Self::BreachListed { breach, .. }
                if !breach.verified =>
            {
                vec![ReasonNote::UnverifiedBreach]
            }
            _ => Vec::new(),
        };
        let (key, args) = match self {
            Self::ExposedData { kind, breaches, .. } => (
                kind.reason_key(),
                vec![
                    ("count", ReasonArg::Count(breaches.len() as u64)),
                    ("breaches", ReasonArg::Breaches(breaches.clone())),
                ],
            ),
            Self::ExposedPassword { times_seen, common } => (
                if *common {
                    ReasonKey::PasswordCommon
                } else {
                    ReasonKey::PasswordExposed
                },
                vec![("count", ReasonArg::Count(*times_seen))],
            ),
            Self::RecentBreach {
                breach,
                date,
                bucket,
            } => (
                match bucket {
                    RecencyBucket::Under1Year => ReasonKey::RecentUnder1Year,
                    RecencyBucket::From1To2Years => ReasonKey::Recent1To2Years,
                    RecencyBucket::From2To4Years => ReasonKey::Recent2To4Years,
                    // Older/unknown carry 0 points by default; if weights ever give them
                    // points, the closest wording is used.
                    RecencyBucket::From4To8Years
                    | RecencyBucket::Older
                    | RecencyBucket::Unknown => ReasonKey::Recent4To8Years,
                },
                vec![
                    ("breach", ReasonArg::Breaches(vec![breach.clone()])),
                    ("date", ReasonArg::Date(*date)),
                ],
            ),
            Self::BreachListed { breach, date } => (
                ReasonKey::BreachListed,
                vec![
                    ("breach", ReasonArg::Breaches(vec![breach.clone()])),
                    ("date", ReasonArg::Date(*date)),
                ],
            ),
            Self::PublicProfile { site, sensitive } => (
                if *sensitive {
                    ReasonKey::ProfileSensitive
                } else {
                    ReasonKey::ProfilePublic
                },
                vec![("site", ReasonArg::Text(site.clone()))],
            ),
        };
        Reason { key, args, notes }
    }
}

/// One finding's share of the score.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Contribution {
    pub finding: Finding,
    /// Points before diminishing returns.
    pub base: Points,
    /// Diminishing-returns percentage applied (by rank within the factor).
    pub weight_percent: u8,
    /// `base × weight_percent`.
    pub decayed: Points,
    /// What actually counts after the factor cap and the hard cap.
    pub points: Points,
    /// Whole-point share of the final score. Across all contributions these sum to exactly
    /// [`ScoreReport::score`] (largest-remainder rounding).
    pub whole_points: u8,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FactorScore {
    pub factor: Factor,
    pub cap: Points,
    /// Sum of `decayed` before any cap.
    pub uncapped: Points,
    /// Points that count (after the factor cap and the hard cap).
    pub points: Points,
    pub contributions: Vec<Contribution>,
}

impl FactorScore {
    /// True if the factor cap cut some points.
    #[must_use]
    pub fn reached_cap(&self) -> bool {
        self.uncapped > self.cap
    }
}

/// The full, explainable result.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScoreReport {
    /// 0–100.
    pub score: u8,
    pub level: Level,
    /// Exact total after caps (`score` is this, rounded).
    pub total: Points,
    /// Total after factor caps, before the hard cap.
    pub total_before_hard_cap: Points,
    pub factors: Vec<FactorScore>,
    /// The scan date the score was computed for.
    pub as_of: CalendarDate,
    /// [`ScoringWeights::version`] used.
    pub weights_version: u16,
}

impl ScoreReport {
    #[must_use]
    pub fn hard_capped(&self) -> bool {
        self.total_before_hard_cap > self.total
    }

    #[must_use]
    pub fn factor(&self, factor: Factor) -> Option<&FactorScore> {
        self.factors.iter().find(|f| f.factor == factor)
    }

    pub fn contributions(&self) -> impl Iterator<Item = &Contribution> {
        self.factors.iter().flat_map(|f| f.contributions.iter())
    }
}

/// Everything the score is computed from: scan results and the scan date. Deliberately no
/// action-plan state.
#[derive(Debug, Clone, Copy)]
pub struct ScoreInput<'a> {
    /// Breaches from all of the user's emails; duplicates are merged by breach id.
    pub breaches: &'a [Breach],
    /// Results of Pwned Passwords checks.
    pub passwords: &'a [PasswordExposure],
    /// Public profiles (empty until step 4).
    pub profiles: &'a [ProfileExposure],
    pub as_of: CalendarDate,
}

// ---------------------------------------------------------------------------------------------
// Engine
// ---------------------------------------------------------------------------------------------

/// Computes the score. Pure and deterministic.
#[must_use]
pub fn score(input: &ScoreInput<'_>, weights: &ScoringWeights) -> ScoreReport {
    let breaches = merge_breaches(input.breaches);
    let unverified = weights.unverified_percent.min(100);

    let mut factors = vec![
        factor_score(
            Factor::ExposedData,
            exposed_data_items(&breaches, &weights.exposed_data, unverified),
            weights.exposed_data.decay,
            weights.exposed_data.cap,
        ),
        factor_score(
            Factor::ExposedPassword,
            password_items(input.passwords, &weights.exposed_password),
            weights.exposed_password.decay,
            weights.exposed_password.cap,
        ),
        factor_score(
            Factor::Recency,
            recency_items(&breaches, input.as_of, &weights.recency, unverified),
            weights.recency.decay,
            weights.recency.cap,
        ),
        factor_score(
            Factor::BreachCount,
            breach_count_items(&breaches, &weights.breach_count, unverified),
            weights.breach_count.decay,
            weights.breach_count.cap,
        ),
        factor_score(
            Factor::PublicProfiles,
            profile_items(input.profiles, &weights.public_profiles),
            weights.public_profiles.decay,
            weights.public_profiles.cap,
        ),
    ];

    let total_before_hard_cap: Points = factors.iter().map(|f| f.points).sum();
    apply_hard_cap(&mut factors);
    let total: Points = factors.iter().map(|f| f.points).sum();
    let score = u8::try_from(total.rounded())
        .unwrap_or(MAX_SCORE)
        .min(MAX_SCORE);
    distribute_whole_points(&mut factors, score);

    ScoreReport {
        score,
        level: Level::from_score(score, &weights.levels),
        total,
        total_before_hard_cap,
        factors,
        as_of: input.as_of,
        weights_version: weights.version,
    }
}

struct Item {
    finding: Finding,
    base: Points,
}

/// Base points, reduced to `unverified_percent` when nothing verified backs the item.
fn base_points(points: u16, backed_by_verified: bool, unverified_percent: u8) -> Points {
    let full = Points::whole(points);
    if backed_by_verified {
        full
    } else {
        full.percent(unverified_percent)
    }
}

/// A breach after merging duplicates (same breach reported for two emails or by two providers).
struct MergedBreach {
    title: String,
    date: Option<BreachDate>,
    /// Verified if any report of it is verified.
    verified: bool,
    kinds: std::collections::BTreeSet<ExposureKind>,
}

impl MergedBreach {
    fn as_ref(&self) -> BreachRef {
        BreachRef {
            title: self.title.clone(),
            verified: self.verified,
        }
    }
}

fn merge_breaches(breaches: &[Breach]) -> Vec<MergedBreach> {
    let mut merged: BTreeMap<String, MergedBreach> = BTreeMap::new();
    for b in breaches {
        let key: String =
            b.id.chars()
                .filter(char::is_ascii_alphanumeric)
                .collect::<String>();
        let key = if key.is_empty() {
            b.id.to_lowercase()
        } else {
            key.to_ascii_lowercase()
        };
        let entry = merged.entry(key).or_insert_with(|| MergedBreach {
            title: b.title.clone(),
            date: None,
            verified: false,
            kinds: Default::default(),
        });
        entry.date = entry.date.max(b.date);
        entry.verified |= b.verified;
        entry.kinds.extend(
            b.data_classes
                .iter()
                .filter_map(ExposureKind::from_data_class),
        );
        if b.sensitive {
            entry.kinds.insert(ExposureKind::Sensitive);
        }
    }
    let mut list: Vec<MergedBreach> = merged.into_values().collect();
    // Most recent first, unknown dates last, then by name: stable, readable explanations.
    list.sort_by(|a, b| b.date.cmp(&a.date).then_with(|| a.title.cmp(&b.title)));
    list
}

fn exposed_data_items(
    breaches: &[MergedBreach],
    w: &ExposedDataWeights,
    unverified_percent: u8,
) -> Vec<Item> {
    ExposureKind::ALL
        .into_iter()
        .filter(|kind| w.weight(*kind) > 0)
        .filter_map(|kind| {
            let refs: Vec<BreachRef> = breaches
                .iter()
                .filter(|b| b.kinds.contains(&kind))
                .map(MergedBreach::as_ref)
                .collect();
            let confirmed = refs.iter().any(|b| b.verified);
            (!refs.is_empty()).then(|| Item {
                finding: Finding::ExposedData {
                    kind,
                    breaches: refs,
                    confirmed,
                },
                base: base_points(w.weight(kind), confirmed, unverified_percent),
            })
        })
        .collect()
}

fn password_items(passwords: &[PasswordExposure], w: &ExposedPasswordWeights) -> Vec<Item> {
    let mut exposed: Vec<u64> = passwords
        .iter()
        .map(|p| p.times_seen)
        .filter(|n| *n > 0)
        .collect();
    exposed.sort_unstable_by(|a, b| b.cmp(a));
    exposed
        .into_iter()
        .map(|times_seen| {
            let common = times_seen >= w.common_threshold;
            Item {
                finding: Finding::ExposedPassword { times_seen, common },
                base: Points::whole(if common {
                    w.common.max(w.exposed)
                } else {
                    w.exposed
                }),
            }
        })
        .collect()
}

fn recency_items(
    breaches: &[MergedBreach],
    as_of: CalendarDate,
    w: &RecencyWeights,
    unverified_percent: u8,
) -> Vec<Item> {
    breaches
        .iter()
        .filter_map(|b| {
            let bucket = RecencyBucket::of(b.date, as_of);
            let points = bucket.points(w);
            (points > 0).then(|| Item {
                finding: Finding::RecentBreach {
                    breach: b.as_ref(),
                    date: b.date,
                    bucket,
                },
                base: base_points(points, b.verified, unverified_percent),
            })
        })
        .collect()
}

fn breach_count_items(
    breaches: &[MergedBreach],
    w: &BreachCountWeights,
    unverified_percent: u8,
) -> Vec<Item> {
    if w.per_breach == 0 {
        return Vec::new();
    }
    breaches
        .iter()
        .map(|b| Item {
            finding: Finding::BreachListed {
                breach: b.as_ref(),
                date: b.date,
            },
            base: base_points(w.per_breach, b.verified, unverified_percent),
        })
        .collect()
}

fn profile_items(profiles: &[ProfileExposure], w: &PublicProfileWeights) -> Vec<Item> {
    let mut items: Vec<Item> = profiles
        .iter()
        .map(|p| Item {
            finding: Finding::PublicProfile {
                site: p.site.clone(),
                sensitive: p.sensitive,
            },
            base: Points::whole(if p.sensitive {
                w.sensitive_profile
            } else {
                w.per_profile
            }),
        })
        .filter(|i| i.base > Points::ZERO)
        .collect();
    items.sort_by(|a, b| match (&a.finding, &b.finding) {
        (Finding::PublicProfile { site: x, .. }, Finding::PublicProfile { site: y, .. }) => {
            x.cmp(y)
        }
        _ => std::cmp::Ordering::Equal,
    });
    items
}

/// Diminishing returns + factor cap. Items arrive in tie-break order; a stable sort by base
/// keeps that order among equals.
fn factor_score(factor: Factor, mut items: Vec<Item>, decay: Decay, cap: u16) -> FactorScore {
    items.sort_by_key(|item| std::cmp::Reverse(item.base));
    let cap = Points::whole(cap);
    let mut remaining = cap.hundredths();
    let mut uncapped = Points::ZERO;
    let contributions = items
        .into_iter()
        .enumerate()
        .map(|(rank, item)| {
            let weight_percent = decay.percent(rank).min(100);
            let decayed = item.base.percent(weight_percent);
            let counted = decayed.hundredths().min(remaining);
            remaining -= counted;
            uncapped = uncapped + decayed;
            Contribution {
                finding: item.finding,
                base: item.base,
                weight_percent,
                decayed,
                points: Points::from_hundredths(counted),
                whole_points: 0,
            }
        })
        .collect::<Vec<_>>();
    let points = contributions.iter().map(|c| c.points).sum();
    FactorScore {
        factor,
        cap,
        uncapped,
        points,
        contributions,
    }
}

/// Trims points beyond [`MAX_SCORE`], in factor order.
fn apply_hard_cap(factors: &mut [FactorScore]) {
    let mut remaining = Points::whole(u16::from(MAX_SCORE)).hundredths();
    for factor in factors {
        for c in &mut factor.contributions {
            let kept = c.points.hundredths().min(remaining);
            remaining -= kept;
            c.points = Points::from_hundredths(kept);
        }
        factor.points = factor.contributions.iter().map(|c| c.points).sum();
    }
}

/// Largest-remainder rounding so whole points per contribution sum exactly to `score`.
fn distribute_whole_points(factors: &mut [FactorScore], score: u8) {
    let mut all: Vec<&mut Contribution> = factors
        .iter_mut()
        .flat_map(|f| f.contributions.iter_mut())
        .collect();
    let mut assigned: u32 = 0;
    for c in &mut all {
        let floor = c.points.hundredths() / 100;
        c.whole_points = u8::try_from(floor).unwrap_or(MAX_SCORE);
        assigned += floor;
    }
    let mut deficit = u32::from(score).saturating_sub(assigned);
    // Indices by remainder, largest first; earlier contributions win ties.
    let mut order: Vec<usize> = (0..all.len()).collect();
    order.sort_by(|&a, &b| {
        (all[b].points.hundredths() % 100).cmp(&(all[a].points.hundredths() % 100))
    });
    for i in order {
        if deficit == 0 {
            break;
        }
        if !all[i].points.hundredths().is_multiple_of(100) {
            all[i].whole_points += 1;
            deficit -= 1;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn points_display_and_rounding() {
        assert_eq!(Points::from_hundredths(1400).to_string(), "14");
        assert_eq!(Points::from_hundredths(525).to_string(), "5.25");
        assert_eq!(Points::from_hundredths(20).to_string(), "0.2");
        assert_eq!(Points::from_hundredths(8370).rounded(), 84);
        assert_eq!(Points::from_hundredths(8350).rounded(), 84);
        assert_eq!(Points::from_hundredths(8349).rounded(), 83);
        assert_eq!(Points::from_hundredths(8300).rounded(), 83);
        assert_eq!(Points::ZERO.rounded(), 0);
    }

    #[test]
    fn decay_repeats_last_value() {
        let d = Decay(&[100, 50, 10]);
        assert_eq!(
            (d.percent(0), d.percent(1), d.percent(2), d.percent(9)),
            (100, 50, 10, 10)
        );
    }

    #[test]
    fn levels() {
        let t = ScoringWeights::DEFAULT.levels;
        assert_eq!(Level::from_score(0, &t), Level::Low);
        assert_eq!(Level::from_score(29, &t), Level::Low);
        assert_eq!(Level::from_score(30, &t), Level::Medium);
        assert_eq!(Level::from_score(59, &t), Level::Medium);
        assert_eq!(Level::from_score(60, &t), Level::High);
        assert_eq!(Level::from_score(100, &t), Level::High);
    }

    #[test]
    fn default_weights_are_well_formed() {
        let w = ScoringWeights::DEFAULT;
        let decays = [
            w.exposed_data.decay,
            w.exposed_password.decay,
            w.recency.decay,
            w.breach_count.decay,
            w.public_profiles.decay,
        ];
        for d in decays {
            assert!(!d.0.is_empty());
            assert!(d.0[0] <= 100);
            assert!(
                d.0.windows(2).all(|p| p[0] >= p[1]),
                "decay must not increase: {d:?}"
            );
        }
        for cap in [
            w.exposed_data.cap,
            w.exposed_password.cap,
            w.recency.cap,
            w.breach_count.cap,
            w.public_profiles.cap,
        ] {
            assert!(cap <= u16::from(MAX_SCORE));
        }
        assert!(0 < w.levels.medium_from && w.levels.medium_from < w.levels.high_from);
        assert!(w.levels.high_from <= MAX_SCORE);
        assert!(w.exposed_password.common >= w.exposed_password.exposed);
        assert!(w.unverified_percent <= 100);
    }
}
