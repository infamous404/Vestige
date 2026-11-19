//! Logs of a username check never contain the username, even for sites that put it in the host
//! name. Every log line (all levels) is captured and searched. Local mock server, fake data.
//!
//! The `<user>.localhost` names resolve to the mock server through the client's test resolver
//! (`HttpConfig::loopback_names`), never through the operating system: Windows runners and an
//! offline network namespace do not resolve `*.localhost`, which once made this test fail
//! before it reached its privacy checks.

#![allow(clippy::unwrap_used, clippy::expect_used)]

mod common;

use std::io::Write;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use tracing::Level;
use tracing_subscriber::filter::Targets;
use tracing_subscriber::fmt::MakeWriter;
use tracing_subscriber::layer::SubscriberExt;
use vestige_providers::http::{Egress, HttpConfig};
use vestige_providers::profiles::{
    CheckControl, SiteList, SitePolicy, UsernameInput, check_usernames, http_config,
};
use vestige_providers::rate_limit::RateRule;
use wiremock::matchers::any;
use wiremock::{Mock, MockServer, ResponseTemplate};

/// A fake username that is also a valid host label.
const USER: &str = "zzsampleuser";

#[derive(Clone, Default)]
struct Capture(Arc<Mutex<Vec<u8>>>);

impl Write for Capture {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(buf);
        Ok(buf.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

impl<'a> MakeWriter<'a> for Capture {
    type Writer = Capture;
    fn make_writer(&'a self) -> Self::Writer {
        self.clone()
    }
}

#[tokio::test]
async fn username_never_appears_in_logs() {
    let server = MockServer::start().await;
    Mock::given(any())
        .respond_with(ResponseTemplate::new(200).set_body_string("class=\"profile\""))
        .mount(&server)
        .await;
    let port = server.address().port();
    let site = |name: &str, uri: String| {
        serde_json::json!({
            "name": name, "uri_check": uri, "e_code": 200, "e_string": "class=\"profile\"",
            "m_string": "No such user", "m_code": 404, "known": ["someone"], "cat": "social"
        })
    };
    let json = serde_json::json!({ "license": [], "authors": [], "categories": [], "sites": [
        // Username in the path, and username in the host name (`<user>.localhost`).
        site("PathSite", format!("http://127.0.0.1:{port}/u/{{account}}")),
        site("HostSite", format!("http://{{account}}.localhost:{port}/")),
        // A host nothing listens on: the error path is logged too.
        site("DeadSite", "http://{account}.localhost:9/".to_owned()),
    ]});
    let sites = SiteList::parse(
        &json.to_string(),
        "WhatsMyName test",
        SitePolicy { https_only: false },
    )
    .unwrap();
    let client = common::client_with(
        HttpConfig {
            https_only: false,
            default_rate_rule: RateRule::UNLIMITED,
            timeout: Duration::from_secs(3),
            egress: Egress::hosts(["127.0.0.1"]).with_subdomains_of("localhost"),
            loopback_names: vec!["*.localhost".into()],
            ..http_config(&sites)
        },
        false,
    );

    let capture = Capture::default();
    // The app's own filter (app/src-tauri/src/lib.rs): Vestige's crates at the chosen level
    // (here the most verbose), every other crate at WARN. Third-party HTTP crates log full host
    // names at DEBUG and TRACE, which is why the app never enables those levels for them.
    let subscriber = tracing_subscriber::registry()
        .with(
            tracing_subscriber::fmt::layer()
                .with_ansi(false)
                .with_writer(capture.clone()),
        )
        .with(
            Targets::new()
                .with_target("vestige_app", Level::TRACE)
                .with_target("vestige_storage", Level::TRACE)
                .with_target("vestige_providers", Level::TRACE)
                .with_default(Level::WARN),
        );
    let guard = tracing::subscriber::set_default(subscriber);
    let users = [UsernameInput {
        username: USER.into(),
        user_ref: "ref-sample".into(),
    }];
    let scan = check_usernames(&client, &sites, &users, &CheckControl::new(), 1_794_000_000).await;
    drop(guard);

    let logs = String::from_utf8(capture.0.lock().unwrap().clone()).unwrap();
    // The privacy checks come first, so a leak is always reported, whatever else fails.
    assert!(
        !logs.contains(USER),
        "the username must never appear in a log line:\n{logs}"
    );
    // The stored result and its Debug output mask it too.
    assert!(!format!("{:?}", scan.usernames).contains(USER));
    // Then proof that every path was really taken, so the checks above were not vacuous.
    assert_eq!(scan.planned, 3, "all three sites were checked");
    let tally = &scan.usernames[0];
    assert_eq!(
        (tally.found, tally.uncertain),
        (2, 1),
        "PathSite and HostSite answered, DeadSite failed: {tally:?}"
    );
    assert!(logs.contains("site checked"), "logs were captured:\n{logs}");
    assert!(
        logs.contains("host=*.localhost"),
        "the host-name site was logged with a masked host:\n{logs}"
    );
    assert!(
        logs.contains("site=DeadSite user=z•••"),
        "the error path was logged, with the username masked:\n{logs}"
    );
}
