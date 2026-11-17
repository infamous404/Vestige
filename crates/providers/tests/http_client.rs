//! PoliteClient behaviour against a local mock server.

#![allow(clippy::unwrap_used, clippy::expect_used)] // Test code: panics are failures.

mod common;

use std::time::{Duration, Instant};
use vestige_core::ledger::Purpose;

use reqwest::header::HeaderMap;
use url::Url;
use vestige_providers::ProviderError;
use vestige_providers::http::{Egress, HttpConfig, OfflineSwitch, PoliteClient};
use wiremock::matchers::{header_regex, method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

fn url(server: &MockServer, p: &str) -> Url {
    Url::parse(&format!("{}{p}", server.uri())).unwrap()
}

#[tokio::test]
async fn sends_honest_user_agent() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(header_regex("user-agent", r"^Vestige/\d+\.\d+\.\d+ "))
        .respond_with(ResponseTemplate::new(200).set_body_string("ok"))
        .expect(1)
        .mount(&server)
        .await;

    let resp = common::client()
        .get(Purpose::BreachLookup, url(&server, "/"), HeaderMap::new())
        .await
        .unwrap();
    assert_eq!((resp.status, resp.body.as_str()), (200, "ok"));
}

#[tokio::test]
async fn retries_server_errors_then_succeeds() {
    let server = MockServer::start().await;
    Mock::given(path("/flaky"))
        .respond_with(ResponseTemplate::new(503))
        .up_to_n_times(2)
        .with_priority(1)
        .expect(2)
        .mount(&server)
        .await;
    Mock::given(path("/flaky"))
        .respond_with(ResponseTemplate::new(200).set_body_string("finally"))
        .expect(1)
        .mount(&server)
        .await;

    let resp = common::client()
        .get(
            Purpose::BreachLookup,
            url(&server, "/flaky"),
            HeaderMap::new(),
        )
        .await
        .unwrap();
    assert_eq!(resp.body, "finally");
}

#[tokio::test]
async fn gives_up_after_max_retries() {
    let server = MockServer::start().await;
    Mock::given(path("/down"))
        .respond_with(ResponseTemplate::new(503))
        .expect(3) // 1 attempt + 2 retries
        .mount(&server)
        .await;

    let err = common::client()
        .get(
            Purpose::BreachLookup,
            url(&server, "/down"),
            HeaderMap::new(),
        )
        .await
        .unwrap_err();
    assert_eq!(err, ProviderError::Http { status: 503 });
}

#[tokio::test]
async fn rate_limit_without_retry_after_fails_fast() {
    let server = MockServer::start().await;
    Mock::given(path("/limited"))
        .respond_with(ResponseTemplate::new(429))
        .expect(1)
        .mount(&server)
        .await;

    let err = common::client()
        .get(
            Purpose::BreachLookup,
            url(&server, "/limited"),
            HeaderMap::new(),
        )
        .await
        .unwrap_err();
    assert_eq!(err, ProviderError::RateLimited { retry_after: None });
}

#[tokio::test]
async fn rate_limit_with_long_retry_after_is_not_retried() {
    let server = MockServer::start().await;
    Mock::given(path("/limited"))
        .respond_with(ResponseTemplate::new(429).insert_header("retry-after", "3600"))
        .expect(1)
        .mount(&server)
        .await;

    let err = common::client()
        .get(
            Purpose::BreachLookup,
            url(&server, "/limited"),
            HeaderMap::new(),
        )
        .await
        .unwrap_err();
    assert_eq!(
        err,
        ProviderError::RateLimited {
            retry_after: Some(Duration::from_secs(3600))
        }
    );
}

#[tokio::test]
async fn honours_short_retry_after() {
    let server = MockServer::start().await;
    Mock::given(path("/limited"))
        .respond_with(ResponseTemplate::new(429).insert_header("retry-after", "1"))
        .up_to_n_times(1)
        .with_priority(1)
        .mount(&server)
        .await;
    Mock::given(path("/limited"))
        .respond_with(ResponseTemplate::new(200))
        .expect(1)
        .mount(&server)
        .await;

    let start = Instant::now();
    let resp = common::client()
        .get(
            Purpose::BreachLookup,
            url(&server, "/limited"),
            HeaderMap::new(),
        )
        .await
        .unwrap();
    assert_eq!(resp.status, 200);
    assert!(start.elapsed() >= Duration::from_secs(1));
}

#[tokio::test]
async fn offline_mode_sends_nothing() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .respond_with(ResponseTemplate::new(200))
        .expect(0)
        .mount(&server)
        .await;

    let client = common::client_with(common::test_config(), true);
    let err = client
        .get(Purpose::BreachLookup, url(&server, "/"), HeaderMap::new())
        .await
        .unwrap_err();
    assert_eq!(err, ProviderError::Offline);

    // The switch is live: turning it off allows requests again.
    client.offline_switch().set(false);
    server.reset().await;
    Mock::given(method("GET"))
        .respond_with(ResponseTemplate::new(200))
        .expect(1)
        .mount(&server)
        .await;
    client
        .get(Purpose::BreachLookup, url(&server, "/"), HeaderMap::new())
        .await
        .unwrap();
}

#[tokio::test]
async fn rejects_oversized_bodies() {
    let server = MockServer::start().await;
    Mock::given(path("/big"))
        .respond_with(ResponseTemplate::new(200).set_body_string("x".repeat(2048)))
        .mount(&server)
        .await;

    let config = HttpConfig {
        max_body_bytes: 1024,
        ..common::test_config()
    };
    let err = common::client_with(config, false)
        .get(
            Purpose::BreachLookup,
            url(&server, "/big"),
            HeaderMap::new(),
        )
        .await
        .unwrap_err();
    assert_eq!(err, ProviderError::ResponseTooLarge);
}

#[tokio::test]
async fn does_not_follow_redirects() {
    let server = MockServer::start().await;
    Mock::given(path("/moved"))
        .respond_with(ResponseTemplate::new(302).insert_header("location", "/elsewhere"))
        .mount(&server)
        .await;
    Mock::given(path("/elsewhere"))
        .respond_with(ResponseTemplate::new(200))
        .expect(0)
        .mount(&server)
        .await;

    let resp = common::client()
        .get(
            Purpose::BreachLookup,
            url(&server, "/moved"),
            HeaderMap::new(),
        )
        .await
        .unwrap();
    assert_eq!(resp.status, 302);
}

#[tokio::test]
async fn production_config_refuses_plain_http() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .respond_with(ResponseTemplate::new(200))
        .expect(0)
        .mount(&server)
        .await;

    let client = PoliteClient::new(
        HttpConfig {
            max_retries: 0,
            // Allow the local server so this test checks the HTTPS-only rule, not the allowlist.
            egress: Egress::hosts(["127.0.0.1"]),
            ..HttpConfig::default()
        },
        OfflineSwitch::default(),
    )
    .unwrap();
    let err = client
        .get(Purpose::BreachLookup, url(&server, "/"), HeaderMap::new())
        .await
        .unwrap_err();
    assert!(matches!(err, ProviderError::Network(_)), "{err:?}");
}

#[tokio::test]
async fn network_errors_never_contain_the_url() {
    // Bind then drop a listener to get a local port nothing listens on.
    let port = std::net::TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap()
        .port();
    let target = Url::parse(&format!(
        "http://127.0.0.1:{port}/v1/breach-analytics?email={}",
        common::EMAIL
    ))
    .unwrap();

    let config = HttpConfig {
        max_retries: 0,
        ..common::test_config()
    };
    let err = common::client_with(config, false)
        .get(Purpose::BreachLookup, target, HeaderMap::new())
        .await
        .unwrap_err();
    let shown = format!("{err} {err:?}");
    assert!(matches!(err, ProviderError::Network(_)), "{err:?}");
    assert!(!shown.contains("jane"), "error leaked the email: {shown}");
    assert!(
        !shown.contains("breach-analytics"),
        "error leaked the URL: {shown}"
    );
}

/// What a server learns from the request itself, beyond the URL and the IP address: only the
/// honest user agent. No cookie, referrer, language, client hints or any other header that
/// could single out a person or a machine.
#[tokio::test]
async fn requests_carry_no_identifying_headers() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .respond_with(
            ResponseTemplate::new(200)
                // A server that tries to set a cookie must not get it back.
                .insert_header("set-cookie", "track=abc123; Path=/")
                .set_body_string("ok"),
        )
        .mount(&server)
        .await;

    let client = common::client();
    for _ in 0..2 {
        client
            .get(
                Purpose::BreachLookup,
                url(&server, "/v1/thing"),
                HeaderMap::new(),
            )
            .await
            .unwrap();
    }

    let requests = server.received_requests().await.unwrap();
    assert_eq!(requests.len(), 2);
    for request in requests {
        let mut names: Vec<String> = request
            .headers
            .keys()
            .map(|name| name.as_str().to_ascii_lowercase())
            .collect();
        names.sort();
        assert_eq!(
            names,
            ["accept", "host", "user-agent"],
            "unexpected headers"
        );
        assert_eq!(request.headers["accept"], "*/*");
        let agent = request.headers["user-agent"].to_str().unwrap();
        assert_eq!(
            agent,
            format!(
                "Vestige/{} (open-source privacy self-check)",
                env!("CARGO_PKG_VERSION")
            )
        );
    }
}

/// Every request sent is recorded in the ledger (retries included), with the host, the purpose
/// and sizes, and never the path or the query (which hold the personal data). Requests that
/// never left (offline mode, a host off the allowlist) are not recorded.
#[tokio::test]
async fn the_ledger_records_what_was_sent_and_nothing_personal() {
    use std::sync::Arc;
    use vestige_providers::ledger::Ledger;

    let server = MockServer::start().await;
    Mock::given(path("/v1/breach-analytics"))
        .respond_with(ResponseTemplate::new(503))
        .up_to_n_times(1)
        .with_priority(1)
        .mount(&server)
        .await;
    Mock::given(path("/v1/breach-analytics"))
        .respond_with(ResponseTemplate::new(200).set_body_string("0123456789"))
        .mount(&server)
        .await;

    let ledger = Arc::new(Ledger::default());
    let offline = OfflineSwitch::new(false);
    let client = PoliteClient::new(common::test_config(), offline.clone())
        .unwrap()
        .with_ledger(ledger.clone());
    let mut target = url(&server, "/v1/breach-analytics");
    target.query_pairs_mut().append_pair("email", common::EMAIL);
    client
        .get(Purpose::BreachLookup, target.clone(), HeaderMap::new())
        .await
        .unwrap();

    let (entries, dropped) = ledger.snapshot();
    assert_eq!(dropped, 0);
    assert_eq!(entries.len(), 2, "the failed attempt and the retry");
    assert_eq!(entries[0].status, Some(503));
    assert_eq!(entries[1].status, Some(200));
    assert_eq!(entries[1].bytes_received, 10);
    for entry in &entries {
        assert_eq!(entry.host, "127.0.0.1");
        assert_eq!(entry.purpose, Purpose::BreachLookup);
        assert!(entry.at > 1_700_000_000);
        // Request line + three headers: more than the address alone, well under a kilobyte.
        assert!(
            entry.bytes_sent > 100 && entry.bytes_sent < 600,
            "{}",
            entry.bytes_sent
        );
        let text = format!("{entry:?}");
        for personal in ["jane", "doe", "example.com", "breach-analytics", "email="] {
            assert!(
                !text.contains(personal),
                "`{personal}` in the ledger: {text}"
            );
        }
    }

    // Not sent, so not recorded: offline mode, and a host off the allowlist.
    offline.set(true);
    assert!(
        client
            .get(Purpose::BreachLookup, target, HeaderMap::new())
            .await
            .is_err()
    );
    offline.set(false);
    let elsewhere = Url::parse("http://not-allowed.example.com/").unwrap();
    assert!(
        client
            .get(Purpose::BreachLookup, elsewhere, HeaderMap::new())
            .await
            .is_err()
    );
    assert_eq!(ledger.snapshot().0.len(), 2);

    // No answer at all is recorded as sent, without a status.
    let dead = Url::parse("http://127.0.0.1:9/").unwrap();
    let quick = PoliteClient::new(
        HttpConfig {
            max_retries: 0,
            ..common::test_config()
        },
        OfflineSwitch::new(false),
    )
    .unwrap()
    .with_ledger(ledger.clone());
    assert!(
        quick
            .get(Purpose::PasswordCheck, dead, HeaderMap::new())
            .await
            .is_err()
    );
    let (entries, _) = ledger.snapshot();
    assert_eq!(entries.len(), 3);
    assert_eq!((entries[2].status, entries[2].bytes_received), (None, 0));
    assert_eq!(entries[2].purpose, Purpose::PasswordCheck);
}
