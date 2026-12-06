//! Username check: is there a public profile for the user's own usernames on the sites of the
//! bundled WhatsMyName list?
//!
//! Rules (see `docs/threat-model.md`):
//! - Only the usernames the user added, only public profile pages: GET requests, no login, no
//!   POST, no cookies or anti-abuse headers, no CAPTCHA solving, no spoofed browser identity
//!   (our honest user-agent is always used, even where the dataset suggests a browser one).
//! - Polite: limited concurrency, at most one request every 2 s to the same host, short
//!   timeouts, one attempt per site, a Cancel that stops at once, nothing in offline mode.
//! - Reliable: a site is "found" only with the expected status *and* text; anything unclear is
//!   "uncertain", which is never shown as found or clean.
//! - Usernames never appear in logs or errors (masked as `s•••`).

use std::collections::BTreeMap;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU32, AtomicUsize, Ordering};
use std::time::Duration;
use vestige_core::ledger::Purpose;

use reqwest::header::{HeaderMap, HeaderName, HeaderValue};
use serde::Deserialize;
use tokio::sync::watch;
use url::Url;
use vestige_core::profile::{
    CheckStop, ProfileHit, ProfileScan, SiteCheck, SiteOutcome, SiteStatus, SkipReason,
    UncertainReason, UsernameTally, classify_response, is_sensitive_category, mask_username,
};

use crate::ProviderError;
use crate::http::{Egress, HttpConfig, PoliteClient};
use crate::rate_limit::RateRule;

/// Site checks running at the same time.
pub const CONCURRENCY: usize = 6;

/// Settings for the username-check client: short timeout, a single attempt per site, at most
/// one request every 2 s (and 60 an hour) per host, honest user-agent, HTTPS only, no redirects,
/// and an allowlist of exactly the hosts in `sites` (so this client can reach nothing else).
#[must_use]
pub fn http_config(sites: &SiteList) -> HttpConfig {
    HttpConfig {
        egress: sites.egress(),
        timeout: Duration::from_secs(10),
        connect_timeout: Duration::from_secs(6),
        max_retries: 0,
        max_retry_wait: Duration::ZERO,
        max_body_bytes: 2 * 1024 * 1024,
        lossy_text: true,
        default_rate_rule: RateRule {
            min_interval: Duration::from_secs(2),
            max_per_hour: Some(60),
        },
        ..HttpConfig::default()
    }
}

// ---------------------------------------------------------------------------------------------
// Site list
// ---------------------------------------------------------------------------------------------

/// Which dataset entries Vestige may use.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SitePolicy {
    /// Skip plain `http://` entries. Only off in tests against local mock servers.
    pub https_only: bool,
}

impl SitePolicy {
    pub const PRODUCTION: Self = Self { https_only: true };
}

/// Headers a GET entry may carry. A dataset `User-Agent` is ignored (never spoofed); any other
/// header (cookies, anti-abuse tokens, referer, origin...) excludes the site.
const ALLOWED_HEADERS: [&str; 2] = ["accept", "accept-language"];
const IGNORED_HEADERS: [&str; 1] = ["user-agent"];
/// Anti-bot walls we do not try to get through.
const CHALLENGE_PROTECTIONS: [&str; 3] = ["captcha", "anubis", "ddos-guard"];

/// One usable site.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Site {
    pub name: String,
    /// Dataset category, e.g. `social`.
    pub category: String,
    uri_check: String,
    uri_pretty: Option<String>,
    headers: Vec<(String, String)>,
    strip_bad_char: String,
    e_code: u16,
    e_string: String,
    m_code: u16,
    m_string: String,
}

impl Site {
    /// The site's address has the username in its host name (`<username>.example.com`).
    #[must_use]
    pub fn username_in_host(&self) -> bool {
        self.uri_check
            .split_once("://")
            .map(|(_, rest)| rest.split(['/', '?', '#']).next().unwrap_or_default())
            .is_some_and(|host| host.contains("{account}"))
    }
}

/// Entries left out, by reason.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Skipped {
    /// Marked broken in the dataset (`valid: false`).
    pub broken: u32,
    /// Need a POST request.
    pub post: u32,
    /// Need headers we do not send (cookies, anti-abuse tokens...).
    pub headers: u32,
    /// Plain HTTP.
    pub http: u32,
    /// Behind a CAPTCHA or proof-of-work wall.
    pub challenge: u32,
    /// Put the username in the host name (`<username>.example.com`), where the DNS resolver
    /// and the network can read it. Only counted in a list made by
    /// [`SiteList::without_username_in_host`]; not part of [`Skipped::total`], because the user
    /// can turn these sites on.
    pub username_in_host: u32,
}

impl Skipped {
    #[must_use]
    pub fn total(&self) -> u32 {
        self.broken + self.post + self.headers + self.http + self.challenge
    }
}

/// The sites a username check visits.
#[derive(Debug, Clone)]
pub struct SiteList {
    pub sites: Vec<Site>,
    pub skipped: Skipped,
    /// Label stored with results, e.g. "WhatsMyName 2026-11-09".
    pub dataset: String,
    /// Sites left out because they put the username in the host name (name, category); shown
    /// as "skipped" in the per-site list. Empty for the full list.
    pub host_sites: Vec<(String, String)>,
    policy: SitePolicy,
}

#[derive(Deserialize)]
struct RawData {
    sites: Vec<RawSite>,
}

#[derive(Deserialize)]
struct RawSite {
    name: String,
    uri_check: String,
    #[serde(default)]
    uri_pretty: Option<String>,
    #[serde(default)]
    post_body: Option<String>,
    #[serde(default)]
    headers: Option<BTreeMap<String, String>>,
    #[serde(default)]
    strip_bad_char: Option<String>,
    e_code: u16,
    e_string: String,
    m_string: String,
    m_code: u16,
    cat: String,
    #[serde(default)]
    valid: Option<bool>,
    #[serde(default)]
    protection: Vec<String>,
}

impl SiteList {
    /// The bundled WhatsMyName dataset (no download).
    pub fn bundled() -> Result<Self, ProviderError> {
        Self::parse(
            vestige_wmn_data::WMN_DATA_JSON,
            &format!("WhatsMyName {}", vestige_wmn_data::DATASET_DATE),
            SitePolicy::PRODUCTION,
        )
    }

    /// Parses a dataset in the WhatsMyName format and keeps the entries Vestige may use.
    pub fn parse(json: &str, dataset: &str, policy: SitePolicy) -> Result<Self, ProviderError> {
        let raw: RawData = serde_json::from_str(json)
            .map_err(|e| ProviderError::Parse(format!("site list: {e}")))?;
        let mut skipped = Skipped::default();
        let mut sites = Vec::new();
        for s in raw.sites {
            if s.valid == Some(false) {
                skipped.broken += 1;
                continue;
            }
            if s.post_body.is_some() {
                skipped.post += 1;
                continue;
            }
            let mut headers = Vec::new();
            let mut unusable = false;
            for (name, value) in s.headers.unwrap_or_default() {
                let lower = name.to_ascii_lowercase();
                if ALLOWED_HEADERS.contains(&lower.as_str()) {
                    headers.push((lower, value));
                } else if !IGNORED_HEADERS.contains(&lower.as_str()) {
                    unusable = true;
                }
            }
            if unusable {
                skipped.headers += 1;
                continue;
            }
            let https = s.uri_check.starts_with("https://");
            if !https && (policy.https_only || !s.uri_check.starts_with("http://")) {
                skipped.http += 1;
                continue;
            }
            if s.protection.iter().any(|p| {
                CHALLENGE_PROTECTIONS
                    .iter()
                    .any(|c| p.eq_ignore_ascii_case(c))
            }) {
                skipped.challenge += 1;
                continue;
            }
            sites.push(Site {
                name: s.name,
                category: s.cat,
                uri_check: s.uri_check,
                uri_pretty: s.uri_pretty,
                headers,
                strip_bad_char: s.strip_bad_char.unwrap_or_default(),
                e_code: s.e_code,
                e_string: s.e_string,
                m_code: s.m_code,
                m_string: s.m_string,
            });
        }
        Ok(Self {
            sites,
            skipped,
            dataset: dataset.to_owned(),
            host_sites: Vec::new(),
            policy,
        })
    }

    /// The same list without the sites that put the username in the host name. This is the
    /// default list: for those sites the username is visible to the DNS resolver and to anyone
    /// watching the network (DNS question, TLS handshake), not only to the site.
    #[must_use]
    pub fn without_username_in_host(&self) -> Self {
        let sites: Vec<Site> = self
            .sites
            .iter()
            .filter(|site| !site.username_in_host())
            .cloned()
            .collect();
        let host_sites: Vec<(String, String)> = self
            .sites
            .iter()
            .filter(|site| site.username_in_host())
            .map(|site| (site.name.clone(), site.category.clone()))
            .collect();
        let removed = u32::try_from(host_sites.len()).unwrap_or(u32::MAX);
        Self {
            sites,
            skipped: Skipped {
                username_in_host: removed,
                ..self.skipped
            },
            dataset: self.dataset.clone(),
            host_sites,
            policy: self.policy,
        }
    }

    /// The hosts this list may contact: each site's host, or `<label>.<parent>` for sites that
    /// put the username in a subdomain. Nothing else.
    #[must_use]
    pub fn egress(&self) -> Egress {
        let mut exact = Vec::new();
        let mut parents = Vec::new();
        for site in &self.sites {
            let Some((_, rest)) = site.uri_check.split_once("://") else {
                continue;
            };
            let host = rest.split(['/', '?', '#', ':']).next().unwrap_or_default();
            match host.strip_prefix("{account}.") {
                Some(parent) => parents.push(parent.to_owned()),
                None if !host.contains("{account}") => exact.push(host.to_owned()),
                None => {} // unusual template: no request can be built for it (see `target`)
            }
        }
        parents
            .iter()
            .fold(Egress::hosts(exact), |e, p| e.with_subdomains_of(p))
    }

    /// Sites in each dataset category (for the docs and the review).
    #[must_use]
    pub fn count_by_category(&self) -> BTreeMap<String, u32> {
        let mut out = BTreeMap::new();
        for site in &self.sites {
            *out.entry(site.category.clone()).or_insert(0) += 1;
        }
        out
    }
}

// ---------------------------------------------------------------------------------------------
// One site
// ---------------------------------------------------------------------------------------------

/// The URL to request and the profile URL to show, or `None` if the username cannot appear in
/// this site's URLs (e.g. an underscore in a subdomain).
fn target(site: &Site, username: &str, policy: SitePolicy) -> Option<(Url, String)> {
    let name: String = username
        .chars()
        .filter(|c| !site.strip_bad_char.contains(*c))
        .collect();
    // "." and ".." are path steps: the URL parser would turn ".../u/.." into the site's parent
    // page (even when encoded as %2E), which can answer like a found profile.
    if name.is_empty() || name == "." || name == ".." {
        return None;
    }
    let after_scheme = site.uri_check.split_once("://")?.1;
    let host_template = after_scheme
        .split(['/', '?', '#'])
        .next()
        .unwrap_or_default();
    let value = if host_template.contains("{account}") {
        if !is_dns_label(&name) {
            return None;
        }
        name.to_ascii_lowercase()
    } else {
        percent_encode(&name)
    };
    let url = Url::parse(&site.uri_check.replace("{account}", &value)).ok()?;
    let scheme_ok = url.scheme() == "https" || (!policy.https_only && url.scheme() == "http");
    // The username can never move the request to another host.
    let expected_host = host_template
        .replace("{account}", &value)
        .to_ascii_lowercase();
    let host = match url.port() {
        Some(port) => format!("{}:{port}", url.host_str()?),
        None => url.host_str()?.to_owned(),
    };
    if !scheme_ok || host != expected_host {
        return None;
    }
    let pretty = site
        .uri_pretty
        .as_deref()
        .unwrap_or(&site.uri_check)
        .replace("{account}", &value);
    Some((url, pretty))
}

fn is_dns_label(s: &str) -> bool {
    (1..=63).contains(&s.len())
        && s.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
        && !s.starts_with('-')
        && !s.ends_with('-')
}

/// Percent-encodes everything except unreserved characters (RFC 3986), so a username can never
/// add a path segment, a query or a fragment.
fn percent_encode(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for b in s.bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'.' | b'_' | b'~') {
            out.push(char::from(b));
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

/// What one request means, with the HTTP status if there was an answer. `Err(())` = stop the
/// whole check (offline mode turned on).
async fn check_site(
    client: &PoliteClient,
    site: &Site,
    url: Url,
) -> Result<(SiteStatus, Option<u16>), ()> {
    let mut headers = HeaderMap::new();
    for (name, value) in &site.headers {
        if let (Ok(n), Ok(v)) = (
            HeaderName::from_bytes(name.as_bytes()),
            HeaderValue::from_str(value),
        ) {
            headers.insert(n, v);
        }
    }
    let uncertain = |reason, status| Ok((SiteStatus::Uncertain { reason }, status));
    match client.get(Purpose::UsernameCheck, url, headers).await {
        Ok(resp) => Ok((
            classify_response(
                resp.status,
                &resp.body,
                (site.e_code, &site.e_string),
                (site.m_code, &site.m_string),
            ),
            Some(resp.status),
        )),
        Err(ProviderError::Offline) => Err(()),
        Err(ProviderError::RateLimited { .. }) => {
            uncertain(UncertainReason::RateLimited, Some(429))
        }
        Err(ProviderError::BudgetExhausted { .. }) => uncertain(UncertainReason::RateLimited, None),
        Err(ProviderError::Http { status: 503 }) => uncertain(UncertainReason::Blocked, Some(503)),
        Err(ProviderError::Http { status }) => {
            uncertain(UncertainReason::Unreachable, Some(status))
        }
        Err(ProviderError::Timeout | ProviderError::Network(_)) => {
            uncertain(UncertainReason::Unreachable, None)
        }
        Err(_) => uncertain(UncertainReason::Unexpected, None),
    }
}

// ---------------------------------------------------------------------------------------------
// The whole check
// ---------------------------------------------------------------------------------------------

/// One username to check. The raw username stays in memory and in request URLs only.
#[derive(Clone)]
pub struct UsernameInput {
    pub username: String,
    /// Opaque reference (see [`crate::cache::CacheKeyer::subject_ref`]).
    pub user_ref: String,
}

impl std::fmt::Debug for UsernameInput {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UsernameInput")
            .field("username", &mask_username(&self.username))
            .finish_non_exhaustive()
    }
}

/// Progress, for the UI. Counts only, no usernames.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct CheckProgress {
    pub planned: u32,
    pub done: u32,
    pub found: u32,
    pub uncertain: u32,
}

/// Shared between the running check and the app: Cancel and live progress.
#[derive(Debug)]
pub struct CheckControl {
    cancel: watch::Sender<bool>,
    planned: AtomicU32,
    done: AtomicU32,
    found: AtomicU32,
    uncertain: AtomicU32,
}

impl Default for CheckControl {
    fn default() -> Self {
        Self::new()
    }
}

impl CheckControl {
    #[must_use]
    pub fn new() -> Self {
        Self {
            cancel: watch::Sender::new(false),
            planned: AtomicU32::new(0),
            done: AtomicU32::new(0),
            found: AtomicU32::new(0),
            uncertain: AtomicU32::new(0),
        }
    }

    /// Stops the check as soon as possible: no new request starts, requests in flight are
    /// abandoned.
    pub fn cancel(&self) {
        self.cancel.send_replace(true);
    }

    #[must_use]
    pub fn is_cancelled(&self) -> bool {
        *self.cancel.borrow()
    }

    async fn cancelled(&self) {
        let mut rx = self.cancel.subscribe();
        // Only fails if the sender is gone, which cannot happen while `self` lives.
        let _ = rx.wait_for(|c| *c).await;
    }

    #[must_use]
    pub fn progress(&self) -> CheckProgress {
        CheckProgress {
            planned: self.planned.load(Ordering::Relaxed),
            done: self.done.load(Ordering::Relaxed),
            found: self.found.load(Ordering::Relaxed),
            uncertain: self.uncertain.load(Ordering::Relaxed),
        }
    }
}

struct Job<'a> {
    user: usize,
    site: &'a Site,
    url: Url,
    pretty: String,
}

/// Checks every username against every site. Never fails: unclear answers are "uncertain", and
/// a Cancel or offline mode ends the check early with `stopped` set.
pub async fn check_usernames(
    client: &PoliteClient,
    sites: &SiteList,
    users: &[UsernameInput],
    control: &CheckControl,
    now: u64,
) -> ProfileScan {
    let mut tallies: Vec<UsernameTally> = users
        .iter()
        .map(|u| UsernameTally {
            username: mask_username(&u.username),
            user_ref: u.user_ref.clone(),
            found: 0,
            not_found: 0,
            uncertain: 0,
            not_applicable: 0,
        })
        .collect();

    // Username by username, so two requests to the same site are naturally far apart.
    let mut jobs: Vec<Job<'_>> = Vec::new();
    let mut skipped: Vec<SiteCheck> = Vec::new();
    let skip = |user: &UsernameInput, name: &str, category: &str, reason| SiteCheck {
        user_ref: user.user_ref.clone(),
        site: name.to_owned(),
        category: category.to_owned(),
        outcome: SiteOutcome::Skipped { reason },
    };
    for (i, user) in users.iter().enumerate() {
        for site in &sites.sites {
            match target(site, &user.username, sites.policy) {
                Some((url, pretty)) => jobs.push(Job {
                    user: i,
                    site,
                    url,
                    pretty,
                }),
                None => {
                    tallies[i].not_applicable += 1;
                    skipped.push(skip(
                        user,
                        &site.name,
                        &site.category,
                        SkipReason::NotApplicable,
                    ));
                }
            }
        }
        for (name, category) in &sites.host_sites {
            skipped.push(skip(user, name, category, SkipReason::UsernameInHost));
        }
    }
    let planned = u32::try_from(jobs.len()).unwrap_or(u32::MAX);
    control.planned.store(planned, Ordering::Relaxed);

    let tallies = Mutex::new(tallies);
    let hits: Mutex<Vec<ProfileHit>> = Mutex::new(Vec::new());
    // Outcome of each job, by job index (`None` = not reached).
    let outcomes: Mutex<Vec<Option<SiteOutcome>>> = Mutex::new(vec![None; jobs.len()]);
    let next = AtomicUsize::new(0);
    let went_offline = std::sync::atomic::AtomicBool::new(false);
    let stop = watch::Sender::new(false);

    let worker = || async {
        let mut stop_rx = stop.subscribe();
        loop {
            if control.is_cancelled() || *stop_rx.borrow() {
                break;
            }
            let index = next.fetch_add(1, Ordering::Relaxed);
            let Some(job) = jobs.get(index) else {
                break;
            };
            let result = tokio::select! {
                r = check_site(client, job.site, job.url.clone()) => r,
                () = control.cancelled() => break,
                _ = stop_rx.wait_for(|s| *s) => break,
            };
            let Ok((status, http_status)) = result else {
                went_offline.store(true, Ordering::Relaxed);
                stop.send_replace(true);
                break;
            };
            if let Some(slot) = outcomes
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner)
                .get_mut(index)
            {
                *slot = Some(SiteOutcome::from_status(status, http_status));
            }
            let masked = mask_username(&users[job.user].username);
            tracing::debug!(site = %job.site.name, user = %masked, ?status, ?http_status, "site checked");
            {
                let mut t = tallies
                    .lock()
                    .unwrap_or_else(std::sync::PoisonError::into_inner);
                let tally = &mut t[job.user];
                match status {
                    SiteStatus::Found => tally.found += 1,
                    SiteStatus::NotFound => tally.not_found += 1,
                    SiteStatus::Uncertain { .. } => tally.uncertain += 1,
                }
            }
            match status {
                SiteStatus::Found => control.found.fetch_add(1, Ordering::Relaxed),
                SiteStatus::Uncertain { .. } => control.uncertain.fetch_add(1, Ordering::Relaxed),
                SiteStatus::NotFound => 0,
            };
            if status != SiteStatus::NotFound {
                hits.lock()
                    .unwrap_or_else(std::sync::PoisonError::into_inner)
                    .push(ProfileHit {
                        username: masked,
                        user_ref: users[job.user].user_ref.clone(),
                        site: job.site.name.clone(),
                        category: job.site.category.clone(),
                        url: job.pretty.clone(),
                        sensitive: is_sensitive_category(&job.site.category),
                        status,
                    });
            }
            control.done.fetch_add(1, Ordering::Relaxed);
        }
    };
    futures_util::future::join_all((0..CONCURRENCY).map(|_| worker())).await;

    let tallies = tallies
        .into_inner()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let checked: u32 = tallies
        .iter()
        .map(|t| t.found + t.not_found + t.uncertain)
        .sum();
    let stopped = if went_offline.load(Ordering::Relaxed) {
        Some(CheckStop::Offline)
    } else if checked < planned && control.is_cancelled() {
        Some(CheckStop::Cancelled)
    } else {
        None
    };
    let outcomes = outcomes
        .into_inner()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let mut results: Vec<SiteCheck> = jobs
        .iter()
        .zip(outcomes)
        .map(|(job, outcome)| SiteCheck {
            user_ref: users[job.user].user_ref.clone(),
            site: job.site.name.clone(),
            category: job.site.category.clone(),
            outcome: outcome.unwrap_or(SiteOutcome::Skipped {
                reason: SkipReason::NotReached,
            }),
        })
        .collect();
    results.extend(skipped);
    let mut scan = ProfileScan {
        checked_at: now,
        dataset: sites.dataset.clone(),
        sites: u32::try_from(sites.sites.len()).unwrap_or(u32::MAX),
        planned,
        checked,
        stopped,
        usernames: tallies,
        hits: hits
            .into_inner()
            .unwrap_or_else(std::sync::PoisonError::into_inner),
        results,
    };
    scan.sort_hits();
    tracing::info!(
        usernames = users.len(),
        planned,
        checked,
        found = scan.found().count(),
        uncertain = scan.uncertain().count(),
        ?stopped,
        "username check finished"
    );
    scan
}

#[cfg(test)]
mod tests {
    use super::*;

    fn site(uri_check: &str) -> Site {
        Site {
            name: "ExampleSocial".into(),
            category: "social".into(),
            uri_check: uri_check.into(),
            uri_pretty: None,
            headers: vec![],
            strip_bad_char: String::new(),
            e_code: 200,
            e_string: "profile".into(),
            m_code: 404,
            m_string: "missing".into(),
        }
    }

    #[test]
    fn usernames_cannot_escape_the_url() {
        let s = site("https://social.example.com/u/{account}");
        let p = SitePolicy::PRODUCTION;
        let (url, pretty) = target(&s, "sample_user", p).unwrap();
        assert_eq!(url.as_str(), "https://social.example.com/u/sample_user");
        assert_eq!(pretty, "https://social.example.com/u/sample_user");
        let (url, _) = target(&s, "a/../b?x=1#y", p).unwrap();
        assert_eq!(
            url.as_str(),
            "https://social.example.com/u/a%2F..%2Fb%3Fx%3D1%23y"
        );
        let (url, _) = target(&s, "élise", p).unwrap();
        assert_eq!(url.path(), "/u/%C3%A9lise");
        // Path steps would ask the parent page instead of a profile.
        for dots in [".", ".."] {
            assert!(target(&s, dots, p).is_none(), "{dots}");
        }
        // A username cannot change the host, even with "@".
        let s = site("https://{account}.blog.example.com/");
        assert!(target(&s, "evil.example.org", p).is_none());
        assert!(
            target(&s, "sample_user", p).is_none(),
            "_ is not valid in a host"
        );
        let (url, _) = target(&s, "Sample-User", p).unwrap();
        assert_eq!(url.host_str(), Some("sample-user.blog.example.com"));
    }

    #[test]
    fn stripped_characters_and_pretty_urls() {
        let mut s = site("https://api.example.com/users/{account}");
        s.uri_pretty = Some("https://example.com/@{account}".into());
        s.strip_bad_char = ".".into();
        let (url, pretty) = target(&s, "sample.user", SitePolicy::PRODUCTION).unwrap();
        assert_eq!(url.as_str(), "https://api.example.com/users/sampleuser");
        assert_eq!(pretty, "https://example.com/@sampleuser");
        assert!(target(&s, ".", SitePolicy::PRODUCTION).is_none());
    }

    #[test]
    fn http_only_in_tests() {
        let s = site("http://127.0.0.1:9/u/{account}");
        assert!(target(&s, "x1", SitePolicy::PRODUCTION).is_none());
        assert!(target(&s, "x1", SitePolicy { https_only: false }).is_some());
    }

    #[test]
    fn input_debug_masks_the_username() {
        let input = UsernameInput {
            username: "sample_user".into(),
            user_ref: "r".into(),
        };
        let shown = format!("{input:?}");
        assert!(!shown.contains("sample_user"), "{shown}");
        assert!(shown.contains("s•••"));
    }
}
