//! Action plan: numbered steps generated **only from real findings** in a scan result, in a
//! fixed priority order. Pure and deterministic.
//!
//! Rules:
//! 1. A checked password found in breach lists is always step 1, whatever the score level.
//! 2. Then accounts at breached services whose passwords leaked (most recent first), the generic
//!    password-manager and two-step-verification steps (only when something leaked), the other
//!    breached accounts, then confirmed public profiles (sensitive first).
//! 3. No finding, no step: there are no placeholder or example steps.
//!
//! Marking a step resolved never changes the score: the score is computed from scan results
//! alone (see `ScanResult::build`), and resolved steps are stored apart by their stable `key`.

use serde::{Deserialize, Serialize};

use crate::remediation::Card;
use crate::scan::{PasswordOutcome, ScanResult};
use crate::{BreachDate, DataCategory};

/// What a step is about.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum StepKind {
    /// A password the user checked is in breach lists: change it everywhere it is used.
    LeakedPassword { times_seen: u64 },
    /// Use a password manager, so every account gets its own password.
    PasswordManager,
    /// Turn on two-step verification where it matters most.
    TwoFactor,
    /// An account at a breached service: steps to take at that service.
    BreachedAccount {
        breach_id: String,
        title: String,
        date: Option<BreachDate>,
        /// Passwords (or hints, security answers) were in the leaked data.
        passwords_exposed: bool,
        verified: bool,
        /// Id of the platform's card, if Vestige has one.
        card: Option<String>,
    },
    /// A step for the user's phone number, added from Home ("Add to my plan").
    Phone { step: crate::phone::PhoneStep },
    /// A confirmed public profile under one of the user's usernames.
    PublicProfile {
        site: String,
        /// Masked username, e.g. `s•••`.
        username: String,
        url: String,
        sensitive: bool,
        card: Option<String>,
    },
}

/// One numbered step.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlanStep {
    /// Stable across scans, so a "resolved" mark sticks to the same finding.
    pub key: String,
    pub kind: StepKind,
}

/// The whole plan, in order (step 1 first).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ActionPlan {
    pub steps: Vec<PlanStep>,
}

/// Builds the plan from a scan result and the available cards.
#[must_use]
pub fn build_plan(scan: &ScanResult, cards: &[Card]) -> ActionPlan {
    let mut steps = Vec::new();

    let leaked = match scan.password {
        Some(PasswordOutcome::Checked { times_seen }) if times_seen > 0 => Some(times_seen),
        _ => None,
    };
    if let Some(times_seen) = leaked {
        steps.push(PlanStep {
            key: "password:leaked".into(),
            kind: StepKind::LeakedPassword { times_seen },
        });
    }

    // One step per breached service (the same breach may be listed for two emails).
    let mut breaches: Vec<&crate::Breach> = Vec::new();
    for b in &scan.breaches {
        if !breaches.iter().any(|x| x.id == b.id) {
            breaches.push(b);
        }
    }
    // Most recent first; undated last; then by name for a stable order.
    breaches.sort_by(|a, b| b.date.cmp(&a.date).then_with(|| a.title.cmp(&b.title)));
    let breach_step = |b: &crate::Breach| {
        let card = b.domain.as_deref().and_then(|d| {
            cards
                .iter()
                .find(|c| c.covers_domain(d))
                .map(|c| c.id.clone())
        });
        PlanStep {
            key: format!("breach:{}", b.id),
            kind: StepKind::BreachedAccount {
                breach_id: b.id.clone(),
                title: b.title.clone(),
                date: b.date,
                passwords_exposed: b.exposes(DataCategory::Credentials),
                verified: b.verified,
                card,
            },
        }
    };
    let (with_passwords, without): (Vec<_>, Vec<_>) = breaches
        .into_iter()
        .partition(|b| b.exposes(DataCategory::Credentials));

    steps.extend(with_passwords.iter().map(|b| breach_step(b)));
    if leaked.is_some() || !with_passwords.is_empty() {
        steps.push(PlanStep {
            key: "generic:password-manager".into(),
            kind: StepKind::PasswordManager,
        });
    }
    if leaked.is_some() || !with_passwords.is_empty() || !without.is_empty() {
        steps.push(PlanStep {
            key: "generic:two-factor".into(),
            kind: StepKind::TwoFactor,
        });
    }
    steps.extend(without.iter().map(|b| breach_step(b)));

    if let Some(profiles) = &scan.profiles {
        let mut found: Vec<_> = profiles.found().collect();
        found.sort_by(|a, b| {
            (!a.sensitive, a.site.to_lowercase()).cmp(&(!b.sensitive, b.site.to_lowercase()))
        });
        for hit in found {
            let card = cards
                .iter()
                .find(|c| c.wmn_sites.iter().any(|s| s == &hit.site))
                .map(|c| c.id.clone());
            steps.push(PlanStep {
                key: format!("profile:{}:{}", hit.site, hit.user_ref),
                kind: StepKind::PublicProfile {
                    site: hit.site.clone(),
                    username: hit.username.clone(),
                    url: hit.url.clone(),
                    sensitive: hit.sensitive,
                    card,
                },
            });
        }
    }

    ActionPlan { steps }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::profile::{ProfileHit, SiteStatus, UncertainReason};
    use crate::remediation::{
        ActionKind, CardAction, CardSource, Localized, LocalizedPath, Verified,
    };
    use crate::scan::{BreachCheck, LookupProblem, demo_result};
    use crate::scoring::{ScoringWeights, examples};
    use crate::{Breach, DataClass, PasswordRisk, ProviderId};

    fn card(id: &str, domain: &str, site: &str) -> Card {
        let text = |s: &str| Localized {
            en: s.into(),
            fr: s.into(),
        };
        Card {
            id: id.into(),
            name: id.into(),
            domains: vec![domain.into()],
            wmn_sites: vec![site.into()],
            last_verified: "2026-11-15".into(),
            sources: vec![CardSource {
                id: "help".into(),
                url: format!("https://help.{domain}/"),
                lang: "en".into(),
                title: "Help".into(),
                checked: "2026-11-15".into(),
            }],
            actions: vec![CardAction {
                id: "password".into(),
                kind: ActionKind::Password,
                title: text("Change your password"),
                body: text("Body"),
                path: Some(LocalizedPath {
                    en: vec!["Settings".into()],
                    fr: vec!["Paramètres".into()],
                }),
                verified: Verified {
                    en: true,
                    fr: false,
                },
                sources: vec!["help".into()],
            }],
        }
    }

    fn breach(id: &str, domain: &str, date: &str, classes: &[DataClass]) -> Breach {
        Breach {
            id: id.into(),
            title: id.into(),
            domain: Some(domain.into()),
            date: BreachDate::parse(date),
            records: None,
            data_classes: classes.to_vec(),
            description: None,
            password_risk: PasswordRisk::Unknown,
            verified: true,
            sensitive: false,
            industry: None,
            source: ProviderId::XPOSEDORNOT,
        }
    }

    fn scan(
        password: Option<PasswordOutcome>,
        breaches: Vec<Breach>,
        profiles: bool,
    ) -> ScanResult {
        ScanResult::build(
            0,
            examples::AS_OF,
            Some(BreachCheck {
                checked_at: 0,
                emails: vec![],
                password,
                breaches,
            }),
            profiles.then(|| demo_result().profiles.unwrap()),
            &ScoringWeights::DEFAULT,
        )
    }

    fn kinds(plan: &ActionPlan) -> Vec<&str> {
        plan.steps
            .iter()
            .map(|s| match s.kind {
                StepKind::LeakedPassword { .. } => "leaked-password",
                StepKind::PasswordManager => "password-manager",
                StepKind::TwoFactor => "two-factor",
                StepKind::BreachedAccount { .. } => "breach",
                StepKind::PublicProfile { .. } => "profile",
                StepKind::Phone { .. } => "phone",
            })
            .collect()
    }

    #[test]
    fn a_found_password_is_always_step_one() {
        // Whatever else is found, and even with nothing else found (low score).
        let only = scan(
            Some(PasswordOutcome::Checked { times_seen: 3 }),
            vec![],
            false,
        );
        assert_eq!(
            kinds(&build_plan(&only, &[])),
            ["leaked-password", "password-manager", "two-factor"]
        );

        let lots = scan(
            Some(PasswordOutcome::Checked {
                times_seen: 52_000_000,
            }),
            examples::heavy().breaches,
            true,
        );
        assert_eq!(lots.report.score, 100);
        let plan = build_plan(&lots, &[]);
        assert_eq!(kinds(&plan)[0], "leaked-password");
        assert_eq!(plan.steps[0].key, "password:leaked");

        // A password not found in breach lists, or not checked, is not a step.
        for outcome in [
            PasswordOutcome::Checked { times_seen: 0 },
            PasswordOutcome::NotChecked {
                problem: LookupProblem::Offline,
            },
        ] {
            let s = scan(Some(outcome), vec![], false);
            assert!(build_plan(&s, &[]).steps.is_empty());
        }
    }

    #[test]
    fn steps_come_only_from_real_findings() {
        let nothing = scan(
            Some(PasswordOutcome::Checked { times_seen: 0 }),
            vec![],
            false,
        );
        assert!(
            build_plan(&nothing, &[]).steps.is_empty(),
            "no finding, no step"
        );

        // Uncertain profile results are not findings.
        let mut uncertain_only = demo_result().profiles.unwrap();
        uncertain_only.hits.retain(|h| !h.is_found());
        let s = ScanResult::build(
            0,
            examples::AS_OF,
            None,
            Some(uncertain_only),
            &ScoringWeights::DEFAULT,
        );
        assert!(build_plan(&s, &[]).steps.is_empty());
    }

    #[test]
    fn order_and_cards() {
        let cards = [card("adobe", "adobe.com", "Community Adobe")];
        let s = scan(
            None,
            vec![
                breach(
                    "OldForum",
                    "oldforum.test",
                    "2014",
                    &[DataClass::EmailAddresses],
                ),
                breach(
                    "Adobe",
                    "www.adobe.com",
                    "2013-10",
                    &[DataClass::EmailAddresses, DataClass::Passwords],
                ),
                breach(
                    "NewShop",
                    "newshop.test",
                    "2025-03",
                    &[DataClass::EmailAddresses, DataClass::PasswordHints],
                ),
            ],
            true,
        );
        let plan = build_plan(&s, &cards);
        assert_eq!(
            kinds(&plan),
            [
                "breach",
                "breach", // passwords leaked: newest first
                "password-manager",
                "two-factor",
                "breach", // email only
                "profile",
                "profile",
                "profile" // sensitive first
            ]
        );
        let keys: Vec<&str> = plan.steps.iter().map(|s| s.key.as_str()).collect();
        assert_eq!(&keys[..2], ["breach:NewShop", "breach:Adobe"]);
        assert_eq!(keys[4], "breach:OldForum");
        match &plan.steps[1].kind {
            StepKind::BreachedAccount {
                card,
                passwords_exposed,
                ..
            } => {
                assert_eq!(
                    card.as_deref(),
                    Some("adobe"),
                    "matched on the registrable domain"
                );
                assert!(passwords_exposed);
            }
            other => panic!("{other:?}"),
        }
        match &plan.steps[5].kind {
            StepKind::PublicProfile {
                site, sensitive, ..
            } => {
                assert_eq!(site, "ExampleDating");
                assert!(sensitive);
            }
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn breaches_listed_for_two_emails_give_one_step() {
        let b = breach("Adobe", "adobe.com", "2013", &[DataClass::Passwords]);
        let s = scan(None, vec![b.clone(), b], false);
        assert_eq!(
            kinds(&build_plan(&s, &[])),
            ["breach", "password-manager", "two-factor"]
        );
    }

    #[test]
    fn profile_cards_match_by_site_name() {
        let cards = [card("social", "social.example.com", "ExampleSocial")];
        let mut profiles = demo_result().profiles.unwrap();
        profiles.hits.push(ProfileHit {
            username: "s•••".into(),
            user_ref: "x".into(),
            site: "Other".into(),
            category: "social".into(),
            url: "https://other.example.com/x".into(),
            sensitive: false,
            status: SiteStatus::Uncertain {
                reason: UncertainReason::Blocked,
            },
        });
        let s = ScanResult::build(
            0,
            examples::AS_OF,
            None,
            Some(profiles),
            &ScoringWeights::DEFAULT,
        );
        let plan = build_plan(&s, &cards);
        let with_card: Vec<_> = plan
            .steps
            .iter()
            .filter_map(|s| match &s.kind {
                StepKind::PublicProfile {
                    site,
                    card: Some(c),
                    ..
                } => Some((site.as_str(), c.as_str())),
                _ => None,
            })
            .collect();
        assert_eq!(with_card, [("ExampleSocial", "social")]);
        assert!(
            plan.steps.iter().all(|s| !s.key.contains("Other")),
            "uncertain: no step"
        );
    }

    #[test]
    fn building_a_plan_never_changes_the_score() {
        let s = demo_result();
        let before = s.clone();
        let _ = build_plan(&s, &[]);
        assert_eq!(s, before);
    }
}
