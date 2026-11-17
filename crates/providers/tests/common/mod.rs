//! Shared helpers for integration tests. All data is fake.
#![allow(dead_code, unreachable_pub)]

use std::sync::Arc;
use std::time::Duration;

use vestige_providers::http::{Egress, HttpConfig, OfflineSwitch, PoliteClient};
use vestige_providers::rate_limit::RateRule;

/// Fake address used across tests. Never a real person.
pub const EMAIL: &str = "jane.doe@example.com";

pub fn test_config() -> HttpConfig {
    HttpConfig {
        https_only: false, // wiremock serves plain http on 127.0.0.1
        backoff_base: Duration::from_millis(1),
        max_retry_wait: Duration::from_secs(2),
        default_rate_rule: RateRule::UNLIMITED,
        egress: Egress::hosts(["127.0.0.1"]), // the local mock server only
        ..HttpConfig::default()
    }
}

pub fn client_with(config: HttpConfig, offline: bool) -> Arc<PoliteClient> {
    Arc::new(PoliteClient::new(config, OfflineSwitch::new(offline)).unwrap())
}

pub fn client() -> Arc<PoliteClient> {
    client_with(test_config(), false)
}

pub fn fixture(name: &str) -> String {
    let path = format!("{}/tests/fixtures/{name}", env!("CARGO_MANIFEST_DIR"));
    std::fs::read_to_string(path).unwrap()
}
