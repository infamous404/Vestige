//! Pwned Passwords (<https://haveibeenpwned.com/Passwords>) range API, using k-anonymity.
//!
//! Only the first 5 hex characters of the password's SHA-1 leave the machine. The response
//! lists every suffix in that bucket (padded with fake zero-count entries via `Add-Padding`,
//! so the response size reveals nothing) and the match happens locally.
//! The password, its hash and the suffix are zeroized after use. Results are never cached.

use std::sync::Arc;
use std::time::Duration;
use vestige_core::ledger::Purpose;

use async_trait::async_trait;
use reqwest::header::{HeaderMap, HeaderName, HeaderValue};
use secrecy::{ExposeSecret, SecretString};
use sha1::{Digest, Sha1};
use url::Url;
use vestige_core::{PasswordExposure, ProviderId};
use zeroize::Zeroizing;

use crate::ProviderError;
use crate::http::PoliteClient;
use crate::rate_limit::RateRule;
use crate::traits::{PasswordProvider, ProviderInfo};

pub const DEFAULT_BASE_URL: &str = "https://api.pwnedpasswords.com/";

/// The range API has no published rate limit; stay gentle anyway.
pub const RATE_RULE: RateRule = RateRule {
    min_interval: Duration::from_millis(200),
    max_per_hour: None,
};

const PREFIX_LEN: usize = 5;
const SUFFIX_LEN: usize = 35;

static INFO: ProviderInfo = ProviderInfo {
    id: ProviderId::PWNED_PASSWORDS,
    name: "Pwned Passwords",
    homepage: "https://haveibeenpwned.com/Passwords",
    requires_api_key: false,
};

#[derive(Debug)]
pub struct PwnedPasswords {
    client: Arc<PoliteClient>,
    base_url: Url,
}

impl PwnedPasswords {
    #[must_use]
    pub fn new(client: Arc<PoliteClient>) -> Self {
        let base_url = super::const_url(DEFAULT_BASE_URL);
        if let Some(host) = base_url.host_str() {
            client.set_rate_rule(host, RATE_RULE);
        }
        Self { client, base_url }
    }

    #[must_use]
    pub fn with_base_url(client: Arc<PoliteClient>, base_url: Url) -> Self {
        Self { client, base_url }
    }
}

#[async_trait]
impl PasswordProvider for PwnedPasswords {
    fn info(&self) -> &ProviderInfo {
        &INFO
    }

    async fn check_password(
        &self,
        password: &SecretString,
    ) -> Result<PasswordExposure, ProviderError> {
        if password.expose_secret().is_empty() {
            return Err(ProviderError::InvalidInput("password is empty"));
        }
        let (prefix, suffix) = split_hash(password);
        let url = self
            .base_url
            .join(&format!("range/{prefix}"))
            .map_err(|_| ProviderError::InvalidInput("bad base URL"))?;
        let mut headers = HeaderMap::new();
        headers.insert(
            HeaderName::from_static("add-padding"),
            HeaderValue::from_static("true"),
        );

        let resp = self
            .client
            .get(Purpose::PasswordCheck, url, headers)
            .await?;
        match resp.status {
            200 => parse_range(&resp.body, &suffix),
            status => Err(ProviderError::Http { status }),
        }
    }
}

/// Uppercase hex SHA-1 split into the 5-char prefix (sent) and 35-char suffix (kept local).
pub(crate) fn split_hash(password: &SecretString) -> (String, Zeroizing<String>) {
    let mut digest = Zeroizing::new([0u8; 20]);
    digest.copy_from_slice(&Sha1::digest(password.expose_secret().as_bytes()));
    let hex = Zeroizing::new(hex::encode_upper(digest.as_ref()));
    (
        hex[..PREFIX_LEN].to_owned(),
        Zeroizing::new(hex[PREFIX_LEN..].to_owned()),
    )
}

/// Finds `suffix` in a range response (`SUFFIX:COUNT` per line). Padding lines have count 0.
/// Every line is parsed, match or not, so the work done does not depend on the result.
pub(crate) fn parse_range(body: &str, suffix: &str) -> Result<PasswordExposure, ProviderError> {
    let mut times_seen = 0;
    let mut lines = 0usize;
    for line in body.lines().map(str::trim).filter(|l| !l.is_empty()) {
        let (candidate, count) = line
            .split_once(':')
            .ok_or_else(|| ProviderError::Parse("range line without ':'".into()))?;
        if candidate.len() != SUFFIX_LEN || !candidate.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Err(ProviderError::Parse(
                "range line with a malformed hash suffix".into(),
            ));
        }
        let count: u64 = count
            .trim()
            .parse()
            .map_err(|_| ProviderError::Parse("range line with a malformed count".into()))?;
        if candidate.eq_ignore_ascii_case(suffix) {
            times_seen = count;
        }
        lines += 1;
    }
    if lines == 0 {
        return Err(ProviderError::Parse("empty range response".into()));
    }
    Ok(PasswordExposure { times_seen })
}

#[cfg(test)]
mod tests {
    use super::*;

    const RANGE: &str = include_str!("../../tests/fixtures/pwned_range_5BAA6.txt");

    fn secret(s: &str) -> SecretString {
        SecretString::from(s.to_owned())
    }

    #[test]
    fn default_url_is_valid() {
        assert_eq!(
            super::super::const_url(DEFAULT_BASE_URL).host_str(),
            Some("api.pwnedpasswords.com")
        );
    }

    #[test]
    fn splits_known_sha1_vector() {
        // SHA-1("password") = 5BAA61E4C9B93F3F0682250B6CF8331B7EE68FD8
        let (prefix, suffix) = split_hash(&secret("password"));
        assert_eq!(prefix, "5BAA6");
        assert_eq!(suffix.as_str(), "1E4C9B93F3F0682250B6CF8331B7EE68FD8");
    }

    #[test]
    fn finds_exposed_password() {
        let exposure = parse_range(RANGE, "1E4C9B93F3F0682250B6CF8331B7EE68FD8").unwrap();
        assert_eq!(exposure.times_seen, 42);
        assert!(exposure.is_exposed());
    }

    #[test]
    fn padding_entries_count_as_not_found() {
        let exposure = parse_range(RANGE, "1E4C9B93F3F0682250B6CF8331B7EE68FD9").unwrap();
        assert!(!exposure.is_exposed());
    }

    #[test]
    fn absent_suffix_is_not_found() {
        let exposure = parse_range(RANGE, "FFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFF").unwrap();
        assert_eq!(exposure.times_seen, 0);
    }

    #[test]
    fn handles_crlf_and_lowercase() {
        let body =
            "1e4c9b93f3f0682250b6cf8331b7ee68fd8:7\r\n003D68EB55068C33ACE09247EE4C639306B:3\r\n";
        assert_eq!(
            parse_range(body, "1E4C9B93F3F0682250B6CF8331B7EE68FD8")
                .unwrap()
                .times_seen,
            7
        );
    }

    #[test]
    fn rejects_malformed_bodies() {
        for body in [
            "",
            "\r\n",
            "<html>",
            "ABC:1",
            "003D68EB55068C33ACE09247EE4C639306B:x",
        ] {
            assert!(
                matches!(parse_range(body, "X"), Err(ProviderError::Parse(_))),
                "{body:?}"
            );
        }
    }
}
