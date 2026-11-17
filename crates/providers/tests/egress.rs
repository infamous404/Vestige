//! Outbound allowlist: Vestige's clients can only reach the hosts they are built for, and a
//! refused request never leaves the machine. Local mock server only.

#![allow(clippy::unwrap_used, clippy::expect_used)]

mod common;

use reqwest::header::HeaderMap;
use url::Url;
use vestige_core::ledger::Purpose;
use vestige_providers::ProviderError;
use vestige_providers::http::{Egress, HIBP_API_HOST, HttpConfig, LOOKUP_HOSTS};
use vestige_providers::profiles::{SiteList, http_config};
use wiremock::matchers::any;
use wiremock::{Mock, MockServer, ResponseTemplate};

#[test]
fn lookup_client_allows_exactly_the_lookup_apis() {
    assert_eq!(
        LOOKUP_HOSTS,
        ["api.xposedornot.com", "api.pwnedpasswords.com"],
        "changing this list needs the owner's approval (CLAUDE.md, privacy rule)"
    );
    let egress = HttpConfig::default().egress;
    assert_eq!(egress, Egress::lookups());
    for host in LOOKUP_HOSTS {
        assert!(egress.allows(host), "{host}");
    }
    for refused in [
        HIBP_API_HOST,     // optional, only with the user's own key
        "xposedornot.com", // attribution link, never contacted
        "evil.api.xposedornot.com",
        "api.xposedornot.com.evil.test",
        "www.wattpad.com", // a username-check site
        "example.com",
    ] {
        assert!(!egress.allows(refused), "{refused} must be refused");
    }
    assert!(egress.with_hibp().allows(HIBP_API_HOST));
}

#[tokio::test]
async fn refused_requests_never_leave_the_machine() {
    let server = MockServer::start().await;
    Mock::given(any())
        .respond_with(ResponseTemplate::new(200))
        .mount(&server)
        .await;
    // The production allowlist, pointed at the local server: 127.0.0.1 is not on it.
    let client = common::client_with(
        HttpConfig {
            egress: Egress::lookups(),
            ..common::test_config()
        },
        false,
    );
    let url = Url::parse(&format!("{}/anything", server.uri())).unwrap();
    let err = client
        .get(Purpose::BreachLookup, url, HeaderMap::new())
        .await
        .unwrap_err();
    assert!(matches!(err, ProviderError::HostNotAllowed), "{err:?}");
    assert!(!err.to_string().contains("127.0.0.1"), "no host in errors");
    assert!(
        server.received_requests().await.unwrap().is_empty(),
        "nothing was sent"
    );
}

#[test]
fn username_check_client_reaches_only_dataset_sites() {
    let sites = SiteList::bundled().unwrap();
    let egress = http_config(&sites).egress;
    let lookups = Egress::lookups();
    for host in LOOKUP_HOSTS {
        assert!(
            !egress.allows(host),
            "the username client cannot reach {host}"
        );
    }
    assert!(!egress.allows(HIBP_API_HOST));
    assert!(!egress.allows("example.com"));

    let (exact, parents) = egress.entries();
    assert!(
        exact.len() > 500,
        "one entry per site host ({})",
        exact.len()
    );
    assert!(!parents.is_empty(), "username-in-subdomain sites");
    for host in &exact {
        assert!(
            !lookups.allows(host),
            "the lookup client cannot reach a site: {host}"
        );
    }
    let parent = &parents[0];
    assert!(egress.allows(&format!("sample-user.{parent}")));
    assert!(!egress.allows(parent), "one label is required");
    assert!(
        !egress.allows(&format!("a.b.{parent}")),
        "exactly one label"
    );
}

#[test]
fn log_labels_never_contain_a_username() {
    let egress = Egress::hosts(["www.example.com"]).with_subdomains_of("blogs.example.com");
    assert_eq!(egress.log_label("www.example.com"), "www.example.com");
    assert_eq!(
        egress.log_label("zzsampleuser.blogs.example.com"),
        "*.blogs.example.com"
    );
    assert!(
        !egress
            .log_label("zzsampleuser.other.test")
            .contains("zzsampleuser")
    );
}
