//! Have I Been Pwned (<https://haveibeenpwned.com>) breached-account API. Optional: only used
//! when the user supplies their own API key (kept in the OS keychain by the storage layer).

use std::sync::Arc;
use std::time::Duration;
use vestige_core::ledger::Purpose;

use async_trait::async_trait;
use reqwest::header::{HeaderMap, HeaderName, HeaderValue};
use secrecy::{ExposeSecret, SecretString};
use serde::Deserialize;
use url::Url;
use vestige_core::{Breach, BreachDate, DataClass, EmailAddress, PasswordRisk, ProviderId};

use crate::ProviderError;
use crate::de::non_empty;
use crate::http::PoliteClient;
use crate::rate_limit::RateRule;
use crate::traits::{EmailBreachProvider, ProviderInfo};

pub const DEFAULT_BASE_URL: &str = "https://haveibeenpwned.com/api/v3/";

/// The lowest paid tier allows 10 requests/minute.
pub const RATE_RULE: RateRule = RateRule {
    min_interval: Duration::from_secs(6),
    max_per_hour: None,
};

static INFO: ProviderInfo = ProviderInfo {
    id: ProviderId::HIBP,
    name: "Have I Been Pwned",
    homepage: "https://haveibeenpwned.com",
    requires_api_key: true,
};

#[derive(Debug)]
pub struct Hibp {
    client: Arc<PoliteClient>,
    base_url: Url,
    api_key: SecretString,
}

impl Hibp {
    #[must_use]
    pub fn new(client: Arc<PoliteClient>, api_key: SecretString) -> Self {
        let base_url = super::const_url(DEFAULT_BASE_URL);
        if let Some(host) = base_url.host_str() {
            client.set_rate_rule(host, RATE_RULE);
        }
        Self {
            client,
            base_url,
            api_key,
        }
    }

    #[must_use]
    pub fn with_base_url(client: Arc<PoliteClient>, base_url: Url, api_key: SecretString) -> Self {
        Self {
            client,
            base_url,
            api_key,
        }
    }
}

#[async_trait]
impl EmailBreachProvider for Hibp {
    fn info(&self) -> &ProviderInfo {
        &INFO
    }

    async fn breaches_for_email(&self, email: &EmailAddress) -> Result<Vec<Breach>, ProviderError> {
        let mut url = self
            .base_url
            .join("breachedaccount/")
            .map_err(|_| ProviderError::InvalidInput("bad base URL"))?;
        url.path_segments_mut()
            .map_err(|()| ProviderError::InvalidInput("bad base URL"))?
            .pop_if_empty()
            .push(email.expose());
        url.query_pairs_mut()
            .append_pair("truncateResponse", "false");

        let mut key = HeaderValue::from_str(self.api_key.expose_secret())
            .map_err(|_| ProviderError::InvalidInput("API key contains invalid characters"))?;
        key.set_sensitive(true);
        let mut headers = HeaderMap::new();
        headers.insert(HeaderName::from_static("hibp-api-key"), key);

        let resp = self.client.get(Purpose::BreachLookup, url, headers).await?;
        match resp.status {
            200 => parse_breached_account(&resp.body),
            404 => Ok(Vec::new()),
            401 => Err(ProviderError::Unauthorized),
            status => Err(ProviderError::Http { status }),
        }
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
struct HibpBreach {
    name: String,
    #[serde(default)]
    title: Option<String>,
    #[serde(default)]
    domain: Option<String>,
    #[serde(default)]
    breach_date: Option<String>,
    #[serde(default)]
    pwn_count: Option<u64>,
    #[serde(default)]
    description: Option<String>,
    #[serde(default)]
    data_classes: Vec<String>,
    #[serde(default)]
    is_verified: bool,
    #[serde(default)]
    is_fabricated: bool,
    #[serde(default)]
    is_sensitive: bool,
}

pub(crate) fn parse_breached_account(body: &str) -> Result<Vec<Breach>, ProviderError> {
    let parsed: Vec<HibpBreach> =
        serde_json::from_str(body).map_err(|e| ProviderError::from_json(&e))?;
    Ok(parsed.into_iter().map(into_breach).collect())
}

fn into_breach(b: HibpBreach) -> Breach {
    let title = non_empty(b.title).unwrap_or_else(|| b.name.clone());
    Breach {
        id: b.name,
        title,
        domain: non_empty(b.domain),
        date: b.breach_date.as_deref().and_then(BreachDate::parse),
        records: b.pwn_count,
        data_classes: b.data_classes.iter().map(|c| DataClass::parse(c)).collect(),
        description: non_empty(b.description),
        // HIBP does not report how passwords were stored.
        password_risk: PasswordRisk::Unknown,
        verified: b.is_verified && !b.is_fabricated,
        sensitive: b.is_sensitive,
        industry: None,
        source: ProviderId::HIBP,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FIXTURE: &str = include_str!("../../tests/fixtures/hibp_breachedaccount.json");

    #[test]
    fn default_url_is_valid() {
        assert_eq!(
            super::super::const_url(DEFAULT_BASE_URL).host_str(),
            Some("haveibeenpwned.com")
        );
    }

    #[test]
    fn parses_breaches() {
        let breaches = parse_breached_account(FIXTURE).unwrap();
        assert_eq!(breaches.len(), 2);

        let shop = &breaches[0];
        assert_eq!(shop.id, "ExampleShop");
        assert_eq!(shop.title, "Example Shop");
        assert_eq!(
            shop.date.map(|d| d.to_string()).as_deref(),
            Some("2021-03-14")
        );
        assert_eq!(shop.records, Some(254_967));
        assert!(shop.data_classes.contains(&DataClass::DatesOfBirth));
        assert!(shop.verified && !shop.sensitive);

        let club = &breaches[1];
        assert_eq!(club.domain, None);
        assert!(club.sensitive && !club.verified);
        assert!(club.data_classes.contains(&DataClass::SexualOrientation));
    }
}
