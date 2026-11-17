//! XposedOrNot (<https://xposedornot.com>): free, keyless email breach lookups.
//!
//! Uses `GET /v1/breach-analytics?email=…`, which returns breach details in one call.
//! Free-tier limits (per IP, per endpoint): 2/second, 25/hour, 100/day. We stay under them.
//! Terms require attribution wherever results are shown.

use std::sync::Arc;
use std::time::Duration;
use vestige_core::ledger::Purpose;

use async_trait::async_trait;
use reqwest::header::HeaderMap;
use serde::Deserialize;
use url::Url;
use vestige_core::{Breach, BreachDate, DataClass, EmailAddress, PasswordRisk, ProviderId};

use crate::ProviderError;
use crate::de::{lenient_bool, lenient_u64, non_empty};
use crate::http::PoliteClient;
use crate::rate_limit::RateRule;
use crate::traits::{EmailBreachProvider, ProviderInfo};

pub const DEFAULT_BASE_URL: &str = "https://api.xposedornot.com/";

/// Conservative: 1 request/second and 20/hour (documented limits are 2/s and 25/h).
pub const RATE_RULE: RateRule = RateRule {
    min_interval: Duration::from_secs(1),
    max_per_hour: Some(20),
};

static INFO: ProviderInfo = ProviderInfo {
    id: ProviderId::XPOSEDORNOT,
    name: "XposedOrNot",
    homepage: "https://xposedornot.com",
    requires_api_key: false,
};

#[derive(Debug)]
pub struct XposedOrNot {
    client: Arc<PoliteClient>,
    base_url: Url,
}

impl XposedOrNot {
    /// Production endpoint, with its rate rule registered on the client.
    #[must_use]
    pub fn new(client: Arc<PoliteClient>) -> Self {
        let base_url = super::const_url(DEFAULT_BASE_URL);
        if let Some(host) = base_url.host_str() {
            client.set_rate_rule(host, RATE_RULE);
        }
        Self { client, base_url }
    }

    /// Custom endpoint (tests, mirrors). No rate rule is registered.
    #[must_use]
    pub fn with_base_url(client: Arc<PoliteClient>, base_url: Url) -> Self {
        Self { client, base_url }
    }
}

#[async_trait]
impl EmailBreachProvider for XposedOrNot {
    fn info(&self) -> &ProviderInfo {
        &INFO
    }

    async fn breaches_for_email(&self, email: &EmailAddress) -> Result<Vec<Breach>, ProviderError> {
        let mut url = self
            .base_url
            .join("v1/breach-analytics")
            .map_err(|_| ProviderError::InvalidInput("bad base URL"))?;
        url.query_pairs_mut().append_pair("email", email.expose());

        let resp = self
            .client
            .get(Purpose::BreachLookup, url, HeaderMap::new())
            .await?;
        match resp.status {
            200 => parse_analytics(&resp.body),
            // Documented "no data found" for some endpoints.
            404 => Ok(Vec::new()),
            status => Err(ProviderError::Http { status }),
        }
    }
}

#[derive(Deserialize)]
struct AnalyticsResponse {
    #[serde(rename = "ExposedBreaches", default)]
    exposed_breaches: Option<ExposedBreaches>,
}

#[derive(Deserialize)]
struct ExposedBreaches {
    #[serde(default)]
    breaches_details: Vec<XonBreach>,
}

#[derive(Deserialize)]
struct XonBreach {
    breach: String,
    #[serde(default)]
    details: Option<String>,
    #[serde(default)]
    domain: Option<String>,
    #[serde(default)]
    industry: Option<String>,
    #[serde(default)]
    password_risk: Option<String>,
    #[serde(default, deserialize_with = "lenient_bool")]
    verified: bool,
    #[serde(default)]
    xposed_data: Option<String>,
    #[serde(default)]
    xposed_date: Option<String>,
    #[serde(default, deserialize_with = "lenient_u64")]
    xposed_records: Option<u64>,
}

/// Parses a `breach-analytics` body. An all-null body means "not found".
pub(crate) fn parse_analytics(body: &str) -> Result<Vec<Breach>, ProviderError> {
    let parsed: AnalyticsResponse =
        serde_json::from_str(body).map_err(|e| ProviderError::from_json(&e))?;
    let details = parsed
        .exposed_breaches
        .map(|e| e.breaches_details)
        .unwrap_or_default();
    Ok(details.into_iter().map(into_breach).collect())
}

fn into_breach(b: XonBreach) -> Breach {
    let data_classes = b
        .xposed_data
        .as_deref()
        .unwrap_or_default()
        .split(';')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(DataClass::parse)
        .collect();
    Breach {
        id: b.breach.trim().to_owned(),
        title: b.breach.trim().to_owned(),
        domain: non_empty(b.domain),
        date: b.xposed_date.as_deref().and_then(BreachDate::parse),
        records: b.xposed_records,
        data_classes,
        description: non_empty(b.details),
        password_risk: b
            .password_risk
            .as_deref()
            .map_or(PasswordRisk::Unknown, PasswordRisk::parse),
        verified: b.verified,
        sensitive: false,
        industry: non_empty(b.industry),
        source: ProviderId::XPOSEDORNOT,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FOUND: &str = include_str!("../../tests/fixtures/xon_analytics_found.json");
    const NOT_FOUND: &str = include_str!("../../tests/fixtures/xon_analytics_not_found.json");

    #[test]
    fn default_url_is_valid() {
        assert_eq!(
            super::super::const_url(DEFAULT_BASE_URL).host_str(),
            Some("api.xposedornot.com")
        );
    }

    #[test]
    fn parses_found_response() {
        let breaches = parse_analytics(FOUND).unwrap();
        assert_eq!(breaches.len(), 2);

        let shop = &breaches[0];
        assert_eq!(shop.id, "ExampleShop");
        assert_eq!(shop.domain.as_deref(), Some("exampleshop.test"));
        assert_eq!(shop.date, BreachDate::parse("2021"));
        assert_eq!(shop.records, Some(254_967));
        assert_eq!(shop.password_risk, PasswordRisk::EasyToCrack);
        assert!(shop.verified);
        assert_eq!(
            shop.data_classes,
            vec![
                DataClass::EmailAddresses,
                DataClass::Passwords,
                DataClass::Names,
                DataClass::PhoneNumbers
            ]
        );
        assert_eq!(shop.source, ProviderId::XPOSEDORNOT);

        let forum = &breaches[1];
        assert_eq!(forum.domain, None, "empty domain becomes None");
        assert_eq!(forum.records, Some(1500), "numeric strings are accepted");
        assert!(!forum.verified);
        assert_eq!(forum.password_risk, PasswordRisk::StrongHash);
        assert!(
            forum
                .data_classes
                .contains(&DataClass::Other("Spoken languages".into()))
        );
    }

    #[test]
    fn parses_not_found_response() {
        assert!(parse_analytics(NOT_FOUND).unwrap().is_empty());
        assert!(
            parse_analytics(r#"{"Error":"Not found","email":null}"#)
                .unwrap()
                .is_empty()
        );
    }

    #[test]
    fn rejects_non_json() {
        let err = parse_analytics("<html>maintenance</html>").unwrap_err();
        assert!(matches!(err, ProviderError::Parse(_)));
        assert!(
            !err.to_string().contains("maintenance"),
            "errors never echo the body"
        );
    }
}
