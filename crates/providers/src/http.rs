//! The one HTTP client every provider uses.

use std::error::Error as _;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use reqwest::header::{HeaderMap, RETRY_AFTER};
use url::Url;
use vestige_core::ledger::{LedgerEntry, Purpose};

use crate::ProviderError;
use crate::ledger::Ledger;
use crate::rate_limit::{RateLimiter, RateRule};

/// Hosts the lookup client may contact: breach lookups (XposedOrNot) and the Pwned Passwords
/// range API. Checked before every request; anything else is refused without being sent.
pub const LOOKUP_HOSTS: [&str; 2] = ["api.xposedornot.com", "api.pwnedpasswords.com"];

/// The optional Have I Been Pwned breach API. Only added (with [`Egress::with_hibp`]) when the
/// user supplies their own API key, which the app does not offer yet.
pub const HIBP_API_HOST: &str = "haveibeenpwned.com";

/// Where a client may connect. Enforced by [`PoliteClient`] before any request leaves the
/// machine, so no code path can reach a host that is not listed here.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Egress {
    exact: std::collections::BTreeSet<String>,
    /// `example.com` here allows `<one label>.example.com` (sites that put the username in a
    /// subdomain).
    subdomains_of: std::collections::BTreeSet<String>,
}

impl Egress {
    /// The lookup client's allowlist: [`LOOKUP_HOSTS`].
    #[must_use]
    pub fn lookups() -> Self {
        Self::hosts(LOOKUP_HOSTS)
    }

    /// Exactly these hosts.
    #[must_use]
    pub fn hosts<I, S>(hosts: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: AsRef<str>,
    {
        Self {
            exact: hosts
                .into_iter()
                .map(|h| h.as_ref().to_ascii_lowercase())
                .collect(),
            subdomains_of: std::collections::BTreeSet::new(),
        }
    }

    /// Also allows the optional HIBP breach API (only with the user's own key).
    #[must_use]
    pub fn with_hibp(mut self) -> Self {
        self.exact.insert(HIBP_API_HOST.to_owned());
        self
    }

    /// Also allows `<label>.<parent>` for one label (username-in-subdomain sites).
    #[must_use]
    pub fn with_subdomains_of(mut self, parent: &str) -> Self {
        self.subdomains_of.insert(parent.to_ascii_lowercase());
        self
    }

    /// Whether a request to `host` may be sent.
    #[must_use]
    pub fn allows(&self, host: &str) -> bool {
        let host = host.to_ascii_lowercase();
        if self.exact.contains(&host) {
            return true;
        }
        host.split_once('.')
            .is_some_and(|(label, parent)| !label.is_empty() && self.subdomains_of.contains(parent))
    }

    /// The host as it may appear in logs. For sites that put the username in a subdomain
    /// (`<username>.example.com`) the label is replaced, so a username never reaches a log.
    #[must_use]
    pub fn log_label(&self, host: &str) -> String {
        let host = host.to_ascii_lowercase();
        if self.exact.contains(&host) {
            return host;
        }
        match host.split_once('.') {
            Some((_, parent)) if self.subdomains_of.contains(parent) => format!("*.{parent}"),
            _ => "(unlisted host)".to_owned(),
        }
    }

    /// Exact hosts and subdomain parents, for tests and documentation.
    #[must_use]
    pub fn entries(&self) -> (Vec<String>, Vec<String>) {
        (
            self.exact.iter().cloned().collect(),
            self.subdomains_of.iter().cloned().collect(),
        )
    }
}

/// Shared on/off switch for offline mode. When on, no request leaves the machine.
#[derive(Debug, Clone, Default)]
pub struct OfflineSwitch(Arc<AtomicBool>);

impl OfflineSwitch {
    #[must_use]
    pub fn new(offline: bool) -> Self {
        Self(Arc::new(AtomicBool::new(offline)))
    }

    pub fn set(&self, offline: bool) {
        self.0.store(offline, Ordering::SeqCst);
    }

    #[must_use]
    pub fn is_offline(&self) -> bool {
        self.0.load(Ordering::SeqCst)
    }
}

/// Client settings. Defaults are the production values.
#[derive(Debug, Clone)]
pub struct HttpConfig {
    /// Identifies the app honestly. Never contains personal data.
    pub user_agent: String,
    /// Total time allowed for one attempt.
    pub timeout: Duration,
    pub connect_timeout: Duration,
    /// Extra attempts after the first one, for timeouts, network errors and 5xx.
    pub max_retries: u32,
    /// Exponential backoff base (attempt n waits `base * 2^n` plus jitter).
    pub backoff_base: Duration,
    /// A 429 is retried only if the server asks to wait at most this long.
    pub max_retry_wait: Duration,
    /// Responses larger than this are rejected.
    pub max_body_bytes: usize,
    /// Refuse plain `http://` URLs. Only disabled in tests against local mock servers.
    pub https_only: bool,
    /// Decode bodies that are not valid UTF-8 lossily instead of failing (web pages; APIs keep
    /// the strict check).
    pub lossy_text: bool,
    /// Rule for hosts without a specific one.
    pub default_rate_rule: RateRule,
    /// Hosts this client may contact. Every other request is refused before it is sent.
    pub egress: Egress,
    /// **Tests only; always empty in the app.** Host names that resolve to `127.0.0.1` without
    /// asking the operating system: an exact name, or `*.parent` for any name under `parent`.
    /// When it is not empty, every other name fails to resolve, so a test never depends on (or
    /// reaches) the system resolver, which differs between Windows, Linux and an offline
    /// network namespace. The egress allowlist is checked as usual before any request.
    /// Guarded: only test code may set it (`xtask/tests/workspace_guard.rs`).
    pub loopback_names: Vec<String>,
}

impl Default for HttpConfig {
    fn default() -> Self {
        Self {
            user_agent: format!(
                "Vestige/{} (open-source privacy self-check)",
                env!("CARGO_PKG_VERSION")
            ),
            timeout: Duration::from_secs(20),
            connect_timeout: Duration::from_secs(10),
            max_retries: 2,
            backoff_base: Duration::from_millis(500),
            max_retry_wait: Duration::from_secs(10),
            max_body_bytes: 4 * 1024 * 1024,
            https_only: true,
            lossy_text: false,
            default_rate_rule: RateRule::DEFAULT,
            egress: Egress::lookups(),
            loopback_names: Vec::new(),
        }
    }
}

/// The test resolver behind [`HttpConfig::loopback_names`]: listed names go to `127.0.0.1`
/// (the port comes from the URL), every other name is refused. Never asks the OS.
#[derive(Debug)]
struct LoopbackResolver(Vec<String>);

impl LoopbackResolver {
    fn matches(&self, name: &str) -> bool {
        let name = name.trim_end_matches('.').to_ascii_lowercase();
        self.0
            .iter()
            .any(|pattern| match pattern.strip_prefix("*.") {
                Some(parent) => name
                    .strip_suffix(parent)
                    .and_then(|rest| rest.strip_suffix('.'))
                    .is_some_and(|label| !label.is_empty()),
                None => name == *pattern,
            })
    }
}

impl reqwest::dns::Resolve for LoopbackResolver {
    fn resolve(&self, name: reqwest::dns::Name) -> reqwest::dns::Resolving {
        let found = self.matches(name.as_str());
        Box::pin(async move {
            if found {
                let addrs: reqwest::dns::Addrs = Box::new(std::iter::once(
                    std::net::SocketAddr::from(([127, 0, 0, 1], 0)),
                ));
                Ok(addrs)
            } else {
                Err("not a test host name".into())
            }
        })
    }
}

/// A fully read response.
#[derive(Debug, Clone)]
pub struct HttpResponse {
    pub status: u16,
    pub body: String,
}

/// Polite HTTP client: rate limits, retries with backoff, size cap, offline switch.
#[derive(Debug)]
pub struct PoliteClient {
    http: reqwest::Client,
    config: HttpConfig,
    limiter: RateLimiter,
    offline: OfflineSwitch,
    /// Where each request sent is recorded, if the app keeps a ledger.
    ledger: Option<Arc<Ledger>>,
}

impl PoliteClient {
    pub fn new(config: HttpConfig, offline: OfflineSwitch) -> Result<Self, ProviderError> {
        let mut builder = reqwest::Client::builder()
            .user_agent(config.user_agent.clone())
            .timeout(config.timeout)
            .connect_timeout(config.connect_timeout)
            .https_only(config.https_only)
            // API providers never need redirects; following them could send data elsewhere.
            .redirect(reqwest::redirect::Policy::none());
        if !config.loopback_names.is_empty() {
            builder = builder.dns_resolver(LoopbackResolver(config.loopback_names.clone()));
        }
        let http = builder
            .build()
            .map_err(|e| ProviderError::Network(describe(&e)))?;
        let limiter = RateLimiter::new(config.default_rate_rule);
        Ok(Self {
            http,
            config,
            limiter,
            offline,
            ledger: None,
        })
    }

    /// Records every request this client sends in `ledger`.
    #[must_use]
    pub fn with_ledger(mut self, ledger: Arc<Ledger>) -> Self {
        self.ledger = Some(ledger);
        self
    }

    /// The hosts this client may contact.
    #[must_use]
    pub fn egress(&self) -> &Egress {
        &self.config.egress
    }

    /// Sets the politeness rule for a host (e.g. `"api.xposedornot.com"`).
    pub fn set_rate_rule(&self, host: &str, rule: RateRule) {
        self.limiter.set_rule(host, rule);
    }

    #[must_use]
    pub fn offline_switch(&self) -> &OfflineSwitch {
        &self.offline
    }

    /// GET with rate limiting and retries, for one declared `purpose` (it says what kind of
    /// personal data the request carries; see the network ledger). Returns the final response for any status except
    /// 429 (→ [`ProviderError::RateLimited`]) and 5xx after retries (→ [`ProviderError::Http`]).
    pub async fn get(
        &self,
        purpose: Purpose,
        url: Url,
        headers: HeaderMap,
    ) -> Result<HttpResponse, ProviderError> {
        let host = url
            .host_str()
            .ok_or(ProviderError::InvalidInput("URL has no host"))?
            .to_owned();
        if !self.config.egress.allows(&host) {
            tracing::warn!("request refused: host not on the allowlist");
            return Err(ProviderError::HostNotAllowed);
        }
        // Never the raw host in logs: it can contain a username (see `Egress::log_label`).
        let log_host = self.config.egress.log_label(&host);
        let mut attempt: u32 = 0;
        loop {
            if self.offline.is_offline() {
                return Err(ProviderError::Offline);
            }
            self.limiter.acquire(&host).await?;
            let can_retry = attempt < self.config.max_retries;

            let bytes_sent = request_size(&url, &headers, &self.config.user_agent);
            let sent = self
                .send_once(url.clone(), headers.clone())
                .await
                .map_err(|err| err.without_host(&host, &log_host));
            // From here on a request left the computer: it goes in the ledger, whatever the
            // answer. (Offline mode, the allowlist and the rate limiter stop before this.)
            if let Some(ledger) = &self.ledger {
                let (status, bytes_received) = match &sent {
                    Ok((resp, _)) => (Some(resp.status), resp.body.len()),
                    Err(_) => (None, 0),
                };
                ledger.record(LedgerEntry {
                    at: std::time::SystemTime::now()
                        .duration_since(std::time::UNIX_EPOCH)
                        .map_or(0, |d| d.as_secs()),
                    host: log_host.clone(),
                    purpose,
                    bytes_sent,
                    bytes_received: u32::try_from(bytes_received).unwrap_or(u32::MAX),
                    status,
                });
            }
            match sent {
                Ok((resp, retry_after)) if resp.status == 429 => match retry_after {
                    Some(wait) if can_retry && wait <= self.config.max_retry_wait => {
                        tracing::debug!(host = %log_host, ?wait, "rate limited, waiting as asked");
                        tokio::time::sleep(wait).await;
                    }
                    _ => return Err(ProviderError::RateLimited { retry_after }),
                },
                Ok((resp, _)) if resp.status >= 500 => {
                    if !can_retry {
                        return Err(ProviderError::Http {
                            status: resp.status,
                        });
                    }
                    tracing::debug!(host = %log_host, status = resp.status, attempt, "server error, retrying");
                    self.backoff(attempt).await;
                }
                Ok((resp, _)) => {
                    tracing::debug!(host = %log_host, status = resp.status, "response");
                    return Ok(resp);
                }
                Err(err) if err.is_transient() && can_retry => {
                    tracing::debug!(host = %log_host, error = %err, attempt, "transient error, retrying");
                    self.backoff(attempt).await;
                }
                Err(err) => return Err(err),
            }
            attempt += 1;
        }
    }

    async fn send_once(
        &self,
        url: Url,
        headers: HeaderMap,
    ) -> Result<(HttpResponse, Option<Duration>), ProviderError> {
        let mut resp = self
            .http
            .get(url)
            .headers(headers)
            .send()
            .await
            .map_err(map_reqwest)?;
        let status = resp.status().as_u16();
        let retry_after = resp
            .headers()
            .get(RETRY_AFTER)
            .and_then(|v| v.to_str().ok())
            .and_then(|v| v.trim().parse::<u64>().ok())
            .map(Duration::from_secs);

        let max = self.config.max_body_bytes;
        if resp.content_length().is_some_and(|len| len > max as u64) {
            return Err(ProviderError::ResponseTooLarge);
        }
        let mut body = Vec::new();
        while let Some(chunk) = resp.chunk().await.map_err(map_reqwest)? {
            if body.len() + chunk.len() > max {
                return Err(ProviderError::ResponseTooLarge);
            }
            body.extend_from_slice(&chunk);
        }
        let body = if self.config.lossy_text {
            String::from_utf8_lossy(&body).into_owned()
        } else {
            String::from_utf8(body)
                .map_err(|_| ProviderError::Parse("response is not valid UTF-8".into()))?
        };
        Ok((HttpResponse { status, body }, retry_after))
    }

    async fn backoff(&self, attempt: u32) {
        let exp = self
            .config
            .backoff_base
            .saturating_mul(2u32.saturating_pow(attempt));
        let jitter_cap = u64::try_from(self.config.backoff_base.as_millis() / 2).unwrap_or(0);
        let jitter = Duration::from_millis(fastrand::u64(0..=jitter_cap));
        tokio::time::sleep(exp + jitter).await;
    }
}

/// Approximate size of a GET request as text: request line and headers, before encryption
/// and HTTP/2 compression. Shown in the network ledger as "sent".
fn request_size(url: &Url, headers: &HeaderMap, user_agent: &str) -> u32 {
    let line =
        "GET  HTTP/1.1\r\n".len() + url.path().len() + url.query().map_or(0, |q| q.len() + 1);
    let header = |name: &str, value: usize| name.len() + ": \r\n".len() + value;
    let fixed = header("host", url.host_str().map_or(0, str::len))
        + header("user-agent", user_agent.len())
        + header("accept", "*/*".len());
    let extra: usize = headers
        .iter()
        .map(|(name, value)| header(name.as_str(), value.len()))
        .sum();
    u32::try_from(line + fixed + extra + "\r\n".len()).unwrap_or(u32::MAX)
}

/// Replaces every occurrence of `host` (any letter case) in `message` with `label`. Error
/// texts of the TLS and DNS layers can name the server (`certificate not valid for
/// "<username>.example.com"`), and for some sites the host name contains the username.
pub(crate) fn redact_host(message: &str, host: &str, label: &str) -> String {
    if host.is_empty() {
        return message.to_owned();
    }
    let (lower, needle) = (message.to_ascii_lowercase(), host.to_ascii_lowercase());
    let mut out = String::with_capacity(message.len());
    let mut from = 0;
    while let Some(at) = lower[from..].find(&needle) {
        out.push_str(&message[from..from + at]);
        out.push_str(label);
        from += at + needle.len();
    }
    out.push_str(&message[from..]);
    out
}

/// Converts a reqwest error, stripping the URL (it may contain the user's email).
fn map_reqwest(err: reqwest::Error) -> ProviderError {
    if err.is_timeout() {
        ProviderError::Timeout
    } else {
        ProviderError::Network(describe(&err.without_url()))
    }
}

/// Error message including its source chain. Callers must strip URLs first.
fn describe(err: &reqwest::Error) -> String {
    let mut msg = err.to_string();
    let mut source = err.source();
    while let Some(s) = source {
        msg.push_str(": ");
        msg.push_str(&s.to_string());
        source = s.source();
    }
    msg
}

#[cfg(test)]
mod tests {

    #[test]
    fn loopback_resolver_matches_only_listed_names() {
        let r = super::LoopbackResolver(vec!["*.localhost".into(), "exact.test".into()]);
        assert!(r.matches("zzsampleuser.localhost"));
        assert!(r.matches("ZZ.LOCALHOST."));
        assert!(r.matches("exact.test"));
        assert!(
            !r.matches("localhost"),
            "the parent itself is not a subdomain"
        );
        assert!(!r.matches(".localhost"));
        assert!(!r.matches("evil-localhost"));
        assert!(!r.matches("sub.exact.test"));
        assert!(!r.matches("example.com"));
    }

    use super::redact_host;

    /// Fake data: a username-in-subdomain host, as the TLS and DNS layers would name it.
    #[test]
    fn host_names_are_removed_from_error_text() {
        let host = "zzsampleuser.example.com";
        let label = "*.example.com";
        for (text, expected) in [
            (
                "invalid peer certificate: certificate not valid for name \"zzsampleuser.example.com\"",
                "invalid peer certificate: certificate not valid for name \"*.example.com\"",
            ),
            (
                "dns error: ZZSampleUser.Example.COM: no such host; zzsampleuser.example.com again",
                "dns error: *.example.com: no such host; *.example.com again",
            ),
            ("connection refused", "connection refused"),
        ] {
            let got = redact_host(text, host, label);
            assert_eq!(got, expected);
            assert!(!got.to_lowercase().contains("zzsampleuser"));
        }
        assert_eq!(redact_host("unchanged", "", "x"), "unchanged");
    }
}
