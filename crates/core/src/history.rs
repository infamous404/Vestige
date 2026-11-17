//! History: what is kept of each past result, and what changed between two of them.
//!
//! An entry holds the score, the level, the date, and the *names* of the findings (breach ids,
//! site names) with their counts. It never holds a password, an email address (not even masked),
//! a username or a profile address: those stay in the latest result only.

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

use crate::scan::{PasswordOutcome, ScanResult};
use crate::scoring::Level;

/// How long history entries are kept: 24 months.
pub const HISTORY_RETENTION_SECS: u64 = 730 * 24 * 60 * 60;

/// How long a saved lookup may be used as a fallback: 30 days after it was fetched.
pub const LOOKUP_RETENTION_SECS: u64 = 30 * 24 * 60 * 60;

/// One past result, reduced to what the trend and the "what changed" list need.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HistoryEntry {
    /// Seconds since the Unix epoch.
    pub scanned_at: u64,
    pub score: u8,
    pub level: Level,
    pub weights_version: u16,
    /// Ids of the breaches found (sorted, no duplicates).
    pub breaches: Vec<String>,
    /// How many of them are unverified.
    pub unverified_breaches: u32,
    /// `Some(true)` if the checked password was in breach lists, `Some(false)` if it was
    /// checked and not found, `None` if no password was checked. Never the password.
    pub password_found: Option<bool>,
    /// Names of the sites with a confirmed public profile (sorted, no duplicates). Site names
    /// only: no username, no address.
    pub profile_sites: Vec<String>,
    pub sensitive_profiles: u32,
    pub uncertain_sites: u32,
    /// Email addresses that got an answer / that were in the check (counts only).
    pub emails_checked: u32,
    pub emails_total: u32,
}

impl HistoryEntry {
    /// Reduces a result to its history entry.
    #[must_use]
    pub fn from_result(result: &ScanResult) -> Self {
        let count = |n: usize| u32::try_from(n).unwrap_or(u32::MAX);
        let breaches: BTreeSet<&str> = result.breaches.iter().map(|b| b.id.as_str()).collect();
        let unverified: BTreeSet<&str> = result
            .breaches
            .iter()
            .filter(|b| !b.verified)
            .map(|b| b.id.as_str())
            .collect();
        let found: Vec<_> = result.profiles.iter().flat_map(|p| p.found()).collect();
        let sites: BTreeSet<&str> = found.iter().map(|h| h.site.as_str()).collect();
        let sensitive: BTreeSet<&str> = found
            .iter()
            .filter(|h| h.sensitive)
            .map(|h| h.site.as_str())
            .collect();
        Self {
            scanned_at: result.scanned_at,
            score: result.report.score,
            level: result.report.level,
            weights_version: result.report.weights_version,
            breaches: breaches.into_iter().map(str::to_owned).collect(),
            unverified_breaches: count(unverified.len()),
            password_found: match result.password {
                Some(PasswordOutcome::Checked { times_seen }) => Some(times_seen > 0),
                _ => None,
            },
            profile_sites: sites.into_iter().map(str::to_owned).collect(),
            sensitive_profiles: count(sensitive.len()),
            uncertain_sites: result
                .profiles
                .as_ref()
                .map_or(0, |p| count(p.uncertain().count())),
            emails_checked: count(result.emails.iter().filter(|e| e.has_result()).count()),
            emails_total: count(result.emails.len()),
        }
    }
}

/// What changed between two entries.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Changes {
    /// New score minus the earlier one.
    pub score_delta: i16,
    pub new_breaches: Vec<String>,
    pub gone_breaches: Vec<String>,
    pub new_profiles: Vec<String>,
    pub gone_profiles: Vec<String>,
    /// The checked password is now found in breach lists (it was not, or was not checked).
    pub password_now_found: bool,
    /// The checked password was found before and is not any more.
    pub password_no_longer_found: bool,
    /// The two results used different scoring weights, so part of the score change may come
    /// from the rules, not from the findings.
    pub weights_changed: bool,
}

impl Changes {
    /// True if nothing changed at all.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.score_delta == 0
            && self.new_breaches.is_empty()
            && self.gone_breaches.is_empty()
            && self.new_profiles.is_empty()
            && self.gone_profiles.is_empty()
            && !self.password_now_found
            && !self.password_no_longer_found
    }
}

fn only_in(a: &[String], b: &[String]) -> Vec<String> {
    a.iter().filter(|x| !b.contains(x)).cloned().collect()
}

/// What changed from `earlier` to `later`.
#[must_use]
pub fn changes(earlier: &HistoryEntry, later: &HistoryEntry) -> Changes {
    Changes {
        score_delta: i16::from(later.score) - i16::from(earlier.score),
        new_breaches: only_in(&later.breaches, &earlier.breaches),
        gone_breaches: only_in(&earlier.breaches, &later.breaches),
        new_profiles: only_in(&later.profile_sites, &earlier.profile_sites),
        gone_profiles: only_in(&earlier.profile_sites, &later.profile_sites),
        password_now_found: later.password_found == Some(true)
            && earlier.password_found != Some(true),
        password_no_longer_found: earlier.password_found == Some(true)
            && later.password_found == Some(false),
        weights_changed: earlier.weights_version != later.weights_version,
    }
}

/// Entries older than the retention period, as of `now` (to delete).
#[must_use]
pub fn history_cutoff(now: u64) -> u64 {
    now.saturating_sub(HISTORY_RETENTION_SECS)
}

/// Saved lookups fetched before this moment are deleted.
#[must_use]
pub fn lookup_cutoff(now: u64) -> u64 {
    now.saturating_sub(LOOKUP_RETENTION_SECS)
}

/// A fake history for demo mode and screenshots: three earlier results leading to the "Typical"
/// example. Fake data only.
#[must_use]
pub fn demo_history() -> Vec<HistoryEntry> {
    let latest = HistoryEntry::from_result(&crate::scan::demo_result());
    let month = 30 * 24 * 60 * 60;
    let mut first = latest.clone();
    first.scanned_at = latest.scanned_at - 3 * month;
    first.score = 58;
    first.level = Level::Medium;
    first.breaches.retain(|b| b != "SampleTravel");
    first.password_found = None;
    first.profile_sites.clear();
    first.sensitive_profiles = 0;
    first.uncertain_sites = 0;
    let mut second = first.clone();
    second.scanned_at = latest.scanned_at - 2 * month;
    second.score = 74;
    second.level = Level::High;
    second.password_found = Some(true);
    let mut third = latest.clone();
    third.scanned_at = latest.scanned_at - month;
    third.profile_sites.clear();
    third.sensitive_profiles = 0;
    third.uncertain_sites = 0;
    third.score = 82;
    vec![first, second, third, latest]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scan::demo_result;

    #[test]
    fn an_entry_never_holds_personal_data() {
        let result = demo_result();
        let entry = HistoryEntry::from_result(&result);
        let json = serde_json::to_string(&entry).unwrap();

        assert_eq!(entry.score, result.report.score);
        assert_eq!(entry.breaches.len(), 3);
        assert_eq!(entry.profile_sites.len(), 3);
        assert_eq!(entry.password_found, Some(true));

        // No address (masked or not), no username (masked or not), no profile address.
        for email in &result.emails {
            assert!(!json.contains(&email.masked), "masked email in {json}");
            assert!(
                !json.contains(&email.email_ref),
                "email reference in {json}"
            );
        }
        for hit in result.profiles.iter().flat_map(|p| &p.hits) {
            assert!(!json.contains(&hit.url), "profile address in {json}");
            assert!(
                !json.contains(&hit.user_ref),
                "username reference in {json}"
            );
        }
        assert!(!json.contains('@') && !json.contains("http"), "{json}");
        assert!(!json.contains("sample_user"), "username in {json}");
        assert!(!json.contains("times_seen"), "password details in {json}");
    }

    #[test]
    fn entries_are_sorted_and_deduplicated() {
        let mut result = demo_result();
        let again = result.breaches[0].clone();
        result.breaches.push(again);
        let entry = HistoryEntry::from_result(&result);
        assert_eq!(
            entry.breaches.len(),
            3,
            "the same breach for two emails counts once"
        );
        let mut sorted = entry.breaches.clone();
        sorted.sort();
        assert_eq!(entry.breaches, sorted);
    }

    #[test]
    fn changes_between_two_entries() {
        let history = demo_history();
        let (first, second, third, latest) = (&history[0], &history[1], &history[2], &history[3]);

        let c = changes(first, second);
        assert_eq!(c.score_delta, 16);
        assert!(c.password_now_found && !c.password_no_longer_found);
        assert!(c.new_breaches.is_empty() && c.gone_breaches.is_empty());

        let c = changes(second, third);
        assert_eq!(c.new_breaches, ["SampleTravel"]);
        assert!(!c.password_now_found, "it was already found");

        let c = changes(third, latest);
        assert_eq!(c.new_profiles.len(), 3);
        assert_eq!(c.score_delta, i16::from(latest.score) - 82);

        let back = changes(latest, first);
        assert_eq!(back.gone_breaches, ["SampleTravel"]);
        assert_eq!(back.gone_profiles.len(), 3);
        assert!(
            !back.password_no_longer_found,
            "not checked is not 'no longer found'"
        );

        assert!(changes(latest, latest).is_empty());
    }

    #[test]
    fn retention_periods() {
        assert_eq!(HISTORY_RETENTION_SECS / 86_400, 730);
        assert_eq!(LOOKUP_RETENTION_SECS / 86_400, 30);
        assert_eq!(history_cutoff(10), 0);
        assert_eq!(lookup_cutoff(LOOKUP_RETENTION_SECS + 5), 5);
    }

    #[test]
    fn demo_history_is_ordered_and_ends_with_the_typical_example() {
        let history = demo_history();
        assert!(
            history
                .windows(2)
                .all(|w| w[0].scanned_at < w[1].scanned_at)
        );
        assert_eq!(history[3], HistoryEntry::from_result(&demo_result()));
    }
}
