//! Public profiles found by the username check (step 4).
//!
//! Pure data and rules, shared by the app, the UI and (later) the CLI. The HTTP checks live in
//! `vestige-providers::profiles`. Usernames appear here only masked (`s•••`), except inside a
//! profile's public URL, which the user needs in order to verify the profile is theirs.

use serde::{Deserialize, Serialize};

/// A public profile that counts towards the score (confirmed "found" results only).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProfileExposure {
    /// Site display name, e.g. "ExampleSocial". Never a full profile URL.
    pub site: String,
    /// The site category itself reveals something sensitive (e.g. dating, health forums).
    pub sensitive: bool,
}

/// Masks a username for display and logs: first character, then `•••`.
/// One-character usernames are fully masked.
#[must_use]
pub fn mask_username(username: &str) -> String {
    let mut chars = username.chars();
    match (chars.next(), chars.next()) {
        (Some(first), Some(_)) => format!("{first}•••"),
        _ => "•••".to_owned(),
    }
}

/// Site categories (as named in the WhatsMyName dataset) whose mere presence reveals something
/// sensitive. Approved by the owner on 2026-11-15 (see `docs/scoring.md`); changing it needs a
/// weights version bump.
pub const SENSITIVE_CATEGORIES: [&str; 4] = ["dating", "health", "political", "xx NSFW xx"];

/// Whether a site category is sensitive in itself.
#[must_use]
pub fn is_sensitive_category(category: &str) -> bool {
    SENSITIVE_CATEGORIES
        .iter()
        .any(|c| c.eq_ignore_ascii_case(category))
}

/// Groups shown as filter pills with the username-check results (Dashboard).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProfileGroup {
    Social,
    Professional,
    Hobbies,
    Sensitive,
    Other,
}

impl ProfileGroup {
    pub const ALL: [Self; 5] = [
        Self::Social,
        Self::Professional,
        Self::Hobbies,
        Self::Sensitive,
        Self::Other,
    ];

    /// The group of a dataset category. Sensitive categories always go to `Sensitive`.
    #[must_use]
    pub fn for_category(category: &str) -> Self {
        if is_sensitive_category(category) {
            return Self::Sensitive;
        }
        match category.to_ascii_lowercase().as_str() {
            "social" | "blog" | "images" | "video" | "music" | "art" => Self::Social,
            "business" | "coding" | "tech" | "finance" | "news" => Self::Professional,
            "gaming" | "hobby" | "shopping" => Self::Hobbies,
            _ => Self::Other,
        }
    }

    /// Fluent message id of the group's name.
    #[must_use]
    pub fn message_id(self) -> &'static str {
        match self {
            Self::Social => "profile-group-social",
            Self::Professional => "profile-group-professional",
            Self::Hobbies => "profile-group-hobbies",
            Self::Sensitive => "profile-group-sensitive",
            Self::Other => "profile-group-other",
        }
    }
}

/// Why a site could not give a clear answer. Uncertain results are never shown as found, never
/// shown as clean, and never add points.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum UncertainReason {
    /// The site refused the request or showed an anti-bot page (401, 403, 503, challenge).
    Blocked,
    /// The site asked us to slow down (429).
    RateLimited,
    /// No usable answer: timeout, network or TLS error, server error.
    Unreachable,
    /// The answer matched neither "found" nor "not found" (the site may have changed).
    Unexpected,
    /// The answer matched both "found" and "not found".
    Ambiguous,
    /// The site sent Vestige to another page (often a sign-in or home page). Redirects are
    /// never followed: they could lead to another host.
    Redirected,
}

impl UncertainReason {
    pub const ALL: [Self; 6] = [
        Self::Blocked,
        Self::RateLimited,
        Self::Unreachable,
        Self::Redirected,
        Self::Unexpected,
        Self::Ambiguous,
    ];

    /// Fluent message id of the explanation.
    #[must_use]
    pub fn message_id(self) -> &'static str {
        match self {
            Self::Blocked => "uncertain-blocked",
            Self::RateLimited => "uncertain-rate-limited",
            Self::Unreachable => "uncertain-unreachable",
            Self::Unexpected => "uncertain-unexpected",
            Self::Ambiguous => "uncertain-ambiguous",
            Self::Redirected => "uncertain-redirected",
        }
    }
}

/// Result of one site check for one username.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum SiteStatus {
    Found,
    NotFound,
    Uncertain { reason: UncertainReason },
}

/// Why a site of the list was not asked at all.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SkipReason {
    /// This username cannot appear in the site's address (e.g. an underscore in a subdomain).
    NotApplicable,
    /// The site puts the username in its host name; off by default (Settings).
    UsernameInHost,
    /// The check ended (Cancel or offline mode) before this site was asked.
    NotReached,
}

impl SkipReason {
    pub const ALL: [Self; 3] = [Self::NotApplicable, Self::UsernameInHost, Self::NotReached];

    /// Fluent message id of the explanation.
    #[must_use]
    pub fn message_id(self) -> &'static str {
        match self {
            Self::NotApplicable => "skipped-not-applicable",
            Self::UsernameInHost => "skipped-username-in-host",
            Self::NotReached => "skipped-not-reached",
        }
    }
}

/// Outcome of one site for one username, for the per-site list. "Error" is an uncertain
/// result: never shown as found, never as clean.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum SiteOutcome {
    Found,
    NotFound,
    Error {
        reason: UncertainReason,
        /// HTTP status of the answer, if there was one (Advanced view only).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        http_status: Option<u16>,
    },
    Skipped {
        reason: SkipReason,
    },
}

impl SiteOutcome {
    /// Stable short name: `found`, `not_found`, `error`, `skipped`.
    #[must_use]
    pub fn label(&self) -> &'static str {
        match self {
            Self::Found => "found",
            Self::NotFound => "not_found",
            Self::Error { .. } => "error",
            Self::Skipped { .. } => "skipped",
        }
    }

    /// The outcome of an answered request.
    #[must_use]
    pub fn from_status(status: SiteStatus, http_status: Option<u16>) -> Self {
        match status {
            SiteStatus::Found => Self::Found,
            SiteStatus::NotFound => Self::NotFound,
            SiteStatus::Uncertain { reason } => Self::Error {
                reason,
                http_status,
            },
        }
    }
}

/// One line of the per-site list: a site and what it answered for one username. Holds no
/// username and no profile address (those are in [`ProfileHit`] for found and error sites).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SiteCheck {
    /// Opaque reference to the username, as in [`ProfileHit::user_ref`].
    pub user_ref: String,
    pub site: String,
    pub category: String,
    pub outcome: SiteOutcome,
}

/// Decides a site check from the HTTP answer, following the WhatsMyName rules: "found" needs the
/// expected status **and** marker text, "not found" likewise, and anything else is uncertain.
#[must_use]
pub fn classify_response(
    status: u16,
    body: &str,
    found: (u16, &str),
    missing: (u16, &str),
) -> SiteStatus {
    let is_found = status == found.0 && body.contains(found.1);
    let is_missing = status == missing.0 && body.contains(missing.1);
    match (is_found, is_missing) {
        (true, false) => SiteStatus::Found,
        (false, true) => SiteStatus::NotFound,
        (true, true) => SiteStatus::Uncertain {
            reason: UncertainReason::Ambiguous,
        },
        (false, false) => SiteStatus::Uncertain {
            reason: if status == 429 {
                UncertainReason::RateLimited
            } else if (300..400).contains(&status) {
                UncertainReason::Redirected
            } else if matches!(status, 401 | 403 | 407 | 451 | 503) || looks_like_challenge(body) {
                UncertainReason::Blocked
            } else {
                UncertainReason::Unexpected
            },
        },
    }
}

/// Anti-bot interstitials that answer with a normal status code.
fn looks_like_challenge(body: &str) -> bool {
    const MARKERS: [&str; 6] = [
        "cf-chl",
        "Just a moment...",
        "Attention Required! | Cloudflare",
        "DDoS-Guard",
        "captcha",
        "Making sure you're not a bot",
    ];
    MARKERS.iter().any(|m| body.contains(m))
}

/// A site where a username was found, or could not be checked reliably.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProfileHit {
    /// Masked username, e.g. `s•••`.
    pub username: String,
    /// Opaque reference to the username (keyed hash), used to drop results of usernames the
    /// user has removed. Never reversible to the username.
    pub user_ref: String,
    /// Site display name.
    pub site: String,
    /// Site category as named in the dataset (e.g. `social`).
    pub category: String,
    /// Public profile URL, so the user can check it is really theirs.
    pub url: String,
    pub sensitive: bool,
    /// `Found` or `Uncertain` (not-found results are only counted).
    pub status: SiteStatus,
}

impl ProfileHit {
    #[must_use]
    pub fn group(&self) -> ProfileGroup {
        ProfileGroup::for_category(&self.category)
    }

    #[must_use]
    pub fn is_found(&self) -> bool {
        self.status == SiteStatus::Found
    }

    #[must_use]
    pub fn uncertain_reason(&self) -> Option<UncertainReason> {
        match self.status {
            SiteStatus::Uncertain { reason } => Some(reason),
            _ => None,
        }
    }
}

/// Per-username totals.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UsernameTally {
    /// Masked username.
    pub username: String,
    /// Opaque reference, as in [`ProfileHit::user_ref`].
    pub user_ref: String,
    pub found: u32,
    pub not_found: u32,
    pub uncertain: u32,
    /// Sites skipped because this username cannot appear in their URLs (e.g. as a subdomain).
    pub not_applicable: u32,
}

/// Why a username check ended before every site was checked.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CheckStop {
    /// The user pressed Cancel.
    Cancelled,
    /// Offline mode was turned on during the check.
    Offline,
}

/// The result of one username check.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProfileScan {
    /// When the check ran (Unix seconds).
    pub checked_at: u64,
    /// Site list used, e.g. "WhatsMyName 2026-11-09".
    pub dataset: String,
    /// Sites in the list (after Vestige's filters), per username.
    pub sites: u32,
    /// Site checks planned (sites × usernames, minus not-applicable ones).
    pub planned: u32,
    /// Site checks completed.
    pub checked: u32,
    /// `Some` if the check ended early: the unchecked sites are neither found nor clean.
    pub stopped: Option<CheckStop>,
    pub usernames: Vec<UsernameTally>,
    /// Found results first (sensitive first, then by site), then uncertain ones.
    pub hits: Vec<ProfileHit>,
    /// Every site of the list for every username: found, not found, error or skipped, so a
    /// failure is never silent. Empty in results saved before this list existed.
    #[serde(default)]
    pub results: Vec<SiteCheck>,
}

impl ProfileScan {
    pub fn found(&self) -> impl Iterator<Item = &ProfileHit> {
        self.hits.iter().filter(|h| h.is_found())
    }

    pub fn uncertain(&self) -> impl Iterator<Item = &ProfileHit> {
        self.hits.iter().filter(|h| !h.is_found())
    }

    /// Profiles that count towards the score: confirmed results only, one per site.
    #[must_use]
    pub fn exposures(&self) -> Vec<ProfileExposure> {
        let mut out: Vec<ProfileExposure> = Vec::new();
        for hit in self.found() {
            if !out.iter().any(|e| e.site == hit.site) {
                out.push(ProfileExposure {
                    site: hit.site.clone(),
                    sensitive: hit.sensitive,
                });
            }
        }
        out
    }

    /// True if every planned site was checked.
    #[must_use]
    pub fn complete(&self) -> bool {
        self.stopped.is_none() && self.checked >= self.planned
    }

    /// Keeps only the results of usernames still in the profile (by opaque reference).
    /// Returns `None` if no username is left.
    #[must_use]
    pub fn retain_users(&self, current_refs: &[String]) -> Option<Self> {
        let keep = |r: &String| current_refs.contains(r);
        let usernames: Vec<UsernameTally> = self
            .usernames
            .iter()
            .filter(|t| keep(&t.user_ref))
            .cloned()
            .collect();
        if usernames.is_empty() {
            return None;
        }
        let removed = self.usernames.len() - usernames.len();
        let mut scan = self.clone();
        scan.hits.retain(|h| keep(&h.user_ref));
        scan.results.retain(|r| keep(&r.user_ref));
        if removed > 0 {
            let per_user = |t: &UsernameTally| t.found + t.not_found + t.uncertain;
            scan.checked = usernames.iter().map(per_user).sum();
            scan.planned = usernames
                .iter()
                .map(|t| self.sites.saturating_sub(t.not_applicable))
                .sum();
        }
        scan.usernames = usernames;
        Some(scan)
    }

    /// Sorts hits: found before uncertain, sensitive first, then by site name.
    pub fn sort_hits(&mut self) {
        self.hits.sort_by(|a, b| {
            (
                !a.is_found(),
                !a.sensitive,
                a.site.to_lowercase(),
                &a.username,
            )
                .cmp(&(
                    !b.is_found(),
                    !b.sensitive,
                    b.site.to_lowercase(),
                    &b.username,
                ))
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn masking() {
        assert_eq!(mask_username("sample_user"), "s•••");
        assert_eq!(mask_username("ab"), "a•••");
        assert_eq!(mask_username("x"), "•••");
        assert_eq!(mask_username(""), "•••");
        assert_eq!(mask_username("élodie"), "é•••");
    }

    #[test]
    fn sensitive_categories_and_groups() {
        assert!(is_sensitive_category("dating"));
        assert!(is_sensitive_category("XX NSFW XX"));
        assert!(!is_sensitive_category("social"));
        assert_eq!(
            ProfileGroup::for_category("health"),
            ProfileGroup::Sensitive
        );
        assert_eq!(
            ProfileGroup::for_category("coding"),
            ProfileGroup::Professional
        );
        assert_eq!(ProfileGroup::for_category("gaming"), ProfileGroup::Hobbies);
        assert_eq!(ProfileGroup::for_category("social"), ProfileGroup::Social);
        assert_eq!(ProfileGroup::for_category("archived"), ProfileGroup::Other);
        assert_eq!(
            ProfileGroup::for_category("unknown-new"),
            ProfileGroup::Other
        );
    }

    #[test]
    fn classification_follows_the_dataset_rules() {
        let found = (200, "Profile of");
        let missing = (404, "Not found");
        let c = |status, body| classify_response(status, body, found, missing);
        assert_eq!(c(200, "<h1>Profile of sample</h1>"), SiteStatus::Found);
        assert_eq!(c(404, "Not found"), SiteStatus::NotFound);
        // The right status without the marker text is not enough.
        assert_eq!(
            c(200, "Welcome"),
            SiteStatus::Uncertain {
                reason: UncertainReason::Unexpected
            }
        );
        assert_eq!(
            c(404, "Gone"),
            SiteStatus::Uncertain {
                reason: UncertainReason::Unexpected
            }
        );
        for blocked in [401, 403, 503] {
            assert_eq!(
                c(blocked, "nope"),
                SiteStatus::Uncertain {
                    reason: UncertainReason::Blocked
                }
            );
        }
        assert_eq!(
            c(200, "<title>Just a moment...</title>"),
            SiteStatus::Uncertain {
                reason: UncertainReason::Blocked
            }
        );
        assert_eq!(
            c(429, ""),
            SiteStatus::Uncertain {
                reason: UncertainReason::RateLimited
            }
        );
        // A redirect is never followed: the site sent us elsewhere (often a sign-in page).
        for moved in [301, 302, 307, 308] {
            assert_eq!(
                c(moved, ""),
                SiteStatus::Uncertain {
                    reason: UncertainReason::Redirected
                }
            );
        }
        assert_eq!(
            SiteOutcome::from_status(c(403, ""), Some(403)),
            SiteOutcome::Error {
                reason: UncertainReason::Blocked,
                http_status: Some(403)
            }
        );
        assert_eq!(
            SiteOutcome::from_status(c(404, "Not found"), Some(404)).label(),
            "not_found"
        );
        // Same status for both outcomes: decided by the strings, and both present is ambiguous.
        let same = |body| classify_response(200, body, (200, "user-card"), (200, "no such user"));
        assert_eq!(same("user-card"), SiteStatus::Found);
        assert_eq!(same("no such user"), SiteStatus::NotFound);
        assert_eq!(
            same("user-card no such user"),
            SiteStatus::Uncertain {
                reason: UncertainReason::Ambiguous
            }
        );
    }

    fn hit(user_ref: &str, site: &str, status: SiteStatus, sensitive: bool) -> ProfileHit {
        ProfileHit {
            username: "s•••".into(),
            user_ref: user_ref.into(),
            site: site.into(),
            category: if sensitive { "dating" } else { "social" }.into(),
            url: format!("https://{}.example.com/sample_user", site.to_lowercase()),
            sensitive,
            status,
        }
    }

    fn scan() -> ProfileScan {
        let uncertain = SiteStatus::Uncertain {
            reason: UncertainReason::Blocked,
        };
        let mut scan = ProfileScan {
            checked_at: 1,
            dataset: "WhatsMyName test".into(),
            sites: 10,
            planned: 19,
            checked: 19,
            stopped: None,
            usernames: vec![
                UsernameTally {
                    username: "s•••".into(),
                    user_ref: "ref-a".into(),
                    found: 2,
                    not_found: 7,
                    uncertain: 1,
                    not_applicable: 0,
                },
                UsernameTally {
                    username: "a•••".into(),
                    user_ref: "ref-b".into(),
                    found: 1,
                    not_found: 8,
                    uncertain: 0,
                    not_applicable: 1,
                },
            ],
            results: vec![],
            hits: vec![
                hit("ref-a", "ExampleSocial", SiteStatus::Found, false),
                hit("ref-a", "SampleForum", uncertain, false),
                hit("ref-b", "ExampleSocial", SiteStatus::Found, false),
                hit("ref-a", "ExampleDating", SiteStatus::Found, true),
            ],
        };
        scan.sort_hits();
        scan
    }

    #[test]
    fn exposures_count_confirmed_profiles_once_per_site() {
        let scan = scan();
        assert_eq!(
            scan.exposures(),
            vec![
                ProfileExposure {
                    site: "ExampleDating".into(),
                    sensitive: true
                },
                ProfileExposure {
                    site: "ExampleSocial".into(),
                    sensitive: false
                },
            ],
            "uncertain results never count; the same site counts once"
        );
        assert_eq!(scan.hits[0].site, "ExampleDating", "sensitive first");
        assert!(!scan.hits[3].is_found(), "uncertain last");
        assert!(scan.complete());
    }

    #[test]
    fn removed_usernames_are_dropped() {
        let scan = scan();
        let kept = scan.retain_users(&["ref-b".to_owned()]).unwrap();
        assert_eq!(kept.usernames.len(), 1);
        assert!(kept.hits.iter().all(|h| h.user_ref == "ref-b"));
        assert_eq!((kept.checked, kept.planned), (9, 9));
        assert!(scan.retain_users(&["ref-z".to_owned()]).is_none());
        let unchanged = scan
            .retain_users(&["ref-a".to_owned(), "ref-b".to_owned()])
            .unwrap();
        assert_eq!(unchanged, scan);
    }

    #[test]
    fn stopped_checks_are_incomplete() {
        let mut scan = scan();
        scan.stopped = Some(CheckStop::Cancelled);
        assert!(!scan.complete());
        scan.stopped = None;
        scan.checked = 5;
        assert!(!scan.complete());
    }
}
