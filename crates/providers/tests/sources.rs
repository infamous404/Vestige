//! Each source against a local mock server, with fake fixtures.

#![allow(clippy::unwrap_used, clippy::expect_used)] // Test code: panics are failures.

mod common;

use secrecy::SecretString;
use url::Url;
use vestige_core::{EmailAddress, ProviderId};
use vestige_providers::ProviderError;
use vestige_providers::sources::{Hibp, PwnedPasswords, XposedOrNot};
use vestige_providers::traits::{EmailBreachProvider, PasswordProvider};
use wiremock::matchers::{header, method, path, query_param};
use wiremock::{Mock, MockServer, ResponseTemplate};

fn base(server: &MockServer) -> Url {
    Url::parse(&format!("{}/", server.uri())).unwrap()
}

fn email() -> EmailAddress {
    EmailAddress::parse(common::EMAIL).unwrap()
}

// ---------- XposedOrNot ----------

#[tokio::test]
async fn xposedornot_found() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/v1/breach-analytics"))
        .and(query_param("email", common::EMAIL))
        .respond_with(
            ResponseTemplate::new(200).set_body_string(common::fixture("xon_analytics_found.json")),
        )
        .expect(1)
        .mount(&server)
        .await;

    let xon = XposedOrNot::with_base_url(common::client(), base(&server));
    let breaches = xon.breaches_for_email(&email()).await.unwrap();
    assert_eq!(breaches.len(), 2);
    assert!(breaches.iter().all(|b| b.source == ProviderId::XPOSEDORNOT));
    assert_eq!(xon.info().name, "XposedOrNot");
}

#[tokio::test]
async fn xposedornot_not_found_variants() {
    let server = MockServer::start().await;
    Mock::given(path("/v1/breach-analytics"))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_string(common::fixture("xon_analytics_not_found.json")),
        )
        .up_to_n_times(1)
        .with_priority(1)
        .mount(&server)
        .await;
    Mock::given(path("/v1/breach-analytics"))
        .respond_with(
            ResponseTemplate::new(404).set_body_string(r#"{"Error":"Not found","email":null}"#),
        )
        .mount(&server)
        .await;

    let xon = XposedOrNot::with_base_url(common::client(), base(&server));
    assert!(xon.breaches_for_email(&email()).await.unwrap().is_empty());
    assert!(xon.breaches_for_email(&email()).await.unwrap().is_empty());
}

#[tokio::test]
async fn xposedornot_unexpected_status() {
    let server = MockServer::start().await;
    Mock::given(path("/v1/breach-analytics"))
        .respond_with(ResponseTemplate::new(403))
        .mount(&server)
        .await;

    let xon = XposedOrNot::with_base_url(common::client(), base(&server));
    assert_eq!(
        xon.breaches_for_email(&email()).await.unwrap_err(),
        ProviderError::Http { status: 403 }
    );
}

// ---------- Pwned Passwords ----------

#[tokio::test]
async fn pwned_passwords_sends_only_the_5_char_prefix() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/range/5BAA6"))
        .and(header("add-padding", "true"))
        .respond_with(
            ResponseTemplate::new(200).set_body_string(common::fixture("pwned_range_5BAA6.txt")),
        )
        .expect(1)
        .mount(&server)
        .await;

    let pp = PwnedPasswords::with_base_url(common::client(), base(&server));
    let exposure = pp
        .check_password(&SecretString::from("password".to_owned()))
        .await
        .unwrap();
    assert_eq!(exposure.times_seen, 42);

    // Inspect exactly what left the "machine".
    let requests = server.received_requests().await.unwrap();
    assert_eq!(requests.len(), 1);
    let req = &requests[0];
    assert_eq!(req.url.path(), "/range/5BAA6");
    assert_eq!(req.url.query(), None);
    assert!(req.body.is_empty());
    let everything = format!("{} {:?}", req.url, req.headers);
    assert!(!everything.contains("1E4C9B93"), "hash suffix leaked");
    assert!(
        !everything.to_lowercase().contains("password"),
        "password leaked"
    );
}

#[tokio::test]
async fn pwned_passwords_rejects_empty_password_without_a_request() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .respond_with(ResponseTemplate::new(200))
        .expect(0)
        .mount(&server)
        .await;

    let pp = PwnedPasswords::with_base_url(common::client(), base(&server));
    let err = pp
        .check_password(&SecretString::from(String::new()))
        .await
        .unwrap_err();
    assert!(matches!(err, ProviderError::InvalidInput(_)));
}

// ---------- Have I Been Pwned ----------

#[tokio::test]
async fn hibp_sends_key_and_parses() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path(format!("/breachedaccount/{}", common::EMAIL)))
        .and(query_param("truncateResponse", "false"))
        .and(header("hibp-api-key", "fake-test-key"))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_string(common::fixture("hibp_breachedaccount.json")),
        )
        .expect(1)
        .mount(&server)
        .await;

    let hibp = Hibp::with_base_url(
        common::client(),
        base(&server),
        SecretString::from("fake-test-key".to_owned()),
    );
    let breaches = hibp.breaches_for_email(&email()).await.unwrap();
    assert_eq!(breaches.len(), 2);
    assert!(breaches.iter().all(|b| b.source == ProviderId::HIBP));
}

#[tokio::test]
async fn hibp_maps_status_codes() {
    let server = MockServer::start().await;
    Mock::given(path(format!("/breachedaccount/{}", common::EMAIL)))
        .respond_with(ResponseTemplate::new(404))
        .up_to_n_times(1)
        .with_priority(1)
        .mount(&server)
        .await;
    Mock::given(path(format!("/breachedaccount/{}", common::EMAIL)))
        .respond_with(ResponseTemplate::new(401))
        .mount(&server)
        .await;

    let hibp = Hibp::with_base_url(
        common::client(),
        base(&server),
        SecretString::from("bad".to_owned()),
    );
    assert!(hibp.breaches_for_email(&email()).await.unwrap().is_empty());
    assert_eq!(
        hibp.breaches_for_email(&email()).await.unwrap_err(),
        ProviderError::Unauthorized
    );
    // The key never shows up in Debug output.
    assert!(!format!("{hibp:?}").contains("bad\""));
}
