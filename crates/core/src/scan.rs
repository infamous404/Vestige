//! The result of the latest checks: what each breach lookup returned (and from where), the
//! username check, the score and the report summary. Pure data, shared by the app, the UI and
//! (later) the CLI.
//!
//! Two independent checks feed one result: the breach check ("Check my exposure": emails and optional
//! password) and the username check ("Check my usernames"). Running one keeps the latest result of
//! the other, so the score always combines the latest of both, each with its own date.
//!
//! Scan results never contain a raw email address: only masked forms (`j•••@e•••.com`).

use serde::{Deserialize, Serialize};

use crate::profile::{
    ProfileHit, ProfileScan, SiteCheck, SiteOutcome, SiteStatus, SkipReason, UncertainReason,
    UsernameTally, mask_username,
};
use crate::report::{ProfileLine, ReportSummary, summarize};
use crate::scoring::{ScoreInput, ScoreReport, ScoringWeights, examples, score};
use crate::{Breach, CalendarDate, EmailAddress, PasswordExposure, ProfileExposure, ProviderId};

/// Why a lookup could not use a fresh answer from the provider.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum LookupProblem {
    /// Offline mode is on: nothing was sent.
    Offline,
    /// The provider's rate limit, or our own hourly budget for it, is reached.
    RateLimited {
        /// Seconds to wait, when known.
        retry_after_secs: Option<u64>,
    },
    /// The provider did not answer, or answered with an error.
    Unavailable,
}

/// What happened for one email address.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EmailOutcome {
    /// Masked address, e.g. `j•••@e•••.com`.
    pub masked: String,
    /// Opaque reference to the address (keyed hash), used to tell whether the profile still has
    /// the same addresses. Never reversible. Empty in results saved before it existed.
    #[serde(default)]
    pub email_ref: String,
    /// Provider whose data is shown, if any result is available.
    pub provider: Option<ProviderId>,
    pub breach_count: u32,
    /// When the shown data was fetched (Unix seconds); `None` when there is no result.
    pub fetched_at: Option<u64>,
    /// The shown data came from the local cache instead of a live answer.
    pub from_cache: bool,
    /// Why a live answer was not used, if it was not.
    pub problem: Option<LookupProblem>,
}

impl EmailOutcome {
    #[must_use]
    pub fn has_result(&self) -> bool {
        self.provider.is_some()
    }
}

/// What happened for the optional password check.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum PasswordOutcome {
    Checked { times_seen: u64 },
    NotChecked { problem: LookupProblem },
}

/// The breach part of a result: emails and the optional password.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BreachCheck {
    /// When the breach check ran (Unix seconds).
    pub checked_at: u64,
    pub emails: Vec<EmailOutcome>,
    /// `None` when no password was entered.
    pub password: Option<PasswordOutcome>,
    /// Every breach found (possibly the same breach for two emails; scoring merges them).
    pub breaches: Vec<Breach>,
}

/// One current email address, to match saved results against the profile.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EmailKey {
    pub masked: String,
    pub email_ref: String,
}

/// Everything the latest checks produced.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScanResult {
    /// When this result was put together (Unix seconds): the time of the latest check.
    pub scanned_at: u64,
    /// The date the score was computed for.
    pub as_of: CalendarDate,
    /// When the breach check ran; `None` if it never did. Results saved before this field
    /// existed always had a breach check, at `scanned_at`.
    #[serde(default)]
    pub breaches_checked_at: Option<u64>,
    /// Empty when no breach check has run.
    pub emails: Vec<EmailOutcome>,
    /// `None` when no password was entered.
    pub password: Option<PasswordOutcome>,
    /// Every breach found (possibly the same breach for two emails; scoring merges them).
    pub breaches: Vec<Breach>,
    /// The latest username check, if any.
    #[serde(default)]
    pub profiles: Option<ProfileScan>,
    pub report: ScoreReport,
    pub summary: ReportSummary,
    /// Fake example data (demo mode). Never mixed with real results.
    pub demo: bool,
}

impl ScanResult {
    /// Scores both parts and builds the summary.
    #[must_use]
    pub fn build(
        scanned_at: u64,
        as_of: CalendarDate,
        breach: Option<BreachCheck>,
        profiles: Option<ProfileScan>,
        weights: &ScoringWeights,
    ) -> Self {
        let breach_checked_at = breach.as_ref().map(|b| b.checked_at);
        let BreachCheck {
            emails,
            password,
            breaches,
            ..
        } = breach.unwrap_or(BreachCheck {
            checked_at: scanned_at,
            emails: Vec::new(),
            password: None,
            breaches: Vec::new(),
        });
        let passwords: Vec<PasswordExposure> = match password {
            Some(PasswordOutcome::Checked { times_seen }) => vec![PasswordExposure { times_seen }],
            _ => Vec::new(),
        };
        let exposures: Vec<ProfileExposure> = profiles
            .as_ref()
            .map(ProfileScan::exposures)
            .unwrap_or_default();
        let report = score(
            &ScoreInput {
                breaches: &breaches,
                passwords: &passwords,
                profiles: &exposures,
                as_of,
            },
            weights,
        );
        let mut summary = summarize(&report, password);
        summary.unchecked_emails =
            u32::try_from(emails.iter().filter(|e| !e.has_result()).count()).unwrap_or(u32::MAX);
        summary.emails_not_checked = emails.is_empty();
        summary.profiles = profiles.as_ref().map(|p| {
            let count = |n: usize| u32::try_from(n).unwrap_or(u32::MAX);
            ProfileLine {
                found: count(exposures.len()),
                sensitive: count(exposures.iter().filter(|e| e.sensitive).count()),
                uncertain: count(p.uncertain().count()),
                complete: p.complete(),
            }
        });
        Self {
            scanned_at,
            as_of,
            breaches_checked_at: breach_checked_at.filter(|_| !emails.is_empty()),
            emails,
            password,
            breaches,
            profiles,
            report,
            summary,
            demo: false,
        }
    }

    /// Nothing was actually checked: no email got an answer (live or saved), no password was
    /// checked and no site answered (offline, rate limited, every provider down). Such a result
    /// has no meaningful score or level and is never saved.
    #[must_use]
    pub fn nothing_checked(&self) -> bool {
        !self.emails.iter().any(EmailOutcome::has_result)
            && !matches!(self.password, Some(PasswordOutcome::Checked { .. }))
            && self.profiles.as_ref().is_none_or(|p| p.checked == 0)
    }

    /// When the breach check ran, if it ever did.
    #[must_use]
    pub fn breach_checked_at(&self) -> Option<u64> {
        if self.emails.is_empty() {
            None
        } else {
            Some(self.breaches_checked_at.unwrap_or(self.scanned_at))
        }
    }

    /// The breach part, to keep when only usernames are re-checked. `None` if no breach check
    /// ran, or if the profile's email addresses changed since (breaches are merged across
    /// addresses, so a partial result cannot be kept).
    #[must_use]
    pub fn breach_check_for(&self, current: &[EmailKey]) -> Option<BreachCheck> {
        let checked_at = self.breach_checked_at()?;
        let same = |o: &EmailOutcome, k: &EmailKey| {
            if o.email_ref.is_empty() {
                o.masked == k.masked
            } else {
                o.email_ref == k.email_ref
            }
        };
        let matches = self.emails.len() == current.len()
            && current
                .iter()
                .all(|k| self.emails.iter().any(|o| same(o, k)));
        matches.then(|| BreachCheck {
            checked_at,
            emails: self.emails.clone(),
            password: self.password,
            breaches: self.breaches.clone(),
        })
    }

    /// The username part, to keep when only the breach check runs again: results of usernames
    /// that were removed since are dropped.
    #[must_use]
    pub fn profiles_for(&self, current_user_refs: &[String]) -> Option<ProfileScan> {
        self.profiles.as_ref()?.retain_users(current_user_refs)
    }

    /// Providers whose data is shown (for attribution): breach providers first, in the order
    /// the emails were checked, then the password provider, then the username site list.
    #[must_use]
    pub fn providers(&self) -> Vec<ProviderId> {
        let mut ids: Vec<ProviderId> = Vec::new();
        for id in self.emails.iter().filter_map(|e| e.provider.as_ref()) {
            if !ids.contains(id) {
                ids.push(id.clone());
            }
        }
        if matches!(self.password, Some(PasswordOutcome::Checked { .. })) {
            ids.push(ProviderId::PWNED_PASSWORDS);
        }
        if self.profiles.is_some() {
            ids.push(ProviderId::WHATSMYNAME);
        }
        ids
    }

    /// True if any breach lookup could not get a fresh answer.
    #[must_use]
    pub fn degraded(&self) -> bool {
        self.emails.iter().any(|e| e.problem.is_some())
            || matches!(self.password, Some(PasswordOutcome::NotChecked { .. }))
    }
}

/// Scan date of the demo result: 2026-11-15 12:00 UTC (the worked examples' date).
pub const DEMO_SCANNED_AT: u64 = 1_794_744_000;

/// The "Typical" worked example as a complete scan result, for demo mode and screenshots.
/// Fake data only.
#[must_use]
pub fn demo_result() -> ScanResult {
    let example = examples::typical();
    let masked = EmailAddress::parse("sample.user@example.com")
        .map(|e| e.masked())
        .unwrap_or_default();
    let emails = vec![EmailOutcome {
        masked,
        email_ref: "demo-email".into(),
        provider: Some(ProviderId::XPOSEDORNOT),
        breach_count: u32::try_from(example.breaches.len()).unwrap_or(u32::MAX),
        fetched_at: Some(DEMO_SCANNED_AT),
        from_cache: false,
        problem: None,
    }];
    let password = example.passwords.first().map(|p| PasswordOutcome::Checked {
        times_seen: p.times_seen,
    });
    let profiles = demo_profiles(&example.profiles);
    let mut result = ScanResult::build(
        DEMO_SCANNED_AT,
        examples::AS_OF,
        Some(BreachCheck {
            checked_at: DEMO_SCANNED_AT,
            emails,
            password,
            breaches: example.breaches,
        }),
        Some(profiles),
        &ScoringWeights::DEFAULT,
    );
    result.demo = true;
    result
}

/// A username check matching the example's profiles, plus two uncertain sites. Fake data.
fn demo_profiles(found: &[ProfileExposure]) -> ProfileScan {
    let username = "sample_user";
    let hit = |site: &str, category: &str, sensitive: bool, status: SiteStatus| ProfileHit {
        username: mask_username(username),
        user_ref: "demo-user".into(),
        site: site.into(),
        category: category.into(),
        url: format!(
            "https://{}.example.com/{username}",
            site.to_ascii_lowercase()
        ),
        sensitive,
        status,
    };
    let mut hits: Vec<ProfileHit> = found
        .iter()
        .map(|p| {
            let category = match p.site.as_str() {
                _ if p.sensitive => "dating",
                s if s.contains("Code") => "coding",
                _ => "social",
            };
            hit(&p.site, category, p.sensitive, SiteStatus::Found)
        })
        .collect();
    hits.push(hit(
        "SampleVideo",
        "video",
        false,
        SiteStatus::Uncertain {
            reason: UncertainReason::Blocked,
        },
    ));
    hits.push(hit(
        "DemoBoard",
        "hobby",
        false,
        SiteStatus::Uncertain {
            reason: UncertainReason::RateLimited,
        },
    ));
    // The default list: the usable entries minus those with the username in the host name.
    let sites = 632;
    let found_count = u32::try_from(found.len()).unwrap_or(u32::MAX);
    let mut scan = ProfileScan {
        checked_at: DEMO_SCANNED_AT,
        dataset: "WhatsMyName 2026-11-09".into(),
        sites,
        planned: sites,
        checked: sites,
        stopped: None,
        usernames: vec![UsernameTally {
            username: mask_username(username),
            user_ref: "demo-user".into(),
            found: found_count,
            not_found: sites - found_count - 2,
            uncertain: 2,
            not_applicable: 0,
        }],
        results: Vec::new(),
        hits,
    };
    // Per-site list: the sites above, plus a few fake "not found" and "skipped" lines.
    let check = |site: &str, category: &str, outcome: SiteOutcome| SiteCheck {
        user_ref: "demo-user".into(),
        site: site.into(),
        category: category.into(),
        outcome,
    };
    let mut results: Vec<SiteCheck> = scan
        .hits
        .iter()
        .map(|h| {
            let outcome = match h.status {
                SiteStatus::Uncertain { reason } => SiteOutcome::Error {
                    reason,
                    http_status: Some(if reason == UncertainReason::RateLimited {
                        429
                    } else {
                        403
                    }),
                },
                status => SiteOutcome::from_status(status, Some(200)),
            };
            check(&h.site, &h.category, outcome)
        })
        .collect();
    for (site, category) in [
        ("ExamplePhotos", "images"),
        ("SampleForum", "hobby"),
        ("DemoMusic", "music"),
        ("ExampleNews", "news"),
    ] {
        results.push(check(site, category, SiteOutcome::NotFound));
    }
    results.push(check(
        "SampleTimeouts",
        "tech",
        SiteOutcome::Error {
            reason: UncertainReason::Unreachable,
            http_status: None,
        },
    ));
    results.push(check(
        "DemoBlogs",
        "blog",
        SiteOutcome::Skipped {
            reason: SkipReason::UsernameInHost,
        },
    ));
    scan.results = results;
    scan.sort_hits();
    scan
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::profile::CheckStop;

    #[test]
    fn demo_matches_the_typical_worked_example() {
        let demo = demo_result();
        let typical = examples::typical();
        let expected = score(&typical.input(), &ScoringWeights::DEFAULT);
        assert!(demo.demo);
        assert_eq!(demo.report, expected);
        assert_eq!(demo.emails[0].masked, "s•••@e•••.com");
        let profiles = demo.profiles.as_ref().unwrap();
        assert_eq!(profiles.exposures(), typical.profiles);
        assert_eq!(profiles.uncertain().count(), 2);
        assert_eq!(demo.breach_checked_at(), Some(DEMO_SCANNED_AT));
    }

    #[test]
    fn scan_results_never_contain_raw_emails() {
        let json = serde_json::to_string(&demo_result()).unwrap();
        assert!(
            !json.contains("sample.user"),
            "raw address leaked into the scan result"
        );
        assert!(!json.contains("@example.com"));
    }

    #[test]
    fn providers_and_degraded() {
        let mut demo = demo_result();
        assert_eq!(
            demo.providers(),
            vec![
                ProviderId::XPOSEDORNOT,
                ProviderId::PWNED_PASSWORDS,
                ProviderId::WHATSMYNAME
            ],
            "breach data first, then the password check, then the site list"
        );
        let mut second = demo.emails[0].clone();
        second.provider = Some(ProviderId::HIBP);
        demo.emails.push(second.clone());
        demo.emails.push(second);
        demo.profiles = None;
        assert_eq!(
            demo.providers(),
            vec![
                ProviderId::XPOSEDORNOT,
                ProviderId::HIBP,
                ProviderId::PWNED_PASSWORDS
            ],
            "each provider once, in email order"
        );
        demo.emails.truncate(1);
        assert!(!demo.degraded());
        demo.emails[0].problem = Some(LookupProblem::Unavailable);
        assert!(demo.degraded());
    }

    #[test]
    fn emails_without_a_result_are_counted_as_unchecked() {
        let demo = demo_result();
        assert_eq!(demo.summary.unchecked_emails, 0);

        let mut missing = demo.emails[0].clone();
        missing.provider = None;
        missing.breach_count = 0;
        missing.fetched_at = None;
        missing.problem = Some(LookupProblem::RateLimited {
            retry_after_secs: None,
        });
        let result = ScanResult::build(
            0,
            examples::AS_OF,
            Some(BreachCheck {
                checked_at: 0,
                emails: vec![missing],
                password: None,
                breaches: Vec::new(),
            }),
            None,
            &ScoringWeights::DEFAULT,
        );
        assert_eq!(result.summary.breaches, 0);
        assert_eq!(result.summary.unchecked_emails, 1);
        assert!(!result.summary.emails_not_checked);
        assert!(
            result.nothing_checked(),
            "no answer at all: nothing was checked"
        );
        assert!(!demo.nothing_checked());
    }

    #[test]
    fn unchecked_password_adds_no_points() {
        let breaches = examples::typical().breaches;
        let build = |password| {
            ScanResult::build(
                0,
                examples::AS_OF,
                Some(BreachCheck {
                    checked_at: 0,
                    emails: vec![],
                    password: Some(password),
                    breaches: breaches.clone(),
                }),
                None,
                &ScoringWeights::DEFAULT,
            )
        };
        let with = build(PasswordOutcome::Checked { times_seen: 5 });
        let without = build(PasswordOutcome::NotChecked {
            problem: LookupProblem::Offline,
        });
        assert!(with.report.total > without.report.total);
    }

    #[test]
    fn only_usernames_checked() {
        let demo = demo_result();
        let result = ScanResult::build(
            DEMO_SCANNED_AT,
            examples::AS_OF,
            None,
            demo.profiles.clone(),
            &ScoringWeights::DEFAULT,
        );
        assert!(result.summary.emails_not_checked);
        assert_eq!(result.breach_checked_at(), None);
        assert_eq!(result.summary.breaches, 0);
        let line = result.summary.profiles.unwrap();
        assert_eq!((line.found, line.sensitive, line.uncertain), (3, 1, 2));
        assert!(line.complete);
        assert!(result.report.score > 0, "confirmed profiles add points");
    }

    #[test]
    fn uncertain_and_stopped_checks_add_no_points() {
        let mut profiles = demo_result().profiles.unwrap();
        let with_found = ScanResult::build(
            0,
            examples::AS_OF,
            None,
            Some(profiles.clone()),
            &ScoringWeights::DEFAULT,
        );
        profiles.hits.retain(|h| !h.is_found());
        profiles.stopped = Some(CheckStop::Cancelled);
        let only_uncertain = ScanResult::build(
            0,
            examples::AS_OF,
            None,
            Some(profiles),
            &ScoringWeights::DEFAULT,
        );
        assert!(with_found.report.total > only_uncertain.report.total);
        assert_eq!(only_uncertain.report.score, 0);
        let line = only_uncertain.summary.profiles.unwrap();
        assert_eq!((line.found, line.uncertain, line.complete), (0, 2, false));
    }

    #[test]
    fn carry_over_keeps_matching_parts_only() {
        let demo = demo_result();
        let same = [EmailKey {
            masked: "s•••@e•••.com".into(),
            email_ref: "demo-email".into(),
        }];
        let kept = demo.breach_check_for(&same).unwrap();
        assert_eq!(kept.checked_at, DEMO_SCANNED_AT);
        assert_eq!(kept.breaches, demo.breaches);

        let other = [EmailKey {
            masked: "s•••@e•••.com".into(),
            email_ref: "another".into(),
        }];
        assert!(
            demo.breach_check_for(&other).is_none(),
            "same mask, different address"
        );
        let more = [same[0].clone(), other[0].clone()];
        assert!(
            demo.breach_check_for(&more).is_none(),
            "an address was added"
        );

        assert!(demo.profiles_for(&["demo-user".to_owned()]).is_some());
        assert!(demo.profiles_for(&["someone-else".to_owned()]).is_none());
    }

    #[test]
    fn results_saved_before_step_4_still_load() {
        let mut json: serde_json::Value = serde_json::to_value(demo_result()).unwrap();
        let obj = json.as_object_mut().unwrap();
        obj.remove("profiles");
        obj.remove("breaches_checked_at");
        obj["emails"][0]
            .as_object_mut()
            .unwrap()
            .remove("email_ref");
        let summary = obj["summary"].as_object_mut().unwrap();
        summary.remove("profiles");
        summary.remove("emails_not_checked");
        let old: ScanResult = serde_json::from_value(json).unwrap();
        assert_eq!(old.profiles, None);
        assert_eq!(old.breach_checked_at(), Some(old.scanned_at));
        let key = EmailKey {
            masked: "s•••@e•••.com".into(),
            email_ref: "new-ref".into(),
        };
        assert!(
            old.breach_check_for(&[key]).is_some(),
            "old results match by masked address"
        );
    }
}
