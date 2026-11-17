//! Report summary rules: decide *what* the summary says, from the score report alone. The words
//! come from templates in the `vestige-i18n` crate (fr-CA and en-CA). No AI, fully deterministic.

use serde::{Deserialize, Serialize};

use crate::BreachDate;
use crate::scan::PasswordOutcome;
use crate::scoring::{BreachRef, ExposureKind, Factor, Finding, RecencyBucket, ScoreReport};

/// At most this many "Key exposures" bullets.
pub const MAX_KEY_EXPOSURES: usize = 4;

/// The structured summary of one scan.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReportSummary {
    /// Distinct breaches found (duplicates across emails and providers merged).
    pub breaches: u32,
    /// How many of those are unverified.
    pub unverified: u32,
    /// Kinds of personal data exposed, most serious first.
    pub kinds: Vec<ExposureKind>,
    /// Password check result, if a password was checked.
    pub password: Option<PasswordLine>,
    /// The most recent breach, if it is less than two years old.
    pub recent: Option<RecentBreach>,
    /// What the exposure makes more likely, most serious first.
    pub risks: Vec<Risk>,
    /// The "Key exposures" bullets, most points first.
    pub key_exposures: Vec<KeyExposure>,
    /// Email addresses with no breach result at all (lookup failed and nothing saved). The
    /// summary must not call them clean. Set by `ScanResult::build`; 0 from `summarize`.
    #[serde(default)]
    pub unchecked_emails: u32,
    /// No breach check has run yet (only usernames were checked). Set by `ScanResult::build`.
    #[serde(default)]
    pub emails_not_checked: bool,
    /// Username check results, if a check has run. Set by `ScanResult::build`.
    #[serde(default)]
    pub profiles: Option<ProfileLine>,
}

/// What the username check found, for the summary.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProfileLine {
    /// Sites with a confirmed public profile (one per site).
    pub found: u32,
    /// Of those, sites in a sensitive category.
    pub sensitive: u32,
    /// Site checks that gave no clear answer (never counted as found or clean).
    pub uncertain: u32,
    /// Every planned site was checked.
    pub complete: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum PasswordLine {
    Exposed { times_seen: u64, common: bool },
    NotFound,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RecentBreach {
    pub breach: BreachRef,
    pub date: Option<BreachDate>,
    pub bucket: RecencyBucket,
}

/// A consequence the combination of exposures makes more likely.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Risk {
    AccountTakeover,
    IdentityTheft,
    Fraud,
    Blackmail,
    Phishing,
}

impl Risk {
    pub const ALL: [Self; 5] = [
        Self::AccountTakeover,
        Self::IdentityTheft,
        Self::Fraud,
        Self::Blackmail,
        Self::Phishing,
    ];

    /// Fluent message id of the risk's name.
    #[must_use]
    pub fn message_id(self) -> &'static str {
        match self {
            Self::AccountTakeover => "risk-account-takeover",
            Self::IdentityTheft => "risk-identity-theft",
            Self::Fraud => "risk-fraud",
            Self::Blackmail => "risk-blackmail",
            Self::Phishing => "risk-phishing",
        }
    }
}

/// One "Key exposures" bullet.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum KeyExposure {
    Password {
        times_seen: u64,
    },
    Data {
        kind: ExposureKind,
        breaches: Vec<BreachRef>,
    },
    RecentBreach {
        breach: BreachRef,
        date: Option<BreachDate>,
    },
    /// A confirmed public profile (sensitive ones weigh enough to appear here).
    Profile {
        site: String,
        sensitive: bool,
    },
}

/// Applies the summary rules.
#[must_use]
pub fn summarize(report: &ScoreReport, password: Option<PasswordOutcome>) -> ReportSummary {
    let contributions = |factor: Factor| {
        report
            .factor(factor)
            .map(|f| f.contributions.as_slice())
            .unwrap_or_default()
    };

    // Counts.
    let listed: Vec<&BreachRef> = contributions(Factor::BreachCount)
        .iter()
        .filter_map(|c| match &c.finding {
            Finding::BreachListed { breach, .. } => Some(breach),
            _ => None,
        })
        .collect();
    let breaches = u32::try_from(listed.len()).unwrap_or(u32::MAX);
    let unverified = u32::try_from(listed.iter().filter(|b| !b.verified).count()).unwrap_or(0);

    // Data kinds, already ordered most serious first by the scoring engine.
    let kinds: Vec<ExposureKind> = contributions(Factor::ExposedData)
        .iter()
        .filter_map(|c| match &c.finding {
            Finding::ExposedData { kind, .. } => Some(*kind),
            _ => None,
        })
        .collect();

    // Password.
    let common = contributions(Factor::ExposedPassword)
        .iter()
        .any(|c| matches!(c.finding, Finding::ExposedPassword { common: true, .. }));
    let password = match password {
        Some(PasswordOutcome::Checked { times_seen: 0 }) => Some(PasswordLine::NotFound),
        Some(PasswordOutcome::Checked { times_seen }) => {
            Some(PasswordLine::Exposed { times_seen, common })
        }
        Some(PasswordOutcome::NotChecked { .. }) | None => None,
    };

    // Most recent breach, if under two years old.
    let recent = contributions(Factor::Recency)
        .iter()
        .filter_map(|c| match &c.finding {
            Finding::RecentBreach {
                breach,
                date,
                bucket: bucket @ (RecencyBucket::Under1Year | RecencyBucket::From1To2Years),
            } => Some(RecentBreach {
                breach: breach.clone(),
                date: *date,
                bucket: *bucket,
            }),
            _ => None,
        })
        .max_by(|a, b| a.date.cmp(&b.date));

    // Risks the mix makes more likely.
    let has = |k: ExposureKind| kinds.contains(&k);
    let password_exposed = matches!(password, Some(PasswordLine::Exposed { .. }));
    let profiles: Vec<(&String, bool)> = contributions(Factor::PublicProfiles)
        .iter()
        .filter_map(|c| match &c.finding {
            Finding::PublicProfile { site, sensitive } => Some((site, *sensitive)),
            _ => None,
        })
        .collect();
    let sensitive_profile = profiles.iter().any(|(_, sensitive)| *sensitive);
    let risks: Vec<Risk> = Risk::ALL
        .into_iter()
        .filter(|risk| match risk {
            Risk::AccountTakeover => has(ExposureKind::Passwords) || password_exposed,
            Risk::IdentityTheft => {
                has(ExposureKind::GovernmentId)
                    || (has(ExposureKind::BirthDate)
                        && has(ExposureKind::Name)
                        && has(ExposureKind::Address))
            }
            Risk::Fraud => has(ExposureKind::Financial),
            Risk::Blackmail => has(ExposureKind::Sensitive) || sensitive_profile,
            Risk::Phishing => breaches > 0 || !profiles.is_empty(),
        })
        .collect();

    // Key exposures: the biggest contributions first, then a very recent breach if room is left.
    let mut candidates: Vec<(u32, KeyExposure)> = contributions(Factor::ExposedPassword)
        .iter()
        .chain(contributions(Factor::ExposedData))
        .chain(contributions(Factor::PublicProfiles))
        .filter_map(|c| {
            let item = match &c.finding {
                Finding::ExposedPassword { times_seen, .. } => KeyExposure::Password {
                    times_seen: *times_seen,
                },
                Finding::ExposedData { kind, breaches, .. } => KeyExposure::Data {
                    kind: *kind,
                    breaches: breaches.clone(),
                },
                Finding::PublicProfile { site, sensitive } => KeyExposure::Profile {
                    site: site.clone(),
                    sensitive: *sensitive,
                },
                _ => return None,
            };
            Some((c.decayed.hundredths(), item))
        })
        .collect();
    candidates.sort_by_key(|(points, _)| std::cmp::Reverse(*points));
    let mut key_exposures: Vec<KeyExposure> = candidates
        .into_iter()
        .map(|(_, item)| item)
        .take(MAX_KEY_EXPOSURES)
        .collect();
    if key_exposures.len() < MAX_KEY_EXPOSURES
        && let Some(r) = recent
            .as_ref()
            .filter(|r| r.bucket == RecencyBucket::Under1Year)
    {
        key_exposures.push(KeyExposure::RecentBreach {
            breach: r.breach.clone(),
            date: r.date,
        });
    }

    ReportSummary {
        breaches,
        unverified,
        kinds,
        password,
        recent,
        risks,
        key_exposures,
        unchecked_emails: 0,
        emails_not_checked: false,
        profiles: None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scoring::{ScoringWeights, examples, score};

    fn summary_of(example: &examples::Example, password: Option<PasswordOutcome>) -> ReportSummary {
        summarize(&score(&example.input(), &ScoringWeights::DEFAULT), password)
    }

    #[test]
    fn typical_example() {
        let s = summary_of(
            &examples::typical(),
            Some(PasswordOutcome::Checked { times_seen: 3_120 }),
        );
        assert_eq!((s.breaches, s.unverified), (3, 1));
        assert_eq!(s.kinds.first(), Some(&ExposureKind::Passwords));
        assert_eq!(s.kinds.len(), 7);
        assert_eq!(
            s.password,
            Some(PasswordLine::Exposed {
                times_seen: 3_120,
                common: true
            })
        );
        let recent = s.recent.unwrap();
        assert_eq!(recent.breach.title, "SampleTravel");
        assert_eq!(recent.bucket, RecencyBucket::Under1Year);
        assert_eq!(
            s.risks,
            vec![
                Risk::AccountTakeover,
                Risk::IdentityTheft,
                Risk::Blackmail, // the dating-site profile
                Risk::Phishing
            ]
        );
        // The sensitive profile (6 pts) outranks the phone number (5.25 pts).
        assert_eq!(
            s.key_exposures[2],
            KeyExposure::Profile {
                site: "ExampleDating".into(),
                sensitive: true
            }
        );
        // Password (30 pts) first, then the biggest data kinds; capped at four bullets.
        assert_eq!(s.key_exposures.len(), MAX_KEY_EXPOSURES);
        assert_eq!(
            s.key_exposures[0],
            KeyExposure::Password { times_seen: 3_120 }
        );
        assert!(matches!(
            s.key_exposures[1],
            KeyExposure::Data {
                kind: ExposureKind::Passwords,
                ..
            }
        ));
    }

    #[test]
    fn nothing_found() {
        let s = summary_of(
            &examples::clean(),
            Some(PasswordOutcome::Checked { times_seen: 0 }),
        );
        assert_eq!((s.breaches, s.unverified), (0, 0));
        assert!(s.kinds.is_empty() && s.risks.is_empty() && s.key_exposures.is_empty());
        assert_eq!(s.password, Some(PasswordLine::NotFound));
        assert_eq!(s.recent, None);
    }

    #[test]
    fn unchecked_password_is_not_mentioned() {
        let s = summary_of(
            &examples::old_breach(),
            Some(PasswordOutcome::NotChecked {
                problem: crate::scan::LookupProblem::Offline,
            }),
        );
        assert_eq!(s.password, None);
        // Old breach: no recency line, and no recent-breach bullet.
        assert_eq!(s.recent, None);
        assert!(
            !s.key_exposures
                .iter()
                .any(|k| matches!(k, KeyExposure::RecentBreach { .. }))
        );
    }

    #[test]
    fn recent_breach_fills_a_free_bullet() {
        let s = summary_of(&examples::recent_leak(), None);
        // Four data kinds fill the bullets: no room for the recent-breach bullet.
        assert_eq!(s.key_exposures.len(), MAX_KEY_EXPOSURES);
        let one_kind = examples::Example {
            breaches: vec![{
                let mut b = examples::recent_leak().breaches.remove(0);
                b.data_classes = vec![crate::DataClass::EmailAddresses, crate::DataClass::Names];
                b
            }],
            ..examples::recent_leak()
        };
        let s = summary_of(&one_kind, None);
        assert_eq!(s.key_exposures.len(), 2);
        assert!(matches!(
            s.key_exposures[1],
            KeyExposure::RecentBreach { .. }
        ));
    }

    #[test]
    fn heavy_example_lists_every_risk() {
        let s = summary_of(
            &examples::heavy(),
            Some(PasswordOutcome::Checked {
                times_seen: 52_000_000,
            }),
        );
        assert_eq!(s.risks, Risk::ALL.to_vec());
    }
}
