//! The whole app flow, end to end, through the real commands: first run, scan, username check,
//! action plan, history, PDF export, offline mode, provider down, rate limit, removing an
//! address, "Delete all my data".
//!
//! Rules of these tests (the same as for every measurement and demo):
//! - a **throwaway data folder** (a temporary folder, keys in memory, never the OS keychain);
//! - **no real network**: the lookup services and the "websites" are one local mock server;
//! - **fake data only** (`example.com` addresses, an obviously fake username).
//!
//! The commands run against Tauri's mock runtime: no window and no WebView2 are created.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use tauri::Manager;
use tauri::test::MockRuntime;
use vestige_core::plan::StepKind;
use vestige_core::profile::SiteStatus;
use vestige_core::scan::{LookupProblem, PasswordOutcome, ScanResult};
use vestige_core::scoring::Points;
use vestige_ipc::{
    AcceptConsent, CONSENT_VERSION, DeleteAll, EmailPayload, EmailRef, ExportPdf, HistoryDelete,
    IpcError, ScanRequest, SetFlag, StepResolved, UsernamePayload,
};
use vestige_providers::http::{Egress, HttpConfig};
use vestige_providers::profiles::{self, SiteList, SitePolicy};
use vestige_providers::rate_limit::RateRule;
use wiremock::matchers::{method, path, path_regex};
use wiremock::{Mock, MockServer, ResponseTemplate};

use crate::clipboard::FakeClipboard;
use crate::commands as cmd;
use crate::commands_data as data;
use crate::datadir::{DataLocation, DataMode};
use crate::state::{AppState, Wiring};

/// Fake people. Never real addresses.
const EMAIL: &str = "jane.doe@example.com";
const EMAIL_2: &str = "john.roe@example.org";
/// A fake username.
const USER: &str = "zzsampleuser";
/// The fixture is the real range answer for this (famously leaked) password.
const PASSWORD: &str = "password";

const XON_FOUND: &str =
    include_str!("../../../crates/providers/tests/fixtures/xon_analytics_found.json");
const PWNED_RANGE: &str =
    include_str!("../../../crates/providers/tests/fixtures/pwned_range_5BAA6.txt");

struct Flow {
    tmp: tempfile::TempDir,
    opened: Arc<std::sync::Mutex<Vec<String>>>,
    /// How many times this computer was read (connection table or Wi-Fi state).
    computer_reads: Arc<std::sync::atomic::AtomicUsize>,
    /// Packet capture runs (expert mode): [started, running now].
    capture_runs: Arc<[std::sync::atomic::AtomicUsize; 2]>,
    clipboard: Arc<FakeClipboard>,
    server: MockServer,
    app: tauri::App<MockRuntime>,
}

impl Flow {
    /// A fresh app in a throwaway folder, wired to a local mock server that answers like the
    /// lookup services on a good day.
    async fn start() -> Self {
        let server = MockServer::start().await;
        let flow = Self::with_server(server, tempfile::tempdir().unwrap());
        flow.services_up().await;
        flow
    }

    fn with_server(server: MockServer, tmp: tempfile::TempDir) -> Self {
        let base = tauri::Url::parse(&server.uri()).unwrap();
        let port = server.address().port();
        let site = |name: &str, uri: String, cat: &str| {
            serde_json::json!({
                "name": name, "uri_check": uri, "e_code": 200, "e_string": "class=\"profile\"",
                "m_string": "No such user", "m_code": 404, "known": ["someone"], "cat": cat
            })
        };
        let json = serde_json::json!({ "license": [], "authors": [], "categories": [], "sites": [
            site("FoundSite", format!("http://127.0.0.1:{port}/found/{{account}}"), "social"),
            site("MissingSite", format!("http://127.0.0.1:{port}/missing/{{account}}"), "social"),
            site("BlockedSite", format!("http://127.0.0.1:{port}/blocked/{{account}}"), "social"),
            // The username in the host name: skipped unless the user turns it on.
            site("HostSite", format!("http://{{account}}.localhost:{port}/"), "social"),
        ]});
        let sites = SiteList::parse(
            &json.to_string(),
            "WhatsMyName test",
            SitePolicy { https_only: false },
        )
        .unwrap();
        let local = |config: HttpConfig| HttpConfig {
            https_only: false, // the mock server speaks plain http on 127.0.0.1
            backoff_base: Duration::from_millis(1),
            default_rate_rule: RateRule::UNLIMITED,
            egress: Egress::hosts(["127.0.0.1"]),
            ..config
        };
        // The stand-in for a site list's own allowlist: its egress, over plain local http.
        let profile_config = HttpConfig {
            timeout: Duration::from_secs(3),
            // Like the real list: its own hosts, and `<username>.<parent>` for the opt-in site.
            egress: Egress::hosts(["127.0.0.1"]).with_subdomains_of("localhost"),
            // `<username>.localhost` reaches the mock server through the client's test
            // resolver, never the OS (Windows runners and offline namespaces do not resolve it).
            loopback_names: vec!["*.localhost".into()],
            ..local(profiles::http_config(&sites))
        };
        let clipboard = Arc::new(FakeClipboard::default());
        let opened = Arc::new(std::sync::Mutex::new(Vec::<String>::new()));
        let computer_reads = Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let capture_runs = Arc::new([
            std::sync::atomic::AtomicUsize::new(0),
            std::sync::atomic::AtomicUsize::new(0),
        ]);
        let wiring = Wiring {
            lookup: local(HttpConfig::default()),
            xposedornot: Some(base.clone()),
            pwned_passwords: Some(base),
            sites: Some((sites, profile_config)),
            clipboard: clipboard.clone(),
            clipboard_clear_after: Duration::from_millis(200),
            // Never opens a browser in tests: remembers the links it was given.
            open_link: {
                let opened = opened.clone();
                Arc::new(move |url: &str| {
                    opened.lock().unwrap().push(url.to_owned());
                    Ok(())
                })
            },
            // Never the real Wi-Fi state in tests (each read is counted).
            wifi: {
                let reads = computer_reads.clone();
                Arc::new(move || {
                    reads.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                    vestige_core::connections::WifiStatus::NotWifi
                })
            },
            // Never the real connection table in tests: a made-up snapshot (each read counted).
            connections: {
                let reads = computer_reads.clone();
                Arc::new(move |now| {
                    reads.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                    Ok(vestige_core::connections::demo_snapshot(
                        vestige_core::connections::Os::Windows,
                        now,
                    ))
                })
            },
            // Never the real firewall in tests (each read counted).
            firewall: {
                let reads = computer_reads.clone();
                Arc::new(move || {
                    reads.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                    Some(vestige_core::firewall::demo_report(
                        vestige_core::connections::Os::Linux,
                    ))
                })
            },
            // Never the real system in tests: made-up Linux readings (bytes included), counted
            // like the other reads, every 20 ms, stopping by itself after 1.5 s.
            traffic: {
                let reads = computer_reads.clone();
                crate::commands_traffic::TrafficWiring {
                    source: Arc::new(move || {
                        let reads = reads.clone();
                        let mut tick = 0;
                        Ok(Box::new(move |now| {
                            reads.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                            tick += 1;
                            Ok(vestige_core::traffic::demo_sample(
                                vestige_core::connections::Os::Linux,
                                tick - 1,
                                now,
                            ))
                        })
                            as crate::commands_traffic::Reader)
                    }),
                    capture: {
                        let runs = capture_runs.clone();
                        Arc::new(move |stop, tally| fake_capture(&runs, stop, tally))
                    },
                    every: Duration::from_millis(20),
                    limit: Duration::from_millis(1_500),
                }
            },
        };
        let location = DataLocation {
            dir: tmp.path().join("data"),
            mode: DataMode::Throwaway,
        };
        crate::datadir::prepare(&location).unwrap();
        let app = tauri::test::mock_app();
        app.manage(AppState::open_wired(location, wiring));
        Self {
            tmp,
            opened,
            computer_reads,
            capture_runs,
            clipboard,
            server,
            app,
        }
    }

    fn state(&self) -> tauri::State<'_, AppState> {
        self.app.state::<AppState>()
    }

    fn data_dir(&self) -> PathBuf {
        self.tmp.path().join("data")
    }

    /// The lookup services and the three "websites" answer normally.
    async fn services_up(&self) {
        self.server.reset().await;
        Mock::given(method("GET"))
            .and(path("/v1/breach-analytics"))
            .respond_with(ResponseTemplate::new(200).set_body_string(XON_FOUND))
            .mount(&self.server)
            .await;
        Mock::given(method("GET"))
            .and(path_regex("^/range/"))
            .respond_with(ResponseTemplate::new(200).set_body_string(PWNED_RANGE))
            .mount(&self.server)
            .await;
        Mock::given(path_regex("^/found/"))
            .respond_with(ResponseTemplate::new(200).set_body_string("<p class=\"profile\">"))
            .mount(&self.server)
            .await;
        Mock::given(path_regex("^/missing/"))
            .respond_with(ResponseTemplate::new(404).set_body_string("No such user"))
            .mount(&self.server)
            .await;
        Mock::given(path_regex("^/blocked/"))
            .respond_with(ResponseTemplate::new(403).set_body_string("Access denied"))
            .mount(&self.server)
            .await;
    }

    /// Every lookup answers with this status.
    async fn services_answer(&self, template: ResponseTemplate) {
        self.server.reset().await;
        Mock::given(method("GET"))
            .respond_with(template)
            .mount(&self.server)
            .await;
    }

    /// Paths (with query) of the requests the mock server received since the last reset.
    async fn requests(&self) -> Vec<String> {
        self.server
            .received_requests()
            .await
            .unwrap()
            .iter()
            .map(|r| match r.url.query() {
                Some(q) => format!("{}?{q}", r.url.path()),
                None => r.url.path().to_owned(),
            })
            .collect()
    }

    fn first_run(&self) {
        cmd::accept_consent(
            self.state(),
            AcceptConsent {
                own_data: true,
                version: CONSENT_VERSION,
            },
        )
        .unwrap();
    }

    fn add_email(&self, email: &str) -> Result<vestige_ipc::Profile, IpcError> {
        cmd::add_email(
            self.state(),
            EmailPayload {
                email: email.into(),
            },
        )
    }

    async fn scan(&self, password: Option<&str>) -> Result<ScanResult, IpcError> {
        cmd::run_scan(
            self.state(),
            ScanRequest {
                password: password.map(str::to_owned),
            },
        )
        .await
    }

    /// Starts a username check and waits for it to end.
    async fn check_usernames(&self) -> Result<(), IpcError> {
        cmd::check_usernames(self.state())?;
        for _ in 0..400 {
            if !cmd::username_check_status(self.state()).running {
                return Ok(());
            }
            tokio::time::sleep(Duration::from_millis(25)).await;
        }
        panic!("the username check did not end");
    }

    /// Ready to check: consent given, one address and one username, notice confirmed.
    fn ready(&self) {
        self.first_run();
        self.add_email(EMAIL).unwrap();
        cmd::add_username(
            self.state(),
            UsernamePayload {
                username: USER.into(),
            },
        )
        .unwrap();
        cmd::accept_username_notice(self.state()).unwrap();
    }
}

/// Everything the window receives, as it crosses: JSON text.
fn wire<T: serde::Serialize>(value: &T) -> String {
    serde_json::to_string(value).unwrap()
}

fn files_under(dir: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    let mut stack = vec![dir.to_path_buf()];
    while let Some(dir) = stack.pop() {
        for entry in std::fs::read_dir(&dir).unwrap().flatten() {
            let path = entry.path();
            if path.is_dir() {
                stack.push(path);
            } else {
                out.push(path);
            }
        }
    }
    out
}

fn contains(haystack: &[u8], needle: &str) -> bool {
    haystack
        .windows(needle.len())
        .any(|w| w.eq_ignore_ascii_case(needle.as_bytes()))
}

// ---------------------------------------------------------------------------------------------

#[tokio::test(flavor = "multi_thread")]
async fn first_run_needs_consent_before_any_lookup() {
    let flow = Flow::start().await;
    let status = cmd::app_status(flow.state());
    assert!(!status.consent_accepted);
    assert!(
        status.test_data,
        "a throwaway folder is flagged as test data"
    );
    assert_eq!(status.storage_problem, None);

    flow.add_email(EMAIL).unwrap();
    assert_eq!(flow.scan(None).await.err(), Some(IpcError::ConsentRequired));
    assert_eq!(
        cmd::check_usernames(flow.state()).err(),
        Some(IpcError::ConsentRequired)
    );
    // A wrong version or an unticked box is not consent.
    for (own_data, version) in [(false, CONSENT_VERSION), (true, CONSENT_VERSION + 1)] {
        assert!(cmd::accept_consent(flow.state(), AcceptConsent { own_data, version }).is_err());
    }
    assert!(flow.requests().await.is_empty(), "nothing left the machine");

    flow.first_run();
    let status = cmd::app_status(flow.state());
    assert!(status.consent_accepted);
}

#[tokio::test(flavor = "multi_thread")]
async fn the_window_never_gets_a_full_email_back() {
    let flow = Flow::start().await;
    flow.first_run();
    assert_eq!(
        flow.add_email("not an email").err(),
        Some(IpcError::InvalidEmail)
    );
    let profile = flow.add_email(EMAIL).unwrap();
    assert_eq!(flow.add_email(EMAIL).err(), Some(IpcError::AlreadyAdded));
    let profile_2 = flow.add_email(EMAIL_2).unwrap();
    assert_eq!(profile.emails.len(), 1);
    assert_eq!(profile_2.emails.len(), 2);
    assert_ne!(profile_2.emails[0].id, profile_2.emails[1].id);

    let scan = flow.scan(Some(PASSWORD)).await.unwrap();
    let plan = cmd::get_action_plan(flow.state()).unwrap();
    let history = data::get_history(flow.state()).unwrap();
    let latest = cmd::latest_scan(flow.state()).unwrap();
    let crossed = [
        wire(&profile_2),
        wire(&cmd::get_profile(flow.state()).unwrap()),
        wire(&scan),
        wire(&latest),
        wire(&plan),
        wire(&history),
        wire(&cmd::app_status(flow.state())),
    ]
    .join("\n");
    // (The password itself is the word "password", which is also a field name: its absence
    // from requests and storage is checked in the other tests.)
    for secret in ["jane.doe", "john.roe", "jane", "roe@", "5BAA6", "5baa6"] {
        assert!(
            !crossed.contains(secret),
            "`{secret}` reached the window:\n{crossed}"
        );
    }
    assert!(crossed.contains("j\u{2022}\u{2022}\u{2022}@e\u{2022}\u{2022}\u{2022}.com"));
}

#[tokio::test(flavor = "multi_thread")]
async fn a_scan_sends_exactly_what_the_threat_model_says() {
    let flow = Flow::start().await;
    flow.first_run();
    assert_eq!(flow.scan(None).await.err(), Some(IpcError::NoEmails));
    flow.add_email(EMAIL).unwrap();

    let scan = flow.scan(Some(PASSWORD)).await.unwrap();
    assert!(!scan.demo);
    assert_eq!(scan.emails.len(), 1);
    assert_eq!(scan.emails[0].problem, None);
    assert!(!scan.emails[0].from_cache);
    assert_eq!(scan.breaches.len(), 2, "the fixture has two breaches");
    assert!(
        matches!(scan.password, Some(PasswordOutcome::Checked { times_seen }) if times_seen > 0)
    );
    assert!(scan.report.total > Points::ZERO);

    let requests = flow.server.received_requests().await.unwrap();
    assert_eq!(requests.len(), 2, "one breach lookup, one password range");
    let lookup = &requests[0];
    assert_eq!(lookup.url.path(), "/v1/breach-analytics");
    assert_eq!(
        lookup.url.query(),
        Some("email=jane.doe%40example.com"),
        "the address and nothing else"
    );
    let range = &requests[1];
    assert_eq!(
        range.url.path(),
        "/range/5BAA6",
        "five characters of the hash"
    );
    assert_eq!(range.url.query(), None);
    assert_eq!(range.headers["add-padding"], "true");
    for request in &requests {
        let everything = format!("{} {:?}", request.url, request.headers);
        assert!(!everything.contains(PASSWORD), "{everything}");
        assert!(request.body.is_empty());
        let mut names: Vec<&str> = request.headers.keys().map(|n| n.as_str()).collect();
        names.retain(|n| !matches!(*n, "host" | "accept" | "user-agent" | "add-padding"));
        assert!(names.is_empty(), "unexpected headers: {names:?}");
    }

    // No password: no range request at all.
    flow.services_up().await;
    let scan = flow.scan(None).await.unwrap();
    assert_eq!(scan.password, None);
    assert_eq!(flow.requests().await.len(), 1);
    // An empty password field is "no password", not an error and not a request.
    flow.services_up().await;
    let scan = flow.scan(Some("")).await.unwrap();
    assert_eq!(scan.password, None);
    assert_eq!(flow.requests().await.len(), 1);
}

/// "Is my password safe?" on the Password maker (`docs/design/ui-v3.md`, section 12): one
/// range request with five characters of the hash, the answer for the page only: never saved,
/// never in the history or the score; nothing at all in demo or offline mode.
#[tokio::test(flavor = "multi_thread")]
async fn the_password_maker_check_sends_five_characters_and_keeps_nothing() {
    let flow = Flow::start().await;
    let ask = |password: &str| {
        crate::commands_generator::check_password(
            flow.state(),
            ScanRequest {
                password: Some(password.to_owned()),
            },
        )
    };
    assert_eq!(ask(PASSWORD).await.err(), Some(IpcError::ConsentRequired));
    flow.first_run();
    assert_eq!(
        ask("").await.err(),
        Some(IpcError::Internal),
        "nothing to check"
    );
    assert!(flow.requests().await.is_empty());

    let outcome = ask(PASSWORD).await.unwrap();
    assert!(matches!(outcome, PasswordOutcome::Checked { times_seen } if times_seen > 0));
    let requests = flow.server.received_requests().await.unwrap();
    assert_eq!(requests.len(), 1, "one password range, no email lookup");
    assert_eq!(requests[0].url.path(), "/range/5BAA6");
    assert_eq!(requests[0].headers["add-padding"], "true");
    assert!(!format!("{} {:?}", requests[0].url, requests[0].headers).contains(PASSWORD));
    // Not saved: no result, no history entry.
    assert_eq!(cmd::latest_scan(flow.state()).unwrap(), None);
    assert!(
        crate::commands_data::get_history(flow.state())
            .unwrap()
            .entries
            .is_empty()
    );

    // "Add to my plan": a step from what was really found; a count only, never the password.
    crate::commands_generator::add_password_step(flow.state()).unwrap();
    let plan = cmd::get_action_plan(flow.state()).unwrap();
    assert_eq!(plan.steps.len(), 1);
    assert_eq!(plan.steps[0].key, cmd::ADDED_PASSWORD_STEP);
    assert!(
        matches!(plan.steps[0].kind, StepKind::LeakedPassword { times_seen } if times_seen > 0)
    );
    let saved = cmd::with_db(&flow.state(), |db| {
        Ok(vestige_session::profile::read(
            db,
            vestige_storage::SettingKey::PlanPasswordStep,
        ))
    })
    .unwrap();
    assert!(
        saved.is_some_and(|v| v.parse::<u64>().is_ok()),
        "a count only"
    );
    assert_eq!(
        crate::commands_generator::add_password_step(flow.state()).err(),
        Some(IpcError::Internal),
        "only right after a leaked password was found"
    );
    cmd::set_step_resolved(
        flow.state(),
        vestige_ipc::StepResolved {
            key: cmd::ADDED_PASSWORD_STEP.into(),
            resolved: true,
        },
    )
    .unwrap();
    let plan = cmd::get_action_plan(flow.state()).unwrap();
    assert!(plan.resolved.iter().any(|k| k == cmd::ADDED_PASSWORD_STEP));
    // Still out of the score and the history.
    assert_eq!(cmd::latest_scan(flow.state()).unwrap(), None);

    flow.services_up().await;
    cmd::set_offline(flow.state(), vestige_ipc::SetFlag { enabled: true }).unwrap();
    assert!(matches!(
        ask(PASSWORD).await.unwrap(),
        PasswordOutcome::NotChecked {
            problem: LookupProblem::Offline
        }
    ));
    cmd::set_offline(flow.state(), vestige_ipc::SetFlag { enabled: false }).unwrap();
    cmd::set_demo(flow.state(), vestige_ipc::SetFlag { enabled: true }).unwrap();
    assert!(matches!(
        ask(PASSWORD).await.unwrap(),
        PasswordOutcome::Checked { times_seen: 0 }
    ));
    assert!(
        flow.requests().await.is_empty(),
        "offline and demo send nothing"
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn history_and_plan_follow_the_checks() {
    let flow = Flow::start().await;
    flow.ready();
    assert!(data::get_history(flow.state()).unwrap().entries.is_empty());
    let empty_plan = cmd::get_action_plan(flow.state()).unwrap();
    assert!(!empty_plan.has_scan && empty_plan.steps.is_empty());

    let scan = flow.scan(Some(PASSWORD)).await.unwrap();
    let history = data::get_history(flow.state()).unwrap();
    assert_eq!(history.entries.len(), 1);
    let entry = &history.entries[0].entry;
    assert_eq!(Points::whole(u16::from(entry.score)), scan.report.total);
    assert_eq!(entry.password_found, Some(true));
    assert_eq!(entry.breaches.len(), 2);
    assert_eq!((entry.emails_checked, entry.emails_total), (1, 1));

    // The plan: the leaked password is always step 1; resolving a step never moves the score.
    let plan = cmd::get_action_plan(flow.state()).unwrap();
    assert!(plan.has_scan && !plan.demo);
    assert!(matches!(
        plan.steps[0].kind,
        StepKind::LeakedPassword { .. }
    ));
    let key = plan.steps[0].key.clone();
    cmd::set_step_resolved(
        flow.state(),
        StepResolved {
            key: key.clone(),
            resolved: true,
        },
    )
    .unwrap();
    let plan = cmd::get_action_plan(flow.state()).unwrap();
    assert_eq!(plan.resolved, vec![key.clone()]);
    let after = cmd::latest_scan(flow.state()).unwrap().unwrap();
    assert_eq!(after.report.total, scan.report.total);
    for bad in ["", "line\nbreak", &"x".repeat(301)] {
        let payload = StepResolved {
            key: bad.to_owned(),
            resolved: true,
        };
        assert!(cmd::set_step_resolved(flow.state(), payload).is_err());
    }

    // A second check adds a second entry; deleting one leaves the other and the latest result.
    flow.scan(None).await.unwrap();
    let history = data::get_history(flow.state()).unwrap();
    assert_eq!(history.entries.len(), 2);
    assert_eq!(history.entries[1].entry.password_found, None);
    let first_id = history.entries[0].id;
    let history = data::delete_history_entry(flow.state(), HistoryDelete { id: first_id }).unwrap();
    assert_eq!(history.entries.len(), 1);
    assert!(cmd::latest_scan(flow.state()).unwrap().is_some());
    assert!(
        data::clear_history(flow.state())
            .unwrap()
            .entries
            .is_empty()
    );
    assert!(cmd::latest_scan(flow.state()).unwrap().is_some());
    // The mark survives new checks: it belongs to the finding, not to one result.
    assert_eq!(
        cmd::get_action_plan(flow.state()).unwrap().resolved,
        vec![key]
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn username_check_finds_counts_and_keeps_the_breach_part() {
    let flow = Flow::start().await;
    flow.first_run();
    flow.add_email(EMAIL).unwrap();
    assert_eq!(
        cmd::check_usernames(flow.state()).err(),
        Some(IpcError::NoticeRequired)
    );
    cmd::accept_username_notice(flow.state()).unwrap();
    assert_eq!(
        cmd::check_usernames(flow.state()).err(),
        Some(IpcError::NoUsernames)
    );
    for bad in ["", "two words", &"x".repeat(65)] {
        let payload = UsernamePayload {
            username: bad.to_owned(),
        };
        assert_eq!(
            cmd::add_username(flow.state(), payload).err(),
            Some(IpcError::InvalidUsername)
        );
    }
    cmd::add_username(
        flow.state(),
        UsernamePayload {
            username: USER.into(),
        },
    )
    .unwrap();

    let breach_part = flow.scan(Some(PASSWORD)).await.unwrap();
    flow.services_up().await;
    flow.check_usernames().await.unwrap();
    let status = cmd::username_check_status(flow.state());
    assert_eq!(status.error, None);
    assert_eq!(status.sites, 3);

    let mut requests = flow.requests().await;
    requests.sort();
    assert_eq!(
        requests,
        [
            format!("/blocked/{USER}"),
            format!("/found/{USER}"),
            format!("/missing/{USER}")
        ],
        "one request per site, for the public page only"
    );

    let result = cmd::latest_scan(flow.state()).unwrap().unwrap();
    let profiles = result.profiles.clone().expect("the check was saved");
    assert_eq!((profiles.planned, profiles.checked), (3, 3));
    assert_eq!(profiles.stopped, None);
    let found: Vec<_> = profiles.found().collect();
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].site, "FoundSite");
    assert_eq!(found[0].status, SiteStatus::Found);
    assert_eq!(
        profiles.uncertain().count(),
        1,
        "a 403 is uncertain, never found or clean"
    );
    assert_eq!(profiles.usernames[0].not_found, 1);
    // The breach part of the earlier scan is still there, and the profile adds points.
    assert_eq!(result.breaches, breach_part.breaches);
    assert_eq!(result.password, breach_part.password);
    assert!(result.report.total >= breach_part.report.total);
    assert_eq!(data::get_history(flow.state()).unwrap().entries.len(), 2);
    let entry = &data::get_history(flow.state()).unwrap().entries[1].entry;
    assert_eq!(entry.profile_sites, ["FoundSite"]);
    assert!(
        !wire(entry).contains(USER),
        "history never holds a username"
    );

    // Removing the username drops its results (and their points) at once.
    cmd::remove_username(
        flow.state(),
        UsernamePayload {
            username: USER.into(),
        },
    )
    .unwrap();
    let result = cmd::latest_scan(flow.state()).unwrap().unwrap();
    assert_eq!(result.profiles, None);
    assert_eq!(result.report.total, breach_part.report.total);
}

#[tokio::test(flavor = "multi_thread")]
async fn offline_mode_sends_nothing_and_says_so() {
    let flow = Flow::start().await;
    flow.ready();
    let online = flow.scan(Some(PASSWORD)).await.unwrap();

    flow.services_up().await;
    let status = cmd::set_offline(flow.state(), SetFlag { enabled: true }).unwrap();
    assert!(status.offline);
    let offline = flow.scan(Some(PASSWORD)).await.unwrap();
    assert_eq!(offline.emails[0].problem, Some(LookupProblem::Offline));
    assert!(offline.emails[0].from_cache, "the saved result is shown");
    assert_eq!(offline.breaches, online.breaches);
    assert_eq!(
        offline.password,
        Some(PasswordOutcome::NotChecked {
            problem: LookupProblem::Offline
        })
    );
    assert_eq!(
        cmd::check_usernames(flow.state()).err(),
        Some(IpcError::Offline)
    );
    assert!(
        flow.requests().await.is_empty(),
        "offline mode: not a single request"
    );

    // Offline with nothing saved: the summary must not call the address clean.
    let fresh = Flow::start().await;
    fresh.ready();
    cmd::set_offline(fresh.state(), SetFlag { enabled: true }).unwrap();
    let nothing = fresh.scan(None).await.unwrap();
    assert_eq!(nothing.emails[0].problem, Some(LookupProblem::Offline));
    assert_eq!(nothing.emails[0].fetched_at, None);
    assert_eq!(nothing.summary.unchecked_emails, 1);
    assert!(fresh.requests().await.is_empty());

    // Back online: lookups work again.
    cmd::set_offline(flow.state(), SetFlag { enabled: false }).unwrap();
    let back = flow.scan(None).await.unwrap();
    assert_eq!(back.emails[0].problem, None);
    assert_eq!(flow.requests().await.len(), 1);
}

#[tokio::test(flavor = "multi_thread")]
async fn provider_down_falls_back_to_the_saved_result() {
    let flow = Flow::start().await;
    flow.ready();
    let good = flow.scan(Some(PASSWORD)).await.unwrap();

    flow.services_answer(ResponseTemplate::new(503)).await;
    let down = flow.scan(Some(PASSWORD)).await.unwrap();
    assert_eq!(down.emails[0].problem, Some(LookupProblem::Unavailable));
    assert!(down.emails[0].from_cache);
    assert_eq!(down.breaches, good.breaches, "the saved lookup is used");
    assert_eq!(
        down.password,
        Some(PasswordOutcome::NotChecked {
            problem: LookupProblem::Unavailable
        })
    );
    // Retries are bounded: 1 + 2 attempts for each of the two lookups.
    assert_eq!(flow.requests().await.len(), 6);
    // The username check does not fail either: every site is uncertain.
    flow.services_answer(ResponseTemplate::new(503)).await;
    flow.check_usernames().await.unwrap();
    let profiles = cmd::latest_scan(flow.state())
        .unwrap()
        .unwrap()
        .profiles
        .unwrap();
    assert_eq!(profiles.found().count(), 0);
    assert_eq!(profiles.uncertain().count(), 3);

    // Garbage instead of JSON is "unavailable" too, never a crash and never "no breaches".
    flow.services_answer(ResponseTemplate::new(200).set_body_string("<html>maintenance</html>"))
        .await;
    let garbage = flow.scan(Some(PASSWORD)).await.unwrap();
    assert_eq!(garbage.emails[0].problem, Some(LookupProblem::Unavailable));
    assert_eq!(garbage.breaches, good.breaches);
    assert!(matches!(
        garbage.password,
        Some(PasswordOutcome::NotChecked { .. })
    ));

    // Down with nothing saved: incomplete, not clean.
    let fresh = Flow::start().await;
    fresh.ready();
    fresh.services_answer(ResponseTemplate::new(500)).await;
    let nothing = fresh.scan(None).await.unwrap();
    assert_eq!(nothing.emails[0].problem, Some(LookupProblem::Unavailable));
    assert!(nothing.breaches.is_empty());
    assert_eq!(nothing.summary.unchecked_emails, 1);
}

#[tokio::test(flavor = "multi_thread")]
async fn rate_limit_is_reported_with_its_retry_time() {
    let flow = Flow::start().await;
    flow.ready();
    let good = flow.scan(None).await.unwrap();

    flow.services_answer(ResponseTemplate::new(429).insert_header("retry-after", "1800"))
        .await;
    let limited = flow.scan(Some(PASSWORD)).await.unwrap();
    assert_eq!(
        limited.emails[0].problem,
        Some(LookupProblem::RateLimited {
            retry_after_secs: Some(1800)
        })
    );
    assert!(limited.emails[0].from_cache);
    assert_eq!(limited.breaches, good.breaches);
    assert!(matches!(
        limited.password,
        Some(PasswordOutcome::NotChecked {
            problem: LookupProblem::RateLimited { .. }
        })
    ));
    assert_eq!(
        flow.requests().await.len(),
        2,
        "a rate limit is not retried"
    );

    flow.services_answer(ResponseTemplate::new(429)).await;
    let limited = flow.scan(None).await.unwrap();
    assert_eq!(
        limited.emails[0].problem,
        Some(LookupProblem::RateLimited {
            retry_after_secs: None
        })
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn pdf_export_writes_one_new_file_and_returns_only_its_name() {
    let flow = Flow::start().await;
    flow.ready();
    let downloads = flow.tmp.path().join("Downloads");
    let export = |locale: &str, full_details: bool| {
        data::export_to(
            &flow.state(),
            &ExportPdf {
                locale: locale.into(),
                full_details,
            },
            &downloads,
        )
    };
    assert_eq!(export("fr-CA", false).err(), Some(IpcError::NoResults));
    assert!(!downloads.exists() || files_under(&downloads).is_empty());

    flow.scan(Some(PASSWORD)).await.unwrap();
    flow.check_usernames().await.unwrap();
    flow.services_up().await;
    assert_eq!(export("xx-XX", false).err(), Some(IpcError::Internal));

    let first = export("fr-CA", false).unwrap();
    let second = export("en-CA", true).unwrap();
    assert!(first.file_name.starts_with("Vestige-report-") && first.file_name.ends_with(".pdf"));
    assert_ne!(first.file_name, second.file_name, "never overwrites");
    for name in [&first.file_name, &second.file_name] {
        assert!(
            !name.contains(['/', '\\', ':']),
            "only a file name reaches the window: {name}"
        );
        let bytes = std::fs::read(downloads.join(name)).unwrap();
        assert!(bytes.starts_with(b"%PDF-"));
        // File properties: no date, no author, no user or computer name.
        for field in ["/CreationDate", "/ModDate", "/Author", "xmp:CreateDate"] {
            assert!(!contains(&bytes, field), "{name} has {field}");
        }
    }
    assert_eq!(files_under(&downloads).len(), 2);
    assert!(
        flow.requests().await.is_empty(),
        "exporting makes no request"
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn removing_an_address_removes_what_was_known_about_it() {
    let flow = Flow::start().await;
    flow.first_run();
    flow.add_email(EMAIL).unwrap();
    let profile = flow.add_email(EMAIL_2).unwrap();
    let scan = flow.scan(None).await.unwrap();
    assert_eq!(scan.emails.len(), 2);

    flow.services_up().await;
    let second = profile.emails[1].clone();
    let profile = cmd::remove_email(flow.state(), EmailRef { id: second.id })
        .await
        .unwrap();
    assert_eq!(profile.emails.len(), 1);
    let latest = cmd::latest_scan(flow.state()).unwrap().unwrap();
    assert_eq!(latest.emails.len(), 1);
    assert_ne!(latest.emails[0].masked, second.masked);
    // An id that no longer exists changes nothing.
    let same = cmd::remove_email(flow.state(), EmailRef { id: second.id })
        .await
        .unwrap();
    assert_eq!(same, profile);
    let last = cmd::remove_email(
        flow.state(),
        EmailRef {
            id: profile.emails[0].id,
        },
    )
    .await
    .unwrap();
    assert!(last.emails.is_empty());
    let latest = cmd::latest_scan(flow.state()).unwrap().unwrap();
    assert!(latest.emails.is_empty() && latest.breaches.is_empty());
    assert_eq!(latest.report.total, Points::ZERO);
    assert!(flow.requests().await.is_empty(), "removal makes no request");
}

#[tokio::test(flavor = "multi_thread")]
async fn delete_all_my_data_returns_to_first_run_and_leaves_nothing() {
    let flow = Flow::start().await;
    flow.ready();
    flow.scan(Some(PASSWORD)).await.unwrap();
    flow.check_usernames().await.unwrap();
    cmd::set_offline(flow.state(), SetFlag { enabled: true }).unwrap();
    cmd::dismiss_webview_notice(flow.state()).unwrap();

    // Nothing readable in the data folder, whatever the app stored.
    for file in files_under(&flow.data_dir()) {
        // The lock file is empty and held (locked) by the open database.
        if file.file_name().is_some_and(|n| n == "vestige.lock") {
            continue;
        }
        let bytes = std::fs::read(&file).unwrap();
        for needle in ["jane.doe", "example.com", USER, "ExampleShop", "FoundSite"] {
            assert!(
                !contains(&bytes, needle),
                "{} holds readable `{needle}`",
                file.display()
            );
        }
    }

    assert!(data::delete_all_data(flow.state(), DeleteAll { confirmed: false }).is_err());
    assert!(cmd::latest_scan(flow.state()).unwrap().is_some());
    let status = data::delete_all_data(flow.state(), DeleteAll { confirmed: true }).unwrap();
    assert!(!status.consent_accepted);
    assert!(!status.offline && !status.demo && !status.username_notice_accepted);
    assert_eq!(status.storage_problem, None);
    let profile = cmd::get_profile(flow.state()).unwrap();
    assert!(profile.emails.is_empty() && profile.usernames.is_empty());
    assert_eq!(cmd::latest_scan(flow.state()).unwrap(), None);
    assert!(data::get_history(flow.state()).unwrap().entries.is_empty());
    assert!(
        cmd::get_action_plan(flow.state())
            .unwrap()
            .resolved
            .is_empty()
    );
    assert_eq!(flow.scan(None).await.err(), Some(IpcError::ConsentRequired));

    // The app works again from scratch, and the earlier saved lookup is gone with the old key:
    // with the service down there is nothing to fall back on.
    flow.ready();
    flow.services_answer(ResponseTemplate::new(503)).await;
    let scan = flow.scan(None).await.unwrap();
    assert_eq!(scan.emails[0].fetched_at, None);
    assert!(scan.breaches.is_empty());
}

/// Vestige checks one person. A profile is capped, so neither a user nor a misbehaving window
/// can turn it into a bulk lookup tool.
#[tokio::test(flavor = "multi_thread")]
async fn a_profile_is_capped() {
    let flow = Flow::start().await;
    flow.first_run();
    for i in 0..vestige_ipc::MAX_PROFILE_EMAILS {
        flow.add_email(&format!("sample.user{i}@example.com"))
            .unwrap();
    }
    assert_eq!(
        flow.add_email("one.too.many@example.com").err(),
        Some(IpcError::ProfileFull)
    );
    // A duplicate is still reported as a duplicate, even when the profile is full.
    assert_eq!(
        flow.add_email("sample.user0@example.com").err(),
        Some(IpcError::AlreadyAdded)
    );
    let username =
        |name: String| cmd::add_username(flow.state(), UsernamePayload { username: name });
    for i in 0..vestige_ipc::MAX_PROFILE_USERNAMES {
        username(format!("zzsampleuser{i}")).unwrap();
    }
    assert_eq!(
        username("zzonetoomany".into()).err(),
        Some(IpcError::ProfileFull)
    );
    assert_eq!(
        username("zzsampleuser0".into()).err(),
        Some(IpcError::AlreadyAdded)
    );
    let profile = cmd::get_profile(flow.state()).unwrap();
    assert_eq!(profile.emails.len(), vestige_ipc::MAX_PROFILE_EMAILS);
    assert_eq!(profile.usernames.len(), vestige_ipc::MAX_PROFILE_USERNAMES);
    // One scan sends one lookup per address, and no more.
    flow.scan(None).await.unwrap();
    assert_eq!(flow.requests().await.len(), vestige_ipc::MAX_PROFILE_EMAILS);
}

/// The window cannot store arbitrary text as "resolved" marks: only steps of the current plan.
#[tokio::test(flavor = "multi_thread")]
async fn only_steps_of_the_plan_can_be_marked_resolved() {
    let flow = Flow::start().await;
    flow.ready();
    let mark = |key: &str, resolved: bool| {
        cmd::set_step_resolved(
            flow.state(),
            StepResolved {
                key: key.to_owned(),
                resolved,
            },
        )
    };
    // No scan yet: there is no plan, so nothing can be marked.
    assert!(mark("password:leaked", true).is_err());
    flow.scan(Some(PASSWORD)).await.unwrap();
    assert!(mark("anything-else", true).is_err());
    assert!(mark("breach:NotInThePlan", true).is_err());
    assert!(
        cmd::get_action_plan(flow.state())
            .unwrap()
            .resolved
            .is_empty()
    );

    mark("password:leaked", true).unwrap();
    mark("breach:ExampleShop", true).unwrap();
    assert_eq!(
        cmd::get_action_plan(flow.state()).unwrap().resolved.len(),
        2
    );
    mark("password:leaked", false).unwrap();
    // Removing a mark always works, even for a step that is no longer in the plan.
    mark("breach:Gone", false).unwrap();
    assert_eq!(
        cmd::get_action_plan(flow.state()).unwrap().resolved,
        ["breach:ExampleShop"]
    );
}

/// One check at a time, and the data cannot be deleted under a running check.
#[tokio::test(flavor = "multi_thread")]
async fn checks_never_overlap_and_block_deletion() {
    let flow = Flow::start().await;
    flow.ready();
    // The "websites" answer slowly, so the username check is still running below.
    flow.services_answer(ResponseTemplate::new(404).set_delay(Duration::from_millis(600)))
        .await;
    cmd::check_usernames(flow.state()).unwrap();
    assert!(cmd::username_check_status(flow.state()).running);
    assert_eq!(flow.scan(None).await.err(), Some(IpcError::ScanInProgress));
    assert_eq!(
        cmd::check_usernames(flow.state()).err(),
        Some(IpcError::ScanInProgress)
    );
    assert_eq!(
        data::delete_all_data(flow.state(), DeleteAll { confirmed: true }).err(),
        Some(IpcError::ScanInProgress)
    );

    // Cancel: the check ends early, is saved as incomplete, and frees the slot.
    cmd::cancel_username_check(flow.state());
    for _ in 0..200 {
        if !cmd::username_check_status(flow.state()).running {
            break;
        }
        tokio::time::sleep(Duration::from_millis(25)).await;
    }
    assert!(!cmd::username_check_status(flow.state()).running);
    // Saved as incomplete if a site answered before Cancel; with no answer at all nothing was
    // checked, so nothing is saved (it would look like a clean check).
    if let Some(latest) = cmd::latest_scan(flow.state()).unwrap() {
        let profiles = latest.profiles.unwrap();
        assert_eq!(
            profiles.stopped,
            Some(vestige_core::profile::CheckStop::Cancelled)
        );
        assert!(0 < profiles.checked && profiles.checked < profiles.planned);
    }
    flow.services_up().await;
    flow.scan(None).await.unwrap();
}

/// Sites that put the username in the host name (`<username>.example.com`) are skipped by
/// default: the DNS resolver and the network would see the username. The user can turn them on.
#[tokio::test(flavor = "multi_thread")]
async fn username_in_host_sites_are_skipped_unless_turned_on() {
    let flow = Flow::start().await;
    flow.ready();
    let status = cmd::app_status(flow.state());
    assert!(!status.username_host_sites, "off by default");
    assert_eq!(status.username_host_site_count, 1);
    assert_eq!(cmd::username_check_status(flow.state()).sites, 3);

    flow.check_usernames().await.unwrap();
    let profiles = cmd::latest_scan(flow.state())
        .unwrap()
        .unwrap()
        .profiles
        .unwrap();
    assert_eq!((profiles.sites, profiles.planned), (3, 3));
    assert!(profiles.hits.iter().all(|hit| hit.site != "HostSite"));
    let hosts = |requests: Vec<wiremock::Request>| -> Vec<String> {
        requests
            .iter()
            .filter_map(|r| {
                r.headers
                    .get("host")
                    .and_then(|h| h.to_str().ok())
                    .map(str::to_owned)
            })
            .collect()
    };
    let seen = hosts(flow.server.received_requests().await.unwrap());
    assert_eq!(seen.len(), 3);
    assert!(
        seen.iter().all(|host| !host.contains(USER)),
        "no host name carried the username: {seen:?}"
    );

    // Turned on: the site is part of the check, and of the count shown before starting.
    flow.services_up().await;
    let status = cmd::set_username_host_sites(flow.state(), SetFlag { enabled: true }).unwrap();
    assert!(status.username_host_sites);
    assert_eq!(cmd::username_check_status(flow.state()).sites, 4);
    flow.check_usernames().await.unwrap();
    let profiles = cmd::latest_scan(flow.state())
        .unwrap()
        .unwrap()
        .profiles
        .unwrap();
    assert_eq!((profiles.sites, profiles.planned), (4, 4));

    // Off again: back to the default list.
    cmd::set_username_host_sites(flow.state(), SetFlag { enabled: false }).unwrap();
    flow.services_up().await;
    flow.check_usernames().await.unwrap();
    let profiles = cmd::latest_scan(flow.state())
        .unwrap()
        .unwrap()
        .profiles
        .unwrap();
    assert_eq!(profiles.planned, 3);
    // "Delete all my data" puts the setting back to its default.
    cmd::set_username_host_sites(flow.state(), SetFlag { enabled: true }).unwrap();
    let status = data::delete_all_data(flow.state(), DeleteAll { confirmed: true }).unwrap();
    assert!(!status.username_host_sites);
}

/// The network ledger shows every request Vestige sent (and only those), with no personal
/// data, and lists the hosts it can contact, the opt-in ones included.
#[tokio::test(flavor = "multi_thread")]
async fn the_network_ledger_lists_what_was_sent_and_nothing_personal() {
    use vestige_core::ledger::Purpose;

    let flow = Flow::start().await;
    flow.ready();
    let view = data::get_ledger(flow.state());
    assert!(view.entries.is_empty(), "nothing sent yet");
    assert!(!view.host_sites_on);
    assert_eq!(view.username_hosts, ["127.0.0.1"]);
    assert_eq!(view.username_host_patterns, ["*.localhost"]);
    assert_eq!(view.lookup_hosts.len(), 1);

    // A scan: one breach lookup and one password range request, in that order.
    flow.scan(Some(PASSWORD)).await.unwrap();
    let view = data::get_ledger(flow.state());
    let purposes: Vec<Purpose> = view.entries.iter().map(|e| e.purpose).collect();
    assert_eq!(purposes, [Purpose::BreachLookup, Purpose::PasswordCheck]);
    assert!(view.entries.iter().all(|e| e.status == Some(200)));
    assert_eq!(
        view.entries.len(),
        flow.requests().await.len(),
        "one ledger entry per request the server received"
    );

    // Offline: nothing is sent, so nothing is added.
    cmd::set_offline(flow.state(), SetFlag { enabled: true }).unwrap();
    flow.scan(Some(PASSWORD)).await.unwrap();
    assert_eq!(data::get_ledger(flow.state()).entries.len(), 2);
    cmd::set_offline(flow.state(), SetFlag { enabled: false }).unwrap();

    // The username check: one entry per site of the default list.
    flow.check_usernames().await.unwrap();
    let view = data::get_ledger(flow.state());
    let checks: Vec<_> = view
        .entries
        .iter()
        .filter(|e| e.purpose == Purpose::UsernameCheck)
        .collect();
    assert_eq!(checks.len(), 3);
    assert!(checks.iter().all(|e| e.host == "127.0.0.1"));

    // With the opt-in sites on, the request to `<username>.localhost` is listed under the
    // pattern, never with the username in it.
    cmd::set_username_host_sites(flow.state(), SetFlag { enabled: true }).unwrap();
    flow.check_usernames().await.unwrap();
    let view = data::get_ledger(flow.state());
    assert!(view.host_sites_on);
    assert_eq!(
        view.entries
            .iter()
            .filter(|e| e.host == "*.localhost")
            .count(),
        1,
        "the opt-in site's request is in the ledger"
    );

    // Whatever was sent, nothing personal is in what the window receives.
    let crossed = wire(&view);
    for personal in [
        "jane",
        "doe@",
        "example.com",
        USER,
        "5BAA6",
        "/found/",
        "/range/",
        "email=",
    ] {
        assert!(
            !crossed.contains(personal),
            "`{personal}` is in the ledger sent to the window"
        );
    }

    // "Clear the list" and "Delete all my data" both empty it.
    assert!(data::clear_ledger(flow.state()).entries.is_empty());
    flow.services_up().await;
    flow.scan(None).await.unwrap();
    assert_eq!(data::get_ledger(flow.state()).entries.len(), 1);
    data::delete_all_data(flow.state(), DeleteAll { confirmed: true }).unwrap();
    let view = data::get_ledger(flow.state());
    assert!(view.entries.is_empty() && !view.host_sites_on);
}

#[tokio::test]
async fn generated_passwords_follow_the_options_and_only_the_options_are_kept() {
    use vestige_core::generator::{CharClass, GeneratorOptions};
    use vestige_ipc::GeneratedPassword;

    let flow = Flow::start().await;
    let options = GeneratorOptions {
        length: 31,
        symbols: false,
        avoid_look_alikes: true,
        ..GeneratorOptions::default()
    };
    let first = crate::commands_generator::generate_password(flow.state(), options).unwrap();
    let second = crate::commands_generator::generate_password(flow.state(), options).unwrap();
    assert_eq!(first.password.len(), 31);
    assert_ne!(first.password, second.password);
    assert!(
        first
            .password
            .chars()
            .all(|c| CharClass::of(c) != CharClass::Symbol)
    );
    assert!(!first.password.contains(['O', '0', 'l', '1', 'I']));
    assert_eq!(format!("{first:?}"), "GeneratedPassword(<redacted>)");

    // The options come back in the status (length out of range is clamped); no password is
    // stored anywhere in the data folder.
    assert_eq!(cmd::app_status(flow.state()).generator, options);
    let _ = crate::commands_generator::generate_password(
        flow.state(),
        GeneratorOptions {
            length: 250,
            ..options
        },
    )
    .unwrap();
    assert_eq!(cmd::app_status(flow.state()).generator.length, 128);
    let password = first.password.clone();
    // (The instance lock file is held open by the app and holds no data.)
    for file in files_under(&flow.data_dir())
        .into_iter()
        .filter(|f| !f.ends_with("vestige.lock"))
    {
        assert!(
            !contains(&std::fs::read(&file).unwrap(), &password),
            "{}",
            file.display()
        );
    }
    // No network at all: nothing in the ledger.
    assert!(data::get_ledger(flow.state()).entries.is_empty());

    // Copy: on the clipboard, then cleared after the delay. Text the generator could not have
    // made is refused.
    let copied = crate::commands_generator::copy_password(
        flow.app.handle().clone(),
        flow.state(),
        GeneratedPassword {
            password: password.clone(),
        },
    )
    .unwrap();
    assert_eq!(copied.clear_after_secs, 30);
    assert_eq!(
        flow.clipboard.content.lock().unwrap().as_deref(),
        Some(password.as_str())
    );
    tokio::time::sleep(Duration::from_millis(600)).await;
    assert_eq!(*flow.clipboard.content.lock().unwrap(), None);
    assert_eq!(
        crate::commands_generator::copy_password(
            flow.app.handle().clone(),
            flow.state(),
            GeneratedPassword {
                password: "not from the generator <script>".into(),
            },
        )
        .unwrap_err(),
        IpcError::Internal
    );
}

/// My computer reads nothing until asked (owner's rule, 2026-11-21): starting the app, the first
/// run, a check, a username check, the plan, history, ledger and settings never read the
/// connection table or the Wi-Fi state, and nothing reads in the background. Only the two My
/// computer commands read, once per call. "Remember my choice" is saved, reads nothing by
/// itself, and goes back to off with "Delete all my data".
#[tokio::test]
async fn my_computer_reads_nothing_until_asked() {
    use std::sync::atomic::Ordering;
    let flow = Flow::start().await;
    let reads = || flow.computer_reads.load(Ordering::SeqCst);
    assert_eq!(reads(), 0, "opening the app reads nothing");

    let status = cmd::app_status(flow.state());
    assert!(
        !status.computer_read_on_open,
        "Remember my choice is off by default"
    );
    flow.ready();
    flow.scan(None).await.unwrap();
    flow.check_usernames().await.unwrap();
    let _ = cmd::get_action_plan(flow.state());
    let _ = data::get_history(flow.state());
    let _ = data::get_ledger(flow.state());
    cmd::set_bigger_text(flow.state(), SetFlag { enabled: true }).unwrap();
    // Time for any background job to run, if there were one.
    tokio::time::sleep(Duration::from_millis(300)).await;
    assert_eq!(reads(), 0, "nothing reads this computer before it is asked");

    // Saving "Remember my choice" reads nothing by itself.
    let status = cmd::set_computer_read_on_open(flow.state(), SetFlag { enabled: true }).unwrap();
    assert!(status.computer_read_on_open);
    assert!(cmd::app_status(flow.state()).computer_read_on_open, "saved");
    assert_eq!(reads(), 0);

    // One look = one read of each source; a second look reads again, and only then.
    crate::commands_connections::connections_snapshot(flow.state())
        .await
        .unwrap();
    crate::commands_connections::wifi_status(flow.state())
        .await
        .unwrap();
    assert_eq!(reads(), 2);
    tokio::time::sleep(Duration::from_millis(300)).await;
    assert_eq!(reads(), 2, "no reading after the look");
    crate::commands_connections::connections_snapshot(flow.state())
        .await
        .unwrap();
    assert_eq!(reads(), 3);

    // The firewall is read once per click, and only then.
    crate::commands_connections::firewall_status(flow.state())
        .await
        .unwrap();
    assert_eq!(reads(), 4);

    data::delete_all_data(flow.state(), DeleteAll { confirmed: true }).unwrap();
    assert!(
        !cmd::app_status(flow.state()).computer_read_on_open,
        "off again after Delete all my data"
    );
    assert_eq!(reads(), 4);
}

#[tokio::test]
async fn my_connections_is_a_live_snapshot_that_is_never_kept() {
    use vestige_core::connections::Tag;

    let flow = Flow::start().await;
    let report = crate::commands_connections::connections_snapshot(flow.state())
        .await
        .unwrap();
    assert!(!report.demo);
    assert_eq!(report.overview.programs_online, 4);
    assert_eq!(report.rows[0].tag, Tag::NotOnList);
    // Known programs come from the bundled reviewed list.
    assert!(report.rows.iter().any(
        |r| r.tag == Tag::Known && r.known.as_ref().is_some_and(|k| k.id == "mozilla-firefox")
    ));
    // Nothing written: no address of the snapshot is in the data folder, nothing in the ledger.
    for file in files_under(&flow.data_dir())
        .into_iter()
        .filter(|f| !f.ends_with("vestige.lock"))
    {
        let bytes = std::fs::read(&file).unwrap();
        assert!(!contains(&bytes, "203.0.113.42"), "{}", file.display());
        assert!(!contains(&bytes, "updater.exe"), "{}", file.display());
    }
    assert!(data::get_ledger(flow.state()).entries.is_empty());

    // The bundled database is used, but documentation addresses are in no database.
    assert_eq!(report.destinations.addresses, 6);
    assert_eq!(report.destinations.placed, 0);
    assert_eq!(
        crate::commands_connections::wifi_status(flow.state())
            .await
            .unwrap(),
        vestige_core::connections::WifiStatus::NotWifi
    );

    // Demo mode: example data, marked as such, with made-up places.
    cmd::set_demo(flow.state(), SetFlag { enabled: true }).unwrap();
    let demo = crate::commands_connections::connections_snapshot(flow.state())
        .await
        .unwrap();
    assert!(demo.demo);
    assert_eq!(demo.destinations.placed, 5);
    assert!(matches!(
        crate::commands_connections::wifi_status(flow.state())
            .await
            .unwrap(),
        vestige_core::connections::WifiStatus::Connected { .. }
    ));
}

#[tokio::test]
async fn best_practice_links_open_only_from_the_data_file() {
    use vestige_ipc::OpenPracticeLink;

    let flow = Flow::start().await;
    let entries = crate::commands_practices::best_practices(flow.state());
    assert!(entries.len() >= 12);
    let opc = entries.iter().find(|e| e.id == "opc").unwrap();

    crate::commands_practices::open_practice_link(
        flow.state(),
        OpenPracticeLink {
            id: "opc".into(),
            french: true,
        },
    )
    .unwrap();
    crate::commands_practices::open_practice_link(
        flow.state(),
        OpenPracticeLink {
            id: "keepassxc".into(),
            french: true,
        },
    )
    .unwrap();
    let opened = flow.opened.lock().unwrap().clone();
    // French page when there is one, the only page otherwise.
    assert_eq!(opened[0], *opc.url_fr.as_ref().unwrap());
    let keepassxc = entries.iter().find(|e| e.id == "keepassxc").unwrap();
    assert!(keepassxc.url_fr.is_none());
    assert_eq!(opened[1], keepassxc.url);

    // An id that is not in the file opens nothing (the window cannot pass a URL).
    assert_eq!(
        crate::commands_practices::open_practice_link(
            flow.state(),
            OpenPracticeLink {
                id: "https://example.com/".into(),
                french: false,
            },
        ),
        Err(IpcError::Internal)
    );
    assert_eq!(flow.opened.lock().unwrap().len(), 2);
    // My computer's "Get more detail" link: one fixed official page.
    crate::commands_practices::open_practice_link(
        flow.state(),
        OpenPracticeLink {
            id: vestige_core::traffic::NPCAP_LINK_ID.into(),
            french: true,
        },
    )
    .unwrap();
    assert_eq!(
        flow.opened.lock().unwrap()[2],
        vestige_core::traffic::NPCAP_URL
    );
    // Vestige itself sent nothing.
    assert!(data::get_ledger(flow.state()).entries.is_empty());
}

#[tokio::test]
async fn json_export_is_masked_and_never_overwrites() {
    use vestige_ipc::ExportJson;

    let flow = Flow::start().await;
    flow.ready();
    let downloads = flow.tmp.path().join("Downloads");
    let export = |full_details: bool| {
        data::export_json_to(&flow.state(), ExportJson { full_details }, &downloads)
    };
    assert_eq!(export(false).err(), Some(IpcError::NoResults));

    flow.scan(Some(PASSWORD)).await.unwrap();
    flow.check_usernames().await.unwrap();
    flow.services_up().await;
    // The window shows the profile's username in full; the exports below stay masked.
    let shown = cmd::latest_scan(flow.state()).unwrap().unwrap();
    let profiles = shown.profiles.unwrap();
    assert!(!profiles.hits.is_empty());
    assert!(profiles.hits.iter().all(|h| h.username == USER));
    let masked = export(false).unwrap();
    let full = export(true).unwrap();
    assert!(masked.file_name.starts_with("Vestige-export-") && masked.file_name.ends_with(".json"));
    assert_ne!(masked.file_name, full.file_name, "never overwrites");

    let read = |name: &str| std::fs::read_to_string(downloads.join(name)).unwrap();
    let masked_text = read(&masked.file_name);
    let full_text = read(&full.file_name);
    for text in [&masked_text, &full_text] {
        // The full address and the username never appear as values. (The fake password is the
        // word "password", which is also a finding id; the export has no field for a password.)
        assert!(!text.contains(EMAIL), "full email in export");
        assert!(!text.contains(&format!("\"{USER}\"")));
        let value: serde_json::Value = serde_json::from_str(text).unwrap();
        assert_eq!(value["format"], "vestige-export");
        assert!(value["findings"].as_array().is_some_and(|f| !f.is_empty()));
    }
    // Profile addresses (which contain the username) only with full details.
    assert!(!masked_text.contains("\"url\""));
    assert!(full_text.contains("\"url\""));
    // Exporting sends nothing: the ledger does not grow.
    let before = data::get_ledger(flow.state()).entries.len();
    export(false).unwrap();
    assert_eq!(data::get_ledger(flow.state()).entries.len(), before);
}

/// "Check this username": no email, no profile username; every site gets an outcome (error
/// with its HTTP status, skipped with a reason); nothing is saved, every request is in the
/// ledger, and "Delete all my data" forgets the result.
#[tokio::test]
async fn one_username_checked_once_without_a_profile() {
    use vestige_core::profile::{SiteOutcome, SkipReason, UncertainReason};
    let flow = Flow::start().await;
    flow.first_run();
    let once = |name: &str| {
        cmd::check_username_once(
            flow.state(),
            UsernamePayload {
                username: name.to_owned(),
            },
        )
    };
    assert_eq!(once(USER).err(), Some(IpcError::NoticeRequired));
    cmd::accept_username_notice(flow.state()).unwrap();
    assert_eq!(once("two words").err(), Some(IpcError::InvalidUsername));

    once(USER).unwrap();
    for _ in 0..400 {
        if !cmd::username_check_status(flow.state()).running {
            break;
        }
        tokio::time::sleep(Duration::from_millis(25)).await;
    }
    let status = cmd::username_check_status(flow.state());
    assert!(!status.running && status.once);
    let scan = cmd::username_once_result(flow.state()).expect("result kept in memory");
    let outcome = |site: &str| {
        scan.results
            .iter()
            .find(|r| r.site == site)
            .map(|r| r.outcome)
    };
    assert_eq!(outcome("FoundSite"), Some(SiteOutcome::Found));
    assert_eq!(outcome("MissingSite"), Some(SiteOutcome::NotFound));
    assert_eq!(
        outcome("BlockedSite"),
        Some(SiteOutcome::Error {
            reason: UncertainReason::Blocked,
            http_status: Some(403)
        })
    );
    assert_eq!(
        outcome("HostSite"),
        Some(SiteOutcome::Skipped {
            reason: SkipReason::UsernameInHost
        }),
        "a site that is not asked is listed as skipped, never left out silently"
    );
    assert_eq!(scan.results.len(), 4);
    assert!(
        !wire(&scan.results).contains(USER),
        "the per-site list holds no username"
    );

    // Nothing saved: no latest result, no history; the three requests are in the ledger.
    assert!(cmd::latest_scan(flow.state()).unwrap().is_none());
    assert!(data::get_history(flow.state()).unwrap().entries.is_empty());
    assert_eq!(data::get_ledger(flow.state()).entries.len(), 3);

    data::delete_all_data(flow.state(), DeleteAll { confirmed: true }).unwrap();
    assert!(cmd::username_once_result(flow.state()).is_none());
}

/// Test 2 of the Simple/Advanced design: Simple by default and not yet chosen; the choice is
/// saved in the database (read back by every status read); switching sends nothing (the ledger
/// does not grow); "Delete all my data" returns to Simple and asks again.
#[tokio::test]
async fn display_mode_is_saved_sends_nothing_and_resets_with_delete_all() {
    use vestige_ipc::{DisplayMode, SetDisplayMode};
    let flow = Flow::start().await;
    flow.first_run();
    let status = cmd::app_status(flow.state());
    assert_eq!(status.display, DisplayMode::Simple, "Simple by default");
    assert!(
        !status.display_chosen,
        "the first-run question is still due"
    );

    let ledger_before = data::get_ledger(flow.state()).entries.len();
    let set = |mode| cmd::set_display_mode(flow.state(), SetDisplayMode { mode }).unwrap();
    let status = set(DisplayMode::Advanced);
    assert_eq!(status.display, DisplayMode::Advanced);
    assert!(status.display_chosen);
    // Read again from the database: kept.
    assert_eq!(cmd::app_status(flow.state()).display, DisplayMode::Advanced);
    set(DisplayMode::Simple);
    let status = cmd::app_status(flow.state());
    assert_eq!(status.display, DisplayMode::Simple);
    assert!(
        status.display_chosen,
        "Simple chosen on purpose is still a choice"
    );
    assert_eq!(
        data::get_ledger(flow.state()).entries.len(),
        ledger_before,
        "switching views makes no network request"
    );

    set(DisplayMode::Advanced);
    data::delete_all_data(flow.state(), DeleteAll { confirmed: true }).unwrap();
    let status = cmd::app_status(flow.state());
    assert_eq!(status.display, DisplayMode::Simple);
    assert!(
        !status.display_chosen,
        "asked again after Delete all my data"
    );
}

/// Simple mode v2: Bigger text is off by default, saved in the database, sends nothing, and goes
/// back to off with "Delete all my data".
#[tokio::test]
async fn bigger_text_is_saved_sends_nothing_and_resets_with_delete_all() {
    let flow = Flow::start().await;
    flow.first_run();
    assert!(!cmd::app_status(flow.state()).bigger_text, "off by default");

    let ledger_before = data::get_ledger(flow.state()).entries.len();
    let set = |enabled| cmd::set_bigger_text(flow.state(), SetFlag { enabled }).unwrap();
    assert!(set(true).bigger_text);
    assert!(
        cmd::app_status(flow.state()).bigger_text,
        "read back from the database"
    );
    assert!(!set(false).bigger_text);
    assert_eq!(
        data::get_ledger(flow.state()).entries.len(),
        ledger_before,
        "changing the text size makes no network request"
    );

    set(true);
    data::delete_all_data(flow.state(), DeleteAll { confirmed: true }).unwrap();
    assert!(
        !cmd::app_status(flow.state()).bigger_text,
        "off again after Delete all my data"
    );
}

/// Phone numbers (`docs/design/phone-lookup.md`): worked out on this computer only. Nothing is
/// sent (no request, an empty ledger), offline mode allows it, the window gets masked numbers
/// and facts (the full formats only on request), "Add to my plan" keeps step ids only, and a
/// one-off number is never kept.
#[tokio::test(flavor = "multi_thread")]
async fn phone_numbers_are_read_offline_and_never_sent() {
    use crate::commands_phone as phone;
    use vestige_core::phone::{LineType, PhoneStep};
    use vestige_ipc::{PhonePayload, PhoneRef, PhoneStepPayload};

    // NANPA's fiction range and Ofcom's drama range: never real lines.
    const NUMBER: &str = "514 555 0123";
    let flow = Flow::start().await;
    flow.ready();
    let add = |raw: &str| {
        phone::add_phone(
            flow.state(),
            PhonePayload {
                phone: raw.to_owned(),
            },
        )
    };
    assert_eq!(add("not a number").err(), Some(IpcError::InvalidPhone));
    let profile = add(NUMBER).unwrap();
    assert_eq!(profile.phones.len(), 1);
    assert_eq!(profile.phones[0].masked, "+1 ••• ••• ••23");
    assert!(!wire(&profile).contains("5550123"), "masked in the window");
    assert_eq!(add("+1 514-555-0123").err(), Some(IpcError::AlreadyAdded));
    add("+44 20 7946 0958").unwrap();

    // Nothing before Check; then the facts, also in offline mode.
    assert!(phone::phone_results(flow.state()).unwrap().is_empty());
    cmd::set_offline(flow.state(), SetFlag { enabled: true }).unwrap();
    let results = phone::check_phones(flow.state()).unwrap();
    cmd::set_offline(flow.state(), SetFlag { enabled: false }).unwrap();
    assert_eq!(results.len(), 2);
    let quebec = &results[0].facts;
    assert!(quebec.valid && quebec.read_as_plus_one);
    assert_eq!(quebec.region.as_deref(), Some("CA"));
    assert_eq!(quebec.area.as_ref().map(|a| a.fr.as_str()), Some("Québec"));
    assert_eq!(quebec.line_type, LineType::FixedLineOrMobile);
    assert_eq!(results[1].facts.region.as_deref(), Some("GB"));
    assert!(!wire(&results).contains("5550123") && !wire(&results).contains("79460958"));
    assert_eq!(phone::phone_results(flow.state()).unwrap(), results);
    // The full number only on request.
    let formats = phone::phone_formats(flow.state(), PhoneRef { id: results[0].id }).unwrap();
    assert_eq!(formats.e164, "+15145550123");

    // Nothing was sent and nothing is in the Network ledger.
    assert!(flow.requests().await.is_empty());
    assert!(data::get_ledger(flow.state()).entries.is_empty());
    // Not in the score or the history.
    assert_eq!(cmd::latest_scan(flow.state()).unwrap(), None);
    assert!(data::get_history(flow.state()).unwrap().entries.is_empty());

    // "Add to my plan": step ids only.
    for step in [
        PhoneStep::CarrierPin,
        PhoneStep::DoNotCall,
        PhoneStep::CarrierPin,
    ] {
        phone::add_phone_step(flow.state(), PhoneStepPayload { step }).unwrap();
    }
    let plan = cmd::get_action_plan(flow.state()).unwrap();
    let keys: Vec<&str> = plan.steps.iter().map(|s| s.key.as_str()).collect();
    assert_eq!(keys, ["phone:pin", "phone:dncl"]);
    let saved = cmd::with_db(&flow.state(), |db| {
        Ok(vestige_session::profile::read(
            db,
            vestige_storage::SettingKey::PlanPhoneSteps,
        ))
    })
    .unwrap();
    assert_eq!(saved.as_deref(), Some("pin,dncl"));

    // One-off: answered, never kept.
    let once = phone::check_phone_once(PhonePayload {
        phone: "+33 6 12 34 56 78".into(),
    })
    .unwrap();
    assert_eq!(once.facts.carrier.as_deref(), Some("SFR"));
    assert_eq!(cmd::get_profile(flow.state()).unwrap().phones.len(), 2);

    // The number is stored encrypted: not readable in any file of the data folder.
    let mut read = 0;
    for file in files_under(&flow.data_dir()) {
        // The instance lock file is locked while the app runs (and holds nothing).
        let Ok(bytes) = std::fs::read(&file) else {
            continue;
        };
        read += 1;
        assert!(!contains(&bytes, "5145550123"), "{}", file.display());
    }
    assert!(read > 0, "the database file was read");

    // Removal, and the cap.
    phone::remove_phone(flow.state(), PhoneRef { id: results[1].id }).unwrap();
    for n in 0..9 {
        add(&format!("514 555 01{n:02}")).unwrap_or_else(|e| panic!("{n}: {e:?}"));
    }
    assert_eq!(add("418 555 0150").err(), Some(IpcError::ProfileFull));
    assert_eq!(cmd::get_action_plan(flow.state()).unwrap().steps.len(), 2);

    // The last number removed: its plan steps go too.
    for p in cmd::get_profile(flow.state()).unwrap().phones {
        phone::remove_phone(flow.state(), PhoneRef { id: p.id }).unwrap();
    }
    assert!(cmd::get_action_plan(flow.state()).unwrap().steps.is_empty());

    // Demo mode shows the demo number, never the saved ones.
    cmd::set_demo(flow.state(), SetFlag { enabled: true }).unwrap();
    let demo = phone::check_phones(flow.state()).unwrap();
    assert_eq!(demo.len(), 1);
    assert_eq!(demo[0].facts.masked, "+1 ••• ••• ••23");
    assert!(flow.requests().await.is_empty());
}

/// Clean a file (`docs/design/metadata.md`): drops count only while the page is open; the window
/// gets names, never paths; copies go next to the originals; nothing is sent or kept; demo mode
/// uses built-in samples and writes nothing.
#[tokio::test(flavor = "multi_thread")]
async fn clean_a_file_works_on_drops_and_never_sends_or_exposes_paths() {
    use crate::commands_clean as clean;
    use vestige_ipc::{CleanRef, CleanRun};

    let flow = Flow::start().await;
    flow.ready();
    let files = tempfile::tempdir().unwrap();
    let photo = files.path().join("holiday.jpg");
    let doc = files.path().join("report.docx");
    std::fs::write(&photo, vestige_clean::samples::jpeg()).unwrap();
    std::fs::write(&doc, vestige_clean::samples::docx()).unwrap();
    let folder = files.path().join("more");
    std::fs::create_dir(&folder).unwrap();
    std::fs::write(folder.join("scan.pdf"), vestige_clean::samples::pdf()).unwrap();

    // A drop while the page is closed is ignored.
    clean::dropped(&flow.state(), vec![photo.clone()]);
    assert!(clean::clean_list(flow.state()).files.is_empty());

    clean::clean_page(flow.state(), SetFlag { enabled: true });
    clean::dropped(
        &flow.state(),
        vec![photo.clone(), doc.clone(), folder.clone()],
    );
    let list = clean::clean_list(flow.state());
    let names: Vec<&str> = list.files.iter().map(|f| f.name.as_str()).collect();
    assert_eq!(names, ["holiday.jpg", "report.docx", "scan.pdf"]);
    let wire_list = wire(&list);
    let temp_name = files
        .path()
        .file_name()
        .unwrap()
        .to_string_lossy()
        .into_owned();
    assert!(
        !wire_list.contains(&temp_name),
        "no path reaches the window"
    );
    assert!(!wire_list.contains("more"), "not even the folder name");
    assert!(list.files.iter().all(|f| {
        f.findings
            .iter()
            .any(|x| x.action == vestige_clean::Action::Remove)
    }));

    let done = clean::clean_run(
        flow.state(),
        CleanRun {
            ids: None,
            locale: "fr-CA".into(),
        },
    )
    .await
    .unwrap();
    assert!(
        done.files
            .iter()
            .all(|f| f.result.as_ref().is_some_and(|r| r.problem.is_none()))
    );
    assert!(files.path().join("holiday-nettoye.jpg").exists());
    assert!(files.path().join("report-nettoye.docx").exists());
    assert!(folder.join("scan-nettoye.pdf").exists());
    assert_eq!(
        std::fs::read(&photo).unwrap(),
        vestige_clean::samples::jpeg(),
        "original unchanged"
    );

    // Nothing was sent, nothing is in the ledger, nothing was saved.
    assert!(flow.requests().await.is_empty());
    assert!(data::get_ledger(flow.state()).entries.is_empty());
    assert_eq!(cmd::latest_scan(flow.state()).unwrap(), None);

    let after_remove = clean::clean_remove(
        flow.state(),
        CleanRef {
            id: done.files[0].id,
        },
    );
    assert_eq!(after_remove.files.len(), 2);
    // Leaving the page clears the list.
    clean::clean_page(flow.state(), SetFlag { enabled: false });
    assert!(clean::clean_list(flow.state()).files.is_empty());

    // Demo: three built-in samples, cleaned in memory, nothing written, drops ignored.
    cmd::set_demo(flow.state(), SetFlag { enabled: true }).unwrap();
    let demo = clean::clean_page(flow.state(), SetFlag { enabled: true });
    assert!(demo.demo && demo.files.len() == 3);
    clean::dropped(&flow.state(), vec![photo.clone()]);
    assert_eq!(clean::clean_list(flow.state()).files.len(), 3);
    let before: usize = std::fs::read_dir(files.path()).unwrap().count();
    let demo_done = clean::clean_run(
        flow.state(),
        CleanRun {
            ids: None,
            locale: "en-CA".into(),
        },
    )
    .await
    .unwrap();
    assert!(demo_done.files.iter().all(|f| {
        f.result
            .as_ref()
            .is_some_and(|r| r.problem.is_none() && r.name.is_none())
    }));
    assert_eq!(
        std::fs::read_dir(files.path()).unwrap().count(),
        before,
        "demo writes nothing"
    );
}

/// Traffic (`docs/design/traffic.md`): nothing is read before "Start watching", readings come
/// in while watching, nothing is sent anywhere, and Stop, demo mode, Delete all and the time
/// limit end it and drop what was watched.
#[tokio::test]
async fn traffic_reads_only_while_watching_and_sends_nothing() {
    use crate::commands_traffic::{traffic_start, traffic_status, traffic_stop};
    use vestige_ipc::{TrafficSince, TrafficStop};

    let flow = Flow::start().await;
    let reads = || {
        flow.computer_reads
            .load(std::sync::atomic::Ordering::SeqCst)
    };
    let ledger_before = data::get_ledger(flow.state()).entries.len();
    let status = |since| traffic_status(flow.state(), TrafficSince { revision: since }).unwrap();

    // Opening the tab asks for the state only: nothing is read.
    let idle = status(0);
    assert!(!idle.watching && idle.view.is_none());
    tokio::time::sleep(Duration::from_millis(100)).await;
    assert_eq!(reads(), 0, "nothing is read before Start watching");

    traffic_start(flow.state()).unwrap();
    tokio::time::sleep(Duration::from_millis(300)).await;
    let live = status(0);
    assert!(live.watching);
    let view = live.view.expect("a view while watching");
    assert!(view.overview.readings >= 3);
    assert!(view.bytes_per_program, "Linux readings carry bytes");
    assert!(!view.demo);
    assert!(reads() >= 3);
    // The same revision again: no view sent (the page polls cheaply). Readings keep coming every
    // 20 ms here, so a newer revision may answer with a view.
    let again = status(live.revision);
    assert!(again.view.is_none() || again.revision != live.revision);

    // Stop drops everything and reading stops.
    traffic_stop(flow.state()).unwrap();
    let stopped = status(0);
    assert!(!stopped.watching && stopped.view.is_none() && stopped.stopped.is_none());
    let after_stop = reads();
    tokio::time::sleep(Duration::from_millis(150)).await;
    assert_eq!(reads(), after_stop, "no reading after Stop");

    // Demo mode stops watching; watching in demo mode reads nothing real.
    traffic_start(flow.state()).unwrap();
    cmd::set_demo(flow.state(), SetFlag { enabled: true }).unwrap();
    assert!(!status(0).watching);
    let before_demo = reads();
    traffic_start(flow.state()).unwrap();
    tokio::time::sleep(Duration::from_millis(100)).await;
    assert_eq!(reads(), before_demo, "demo mode never reads the system");
    assert!(status(0).view.is_some_and(|v| v.demo));
    cmd::set_demo(flow.state(), SetFlag { enabled: false }).unwrap();

    // Delete all my data stops it too.
    traffic_start(flow.state()).unwrap();
    data::delete_all_data(flow.state(), DeleteAll { confirmed: true }).unwrap();
    assert!(!status(0).watching);

    // The time limit stops it by itself and says so.
    traffic_start(flow.state()).unwrap();
    tokio::time::sleep(Duration::from_millis(1_800)).await;
    let limit = status(0);
    assert!(!limit.watching && limit.view.is_none());
    assert_eq!(limit.stopped, Some(TrafficStop::TimeLimit));

    // This feature never sends a request.
    assert_eq!(data::get_ledger(flow.state()).entries.len(), ledger_before);
}

#[tokio::test]
async fn traffic_opt_ins_are_off_by_default_save_summaries_only_and_off_deletes() {
    use crate::commands_traffic::{
        capture_library, set_traffic_capture, set_traffic_keep_days, set_traffic_remember,
        traffic_days, traffic_start, traffic_status, traffic_stop,
    };
    use vestige_ipc::{SetDays, TrafficSince, TrafficStop};

    let flow = Flow::start().await;
    let rows = || {
        crate::commands::with_db(&flow.state(), |db| {
            Ok((db.traffic_days().unwrap(), db.traffic_known().unwrap()))
        })
        .unwrap()
    };
    let f = &flow;
    let watch = |ms| async move {
        traffic_start(f.state()).unwrap();
        tokio::time::sleep(Duration::from_millis(ms)).await;
        traffic_stop(f.state()).unwrap();
    };

    // Off by default: a watch saves nothing.
    let status = cmd::app_status(flow.state());
    assert_eq!(
        (
            status.traffic_keep_days,
            status.traffic_remember,
            status.traffic_capture
        ),
        (0, false, false)
    );
    watch(200).await;
    assert_eq!(rows(), (Vec::new(), Vec::new()));
    assert!(traffic_days(flow.state()).unwrap().days.is_empty());

    // Both on: Stop adds today's summary and the program names, nothing else.
    let status = set_traffic_keep_days(flow.state(), SetDays { days: 30 }).unwrap();
    assert_eq!(status.traffic_keep_days, 30);
    assert!(
        set_traffic_remember(flow.state(), SetFlag { enabled: true })
            .unwrap()
            .traffic_remember
    );
    watch(200).await;
    let (days, known) = rows();
    assert!(!days.is_empty() && !known.is_empty());
    for (_, json) in &days {
        for never in [
            "203.0.113",
            "198.51.100",
            "192.0.2",
            ":443",
            "socket",
            "pid",
            "path",
        ] {
            assert!(!json.contains(never), "{never} in a saved summary");
        }
    }
    let saved = traffic_days(flow.state()).unwrap();
    assert!(!saved.demo);
    assert_eq!(saved.days.len(), 1, "one day, newest first");
    // The memory is used: the view says so.
    traffic_start(flow.state()).unwrap();
    tokio::time::sleep(Duration::from_millis(100)).await;
    let view = traffic_status(flow.state(), TrafficSince { revision: 0 })
        .unwrap()
        .view
        .unwrap();
    assert!(view.overview.remembers);
    traffic_stop(flow.state()).unwrap();

    // The time limit saves too.
    set_traffic_keep_days(flow.state(), SetDays { days: 0 }).unwrap();
    set_traffic_keep_days(flow.state(), SetDays { days: 7 }).unwrap();
    assert!(rows().0.is_empty(), "off deleted every day");
    traffic_start(flow.state()).unwrap();
    tokio::time::sleep(Duration::from_millis(1_800)).await;
    let limit = traffic_status(flow.state(), TrafficSince { revision: 0 }).unwrap();
    assert_eq!(limit.stopped, Some(TrafficStop::TimeLimit));
    assert!(!rows().0.is_empty());

    // "Start again" while watching, and closing Vestige while watching, keep the watch too.
    for end in ["start again", "close"] {
        set_traffic_keep_days(flow.state(), SetDays { days: 0 }).unwrap();
        set_traffic_keep_days(flow.state(), SetDays { days: 7 }).unwrap();
        traffic_start(flow.state()).unwrap();
        tokio::time::sleep(Duration::from_millis(200)).await;
        if end == "start again" {
            traffic_start(flow.state()).unwrap();
        } else {
            crate::commands_traffic::stop_and_keep(&flow.state());
        }
        assert!(!rows().0.is_empty(), "{end} keeps the day's summary");
        traffic_stop(flow.state()).unwrap();
    }

    // Demo mode shows made-up days and saves nothing.
    let before = rows();
    cmd::set_demo(flow.state(), SetFlag { enabled: true }).unwrap();
    assert!(traffic_days(flow.state()).unwrap().demo);
    watch(150).await;
    assert_eq!(rows(), before, "demo mode saves nothing");
    cmd::set_demo(flow.state(), SetFlag { enabled: false }).unwrap();

    // Turning a switch off deletes what it kept; an unknown number of days reads as off.
    set_traffic_remember(flow.state(), SetFlag { enabled: false }).unwrap();
    assert!(rows().1.is_empty());
    let status = set_traffic_keep_days(flow.state(), SetDays { days: 12 }).unwrap();
    assert_eq!(status.traffic_keep_days, 0);
    assert!(rows().0.is_empty());

    // Expert mode: the capture opt-in is refused without a library the user installed.
    let refused = set_traffic_capture(flow.state(), SetFlag { enabled: true }).is_err();
    assert_eq!(refused, capture_library().is_none());

    // Delete all my data: everything off and gone.
    set_traffic_keep_days(flow.state(), SetDays { days: 90 }).unwrap();
    set_traffic_remember(flow.state(), SetFlag { enabled: true }).unwrap();
    watch(150).await;
    data::delete_all_data(flow.state(), DeleteAll { confirmed: true }).unwrap();
    let status = cmd::app_status(flow.state());
    assert_eq!(
        (status.traffic_keep_days, status.traffic_remember),
        (0, false)
    );
    assert_eq!(rows(), (Vec::new(), Vec::new()));
}

/// Stands in for the user's capture library in the tests (none is ever loaded here): made-up
/// packets through the real parsers and counters, every 20 ms, until told to stop. Counts its
/// runs so the tests see when capture starts and ends.
fn fake_capture(
    runs: &[std::sync::atomic::AtomicUsize; 2],
    stop: &std::sync::atomic::AtomicBool,
    tally: &std::sync::Mutex<vestige_capture::Tally>,
) {
    use std::sync::atomic::Ordering::SeqCst;
    use vestige_core::traffic::CaptureState;
    runs[0].fetch_add(1, SeqCst);
    runs[1].fetch_add(1, SeqCst);
    {
        let mut t = tally.lock().unwrap();
        t.set_local(vestige_capture::recorded::local());
        t.set_state(CaptureState::Running);
    }
    let mut tick = 0;
    while !stop.load(SeqCst) {
        let sample =
            vestige_core::traffic::demo_sample(vestige_core::connections::Os::Linux, tick, 0);
        {
            let mut t = tally.lock().unwrap();
            for f in vestige_capture::recorded::demo(&sample, tick) {
                t.add(f.link, &f.bytes);
            }
        }
        tick += 1;
        std::thread::sleep(Duration::from_millis(20));
    }
    runs[1].fetch_sub(1, SeqCst);
}

/// Expert mode: capture runs only while watching with the opt-in on, ends with Stop and the
/// time limit (the library is unloaded then), never runs in demo mode (made-up packets
/// instead), keeps counts and names only, and sends nothing.
#[tokio::test]
async fn capture_runs_only_with_the_opt_in_while_watching_and_keeps_counts_only() {
    use crate::commands_traffic::{traffic_start, traffic_status, traffic_stop};
    use std::sync::atomic::Ordering::SeqCst;
    use vestige_core::traffic::CaptureState;
    use vestige_ipc::TrafficSince;

    let flow = Flow::start().await;
    let started = || flow.capture_runs[0].load(SeqCst);
    let running = || flow.capture_runs[1].load(SeqCst);
    let ledger_before = data::get_ledger(flow.state()).entries.len();
    let view = || {
        traffic_status(flow.state(), TrafficSince { revision: 0 })
            .unwrap()
            .view
    };

    // Off by default: watching captures nothing.
    traffic_start(flow.state()).unwrap();
    tokio::time::sleep(Duration::from_millis(150)).await;
    assert_eq!(started(), 0);
    assert!(view().unwrap().capture.is_none());
    traffic_stop(flow.state()).unwrap();

    // The opt-in, set in storage here (this computer may have no library to pass the check).
    // On its own it starts nothing.
    crate::commands::with_db(&flow.state(), |db| {
        crate::commands::save(db, vestige_storage::SettingKey::TrafficCapture, "true")
    })
    .unwrap();
    tokio::time::sleep(Duration::from_millis(100)).await;
    assert_eq!(started(), 0, "the opt-in alone captures nothing");

    traffic_start(flow.state()).unwrap();
    tokio::time::sleep(Duration::from_millis(300)).await;
    assert_eq!((started(), running()), (1, 1));
    let v = view().unwrap();
    let c = v.capture.unwrap();
    assert_eq!(c.state, CaptureState::Running);
    assert!(c.packets > 0 && c.received > 0 && c.names == 7 && !c.recorded);
    assert!(
        v.programs
            .iter()
            .flat_map(|p| &p.servers)
            .any(|s| s.name.as_deref() == Some("www.example.com"))
    );

    // Stop ends capture; nothing captured is kept.
    traffic_stop(flow.state()).unwrap();
    tokio::time::sleep(Duration::from_millis(100)).await;
    assert_eq!(running(), 0, "Stop ends capture and unloads the library");
    assert!(view().is_none());

    // The time limit ends it too.
    traffic_start(flow.state()).unwrap();
    tokio::time::sleep(Duration::from_millis(1_800)).await;
    assert_eq!((started(), running()), (2, 0));

    // Demo mode never runs capture: made-up packets through the same parsers.
    cmd::set_demo(flow.state(), SetFlag { enabled: true }).unwrap();
    traffic_start(flow.state()).unwrap();
    tokio::time::sleep(Duration::from_millis(150)).await;
    assert_eq!(started(), 2);
    assert!(
        view()
            .unwrap()
            .capture
            .is_some_and(|c| c.recorded && c.names == 7)
    );
    traffic_stop(flow.state()).unwrap();

    assert_eq!(data::get_ledger(flow.state()).entries.len(), ledger_before);
}
