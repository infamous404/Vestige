//! Provider errors. Messages never contain URLs, emails, passwords or API keys.

use std::time::Duration;

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ProviderError {
    #[error("offline mode is on; no network requests are made")]
    Offline,
    #[error("network error: {0}")]
    Network(String),
    #[error("the request timed out")]
    Timeout,
    #[error("the provider is rate limiting requests")]
    RateLimited { retry_after: Option<Duration> },
    #[error("the local request budget for this provider is used up; try again later")]
    BudgetExhausted { retry_after: Duration },
    #[error("the API key was rejected")]
    Unauthorized,
    #[error("unexpected HTTP status {status}")]
    Http { status: u16 },
    #[error("unexpected response format: {0}")]
    Parse(String),
    #[error("the response was larger than allowed")]
    ResponseTooLarge,
    #[error("invalid input: {0}")]
    InvalidInput(&'static str),
    /// The request was refused before leaving the machine: the host is not on the client's
    /// allowlist ([`crate::http::Egress`]). The host is not included, as it may contain a username.
    #[error("the host is not on Vestige's list of allowed hosts")]
    HostNotAllowed,
}

impl ProviderError {
    /// Whether the next provider in a fallback chain should be tried.
    ///
    /// Offline mode and invalid input are not provider failures: trying another source would
    /// either break offline mode or fail the same way.
    #[must_use]
    pub fn allows_fallback(&self) -> bool {
        !matches!(
            self,
            Self::Offline | Self::InvalidInput(_) | Self::HostNotAllowed
        )
    }

    /// Whether retrying the same request may succeed.
    #[must_use]
    pub(crate) fn is_transient(&self) -> bool {
        matches!(self, Self::Network(_) | Self::Timeout)
    }

    /// The same error with the request's host removed from its text (see
    /// [`crate::http::redact_host`]): only free-text variants can carry one.
    #[must_use]
    pub(crate) fn without_host(self, host: &str, label: &str) -> Self {
        match self {
            Self::Network(text) => Self::Network(crate::http::redact_host(&text, host, label)),
            Self::Parse(text) => Self::Parse(crate::http::redact_host(&text, host, label)),
            other => other,
        }
    }

    /// Builds a parse error from a serde_json error without echoing any response content.
    pub(crate) fn from_json(err: &serde_json::Error) -> Self {
        Self::Parse(format!(
            "{:?} error at line {} column {}",
            err.classify(),
            err.line(),
            err.column()
        ))
    }
}
