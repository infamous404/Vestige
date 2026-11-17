//! Username check against a local mock server (never real sites). Fake usernames only.

#![allow(clippy::unwrap_used, clippy::expect_used)]

mod common;

use std::sync::Arc;
use std::time::Duration;

use sha2::{Digest, Sha256};
use vestige_core::profile::{CheckStop, SiteStatus, UncertainReason};
use vestige_providers::http::{Egress, HttpConfig, PoliteClient};
use vestige_providers::profiles::{
    CheckControl, SiteList, SitePolicy, UsernameInput, check_usernames, http_config,
};
use vestige_providers::rate_limit::RateRule;
use wiremock::matchers::{header, header_regex, method, path};
use wiremock::{Mock, MockServer, Request, ResponseTemplate};

const USER: &str = "sample_user";

fn user() -> UsernameInput {
    UsernameInput {
        username: USER.into(),
        user_ref: "ref-sample".into(),
    }
}

/// The production username-check settings, pointed at a plain-HTTP mock server.
fn client() -> Arc<PoliteClient> {
    common::client_with(
        HttpConfig {
            https_only: false,
            default_rate_rule: RateRule::UNLIMITED,
            timeout: Duration::from_secs(2),
            egress: Egress::hosts(["127.0.0.1"]),
            ..http_config(&SiteList::bundled().unwrap())
        },
        false,
    )
}

/// A WhatsMyName-format entry served by the mock server.
fn entry(server: &MockServer, name: &str, cat: &str, path: &str) -> serde_json::Value {
    serde_json::json!({
        "name": name,
        "uri_check": format!("{}{path}{{account}}", server.uri()),
        "e_code": 200,
        "e_string": "class=\"profile\"",
        "m_string": "No such user",
        "m_code": 404,
        "known": ["someone"],
        "cat": cat
    })
}

fn list(entries: Vec<serde_json::Value>) -> SiteList {
    let json =
        serde_json::json!({ "license": [], "authors": [], "categories": [], "sites": entries });
    SiteList::parse(
        &json.to_string(),
        "WhatsMyName test",
        SitePolicy { https_only: false },
    )
    .unwrap()
}

async fn mount(server: &MockServer, p: &str, status: u16, body: &str) {
    Mock::given(method("GET"))
        .and(path(p))
        .respond_with(ResponseTemplate::new(status).set_body_string(body))
        .mount(server)
        .await;
}

#[tokio::test]
async fn classifies_found_not_found_and_uncertain() {
    let server = MockServer::start().await;
    let u = format!("/{USER}");
    mount(
        &server,
        &format!("/found{u}"),
        200,
        "<div class=\"profile\">",
    )
    .await;
    mount(&server, &format!("/missing{u}"), 404, "No such user").await;
    mount(&server, &format!("/blocked{u}"), 403, "Forbidden").await;
    mount(&server, &format!("/limited{u}"), 429, "").await;
    mount(&server, &format!("/broken{u}"), 500, "oops").await;
    mount(
        &server,
        &format!("/changed{u}"),
        200,
        "<html>new layout</html>",
    )
    .await;
    mount(
        &server,
        &format!("/dating{u}"),
        200,
        "<div class=\"profile\">",
    )
    .await;
    let sites = list(vec![
        entry(&server, "FoundSite", "social", "/found/"),
        entry(&server, "MissingSite", "social", "/missing/"),
        entry(&server, "BlockedSite", "social", "/blocked/"),
        entry(&server, "LimitedSite", "social", "/limited/"),
        entry(&server, "BrokenSite", "social", "/broken/"),
        entry(&server, "ChangedSite", "social", "/changed/"),
        entry(&server, "ExampleDating", "dating", "/dating/"),
    ]);

    let control = CheckControl::new();
    let scan = check_usernames(&client(), &sites, &[user()], &control, 42).await;

    let status = |name: &str| scan.hits.iter().find(|h| h.site == name).map(|h| h.status);
    assert_eq!(status("FoundSite"), Some(SiteStatus::Found));
    assert_eq!(status("ExampleDating"), Some(SiteStatus::Found));
    assert_eq!(
        status("MissingSite"),
        None,
        "not-found sites are only counted"
    );
    let uncertain = |reason| Some(SiteStatus::Uncertain { reason });
    assert_eq!(status("BlockedSite"), uncertain(UncertainReason::Blocked));
    assert_eq!(
        status("LimitedSite"),
        uncertain(UncertainReason::RateLimited)
    );
    assert_eq!(
        status("BrokenSite"),
        uncertain(UncertainReason::Unreachable)
    );
    assert_eq!(
        status("ChangedSite"),
        uncertain(UncertainReason::Unexpected)
    );

    let tally = &scan.usernames[0];
    assert_eq!((tally.found, tally.not_found, tally.uncertain), (2, 1, 4));
    assert_eq!((scan.planned, scan.checked, scan.stopped), (7, 7, None));
    assert!(scan.complete());
    assert_eq!(scan.hits[0].site, "ExampleDating", "sensitive found first");
    assert!(scan.hits[0].sensitive);
    assert_eq!(scan.exposures().len(), 2, "only confirmed profiles count");

    // Masked username everywhere except the profile URL the user needs to verify.
    assert!(scan.hits.iter().all(|h| h.username == "s•••"));
    assert!(scan.hits[0].url.ends_with("/dating/sample_user"));
    let progress = control.progress();
    assert_eq!(
        (
            progress.planned,
            progress.done,
            progress.found,
            progress.uncertain
        ),
        (7, 7, 2, 4)
    );
}

#[tokio::test]
async fn honest_user_agent_and_only_allowed_headers() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path(format!("/u/{USER}")))
        .and(header_regex("user-agent", r"^Vestige/\d+\.\d+\.\d+ "))
        .and(header("accept", "application/json"))
        .respond_with(ResponseTemplate::new(200).set_body_string("class=\"profile\""))
        .expect(1)
        .mount(&server)
        .await;
    let mut e = entry(&server, "ApiSite", "coding", "/u/");
    // The dataset asks for a browser user-agent: it is ignored, never spoofed.
    e["headers"] = serde_json::json!({
        "User-Agent": "Mozilla/5.0 (Windows NT 10.0; Win64; x64) Chrome/140",
        "Accept": "application/json"
    });
    let sites = list(vec![e]);
    let scan = check_usernames(&client(), &sites, &[user()], &CheckControl::new(), 0).await;
    assert_eq!(scan.found().count(), 1);
}

#[tokio::test]
async fn usernames_are_percent_encoded_in_requests() {
    let server = MockServer::start().await;
    mount(&server, "/u/a%2Fb%3Fc", 404, "No such user").await;
    let sites = list(vec![entry(&server, "Site", "social", "/u/")]);
    let odd = UsernameInput {
        username: "a/b?c".into(),
        user_ref: "r".into(),
    };
    let scan = check_usernames(&client(), &sites, &[odd], &CheckControl::new(), 0).await;
    assert_eq!(scan.usernames[0].not_found, 1, "{:?}", scan.hits);
    let requests: Vec<Request> = server.received_requests().await.unwrap();
    assert_eq!(requests[0].url.path(), "/u/a%2Fb%3Fc");
}

#[tokio::test]
async fn post_cookie_http_and_challenge_entries_are_skipped() {
    let server = MockServer::start().await;
    let ok = entry(&server, "Ok", "social", "/ok/");
    let mut post = entry(&server, "Post", "social", "/post/");
    post["post_body"] = "{\"username\":\"{account}\"}".into();
    post["headers"] = serde_json::json!({ "Content-Type": "application/json" });
    let mut cookie = entry(&server, "Cookie", "social", "/cookie/");
    cookie["headers"] = serde_json::json!({ "Cookie": "session=abc" });
    let mut broken = entry(&server, "Broken", "social", "/broken/");
    broken["valid"] = false.into();
    let mut captcha = entry(&server, "Captcha", "social", "/captcha/");
    captcha["protection"] = serde_json::json!(["captcha"]);
    let mut cloudflare = entry(&server, "Cloudflare", "social", "/cf/");
    cloudflare["protection"] = serde_json::json!(["cloudflare"]);
    let json = serde_json::json!({ "sites": [ok, post, cookie, broken, captcha, cloudflare,
        { "name": "Plain", "uri_check": "http://plain.example.com/{account}", "e_code": 200,
          "e_string": "x", "m_string": "y", "m_code": 404, "known": [], "cat": "misc" }] });

    let production = SiteList::parse(&json.to_string(), "t", SitePolicy::PRODUCTION).unwrap();
    let names: Vec<&str> = production.sites.iter().map(|s| s.name.as_str()).collect();
    assert!(names.is_empty(), "the mock server is plain HTTP: {names:?}");
    let s = production.skipped;
    assert_eq!(
        (s.post, s.headers, s.broken, s.challenge, s.http),
        (1, 1, 1, 0, 4),
        "with https_only, the http check comes before the challenge check"
    );

    let test = SiteList::parse(&json.to_string(), "t", SitePolicy { https_only: false }).unwrap();
    let names: Vec<&str> = test.sites.iter().map(|s| s.name.as_str()).collect();
    assert_eq!(names, vec!["Ok", "Cloudflare", "Plain"]);
    assert_eq!(test.skipped.challenge, 1);
}

#[tokio::test]
async fn cancel_stops_quickly_and_marks_the_check_incomplete() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .respond_with(
            ResponseTemplate::new(404)
                .set_body_string("No such user")
                .set_delay(Duration::from_millis(300)),
        )
        .mount(&server)
        .await;
    let entries: Vec<_> = (0..40)
        .map(|i| {
            entry(
                &server,
                &format!("Site{i:02}"),
                "social",
                &format!("/s{i}/"),
            )
        })
        .collect();
    let sites = list(entries);
    let control = Arc::new(CheckControl::new());
    let canceller = {
        let control = control.clone();
        tokio::spawn(async move {
            tokio::time::sleep(Duration::from_millis(450)).await;
            control.cancel();
        })
    };
    let started = std::time::Instant::now();
    let scan = check_usernames(&client(), &sites, &[user()], &control, 0).await;
    canceller.await.unwrap();

    assert!(started.elapsed() < Duration::from_secs(2), "stops at once");
    assert_eq!(scan.stopped, Some(CheckStop::Cancelled));
    assert!(!scan.complete());
    assert!(
        scan.checked < scan.planned,
        "{} of {}",
        scan.checked,
        scan.planned
    );
    let sent = server.received_requests().await.unwrap().len();
    assert!(sent <= 12, "no new requests after Cancel (sent {sent})");
}

#[tokio::test]
async fn offline_mode_sends_nothing() {
    let server = MockServer::start().await;
    let sites = list(vec![entry(&server, "Site", "social", "/u/")]);
    let offline_client = common::client_with(
        HttpConfig {
            https_only: false,
            egress: Egress::hosts(["127.0.0.1"]),
            ..http_config(&sites)
        },
        true,
    );
    let scan = check_usernames(&offline_client, &sites, &[user()], &CheckControl::new(), 0).await;
    assert_eq!(scan.stopped, Some(CheckStop::Offline));
    assert_eq!(scan.checked, 0);
    assert!(server.received_requests().await.unwrap().is_empty());
}

#[test]
fn bundled_dataset_is_unmodified_and_filtered() {
    let digest = hex::encode(Sha256::digest(vestige_wmn_data::WMN_DATA_JSON.as_bytes()));
    assert_eq!(
        digest,
        vestige_wmn_data::WMN_DATA_SHA256,
        "wmn-data.json must stay byte-for-byte as published"
    );

    let list = SiteList::bundled().unwrap();
    let s = list.skipped;
    let total = u32::try_from(list.sites.len()).unwrap() + s.total();
    assert_eq!(
        total, 691,
        "every entry is either used or skipped for a reason"
    );
    assert_eq!(
        (s.broken, s.post, s.headers, s.http, s.challenge),
        (1, 23, 4, 6, 4),
        "skipped entries: broken, POST, extra headers, plain HTTP, challenge walls"
    );
    assert_eq!(list.sites.len(), 653);
    assert_eq!(
        s.username_in_host, 0,
        "the whole list leaves none of them out"
    );
    assert_eq!(list.dataset, "WhatsMyName 2026-11-09");
    for site in &list.sites {
        assert!(!site.name.is_empty());
    }
    let by_cat = list.count_by_category();
    assert!(by_cat.contains_key("dating") && by_cat.contains_key("xx NSFW xx"));
}

/// The default list leaves out every site that puts the username in the host name: for those,
/// the DNS resolver and the network would see the username. The default allowlist cannot reach
/// such a host at all.
#[test]
fn the_default_list_has_no_username_in_host_site() {
    let all = SiteList::bundled().unwrap();
    let default = all.without_username_in_host();
    assert_eq!(
        all.sites.iter().filter(|s| s.username_in_host()).count(),
        21
    );
    assert_eq!(default.skipped.username_in_host, 21);
    assert_eq!(default.sites.len(), 632);
    assert!(default.sites.iter().all(|s| !s.username_in_host()));
    assert_eq!(default.skipped.total(), all.skipped.total());
    assert_eq!(default.dataset, all.dataset);

    let (_, default_parents) = default.egress().entries();
    assert!(
        default_parents.is_empty(),
        "no `<anything>.example.com` rule in the default allowlist: {default_parents:?}"
    );
    let (_, all_parents) = all.egress().entries();
    assert!(!all_parents.is_empty());
    for parent in &all_parents {
        let host = format!("zzsampleuser.{parent}");
        assert!(all.egress().allows(&host));
        assert!(!default.egress().allows(&host), "{host}");
    }
}
