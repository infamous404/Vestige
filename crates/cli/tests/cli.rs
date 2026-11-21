//! End to end: the real CLI code on a throwaway folder (keys in memory) against a local mock
//! server. Fake data only. The only tests that start the `vestige` binary itself use commands
//! that never open storage (help, version, usage errors), so no test can reach real data.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use vestige_cli::{Context, Exit, Io, Place, Wiring};
use vestige_core::connections::{Os, demo_snapshot};
use vestige_providers::http::{Egress, HttpConfig};
use vestige_providers::profiles::{self, SiteList, SitePolicy};
use vestige_providers::rate_limit::RateRule;
use vestige_storage::secrets::MemorySecretStore;
use wiremock::matchers::{method, path, path_regex};
use wiremock::{Mock, MockServer, ResponseTemplate};

/// Fake people. Never real addresses.
const EMAIL: &str = "jane.doe@example.com";
const EMAIL_2: &str = "john.roe@example.org";
/// A fake username.
const USER: &str = "zzsampleuser";
/// The fixture is the real range answer for this (famously leaked) password.
const PASSWORD: &str = "password";

const XON_FOUND: &str = include_str!("../../providers/tests/fixtures/xon_analytics_found.json");
const PWNED_RANGE: &str = include_str!("../../providers/tests/fixtures/pwned_range_5BAA6.txt");

struct Harness {
    _tmp: tempfile::TempDir,
    dir: PathBuf,
    secrets: Arc<MemorySecretStore>,
    rt: tokio::runtime::Runtime,
    server: MockServer,
}

struct Ran {
    exit: Exit,
    out: String,
    err: String,
}

impl Ran {
    fn all(&self) -> String {
        format!("{}\n{}", self.out, self.err)
    }
}

impl Harness {
    fn new() -> Self {
        let rt = tokio::runtime::Runtime::new().unwrap();
        let server = rt.block_on(MockServer::start());
        let tmp = tempfile::tempdir().unwrap();
        let harness = Self {
            dir: tmp.path().join("data"),
            _tmp: tmp,
            secrets: Arc::new(MemorySecretStore::new()),
            rt,
            server,
        };
        std::fs::create_dir_all(&harness.dir).unwrap();
        harness.services_up();
        harness
    }

    fn services_up(&self) {
        self.rt.block_on(async {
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
        });
    }

    fn services_answer(&self, status: u16) {
        self.rt.block_on(async {
            self.server.reset().await;
            Mock::given(method("GET"))
                .respond_with(ResponseTemplate::new(status))
                .mount(&self.server)
                .await;
        });
    }

    fn request_count(&self) -> usize {
        self.rt
            .block_on(self.server.received_requests())
            .unwrap_or_default()
            .len()
    }

    fn context(&self) -> Context {
        let base = url::Url::parse(&self.server.uri()).unwrap();
        let port = self.server.address().port();
        let site = |name: &str, uri: String| {
            serde_json::json!({
                "name": name, "uri_check": uri, "e_code": 200, "e_string": "class=\"profile\"",
                "m_string": "No such user", "m_code": 404, "known": ["someone"], "cat": "social"
            })
        };
        let json = serde_json::json!({ "license": [], "authors": [], "categories": [], "sites": [
            site("FoundSite", format!("http://127.0.0.1:{port}/found/{{account}}")),
            site("MissingSite", format!("http://127.0.0.1:{port}/missing/{{account}}")),
        ]});
        let sites = SiteList::parse(
            &json.to_string(),
            "WhatsMyName test",
            SitePolicy { https_only: false },
        )
        .unwrap();
        let local = |config: HttpConfig| HttpConfig {
            https_only: false,
            backoff_base: Duration::from_millis(1),
            max_retry_wait: Duration::from_millis(10),
            default_rate_rule: RateRule::UNLIMITED,
            egress: Egress::hosts(["127.0.0.1"]),
            timeout: Duration::from_secs(3),
            ..config
        };
        let profile_config = local(profiles::http_config(&sites));
        Context {
            place: Place::Open {
                dir: self.dir.clone(),
                secrets: self.secrets.clone(),
            },
            wiring: Wiring {
                lookup: local(HttpConfig::default()),
                xposedornot: Some(base.clone()),
                pwned_passwords: Some(base),
                sites: Some((sites, profile_config)),
                // Never the real connection table: a made-up snapshot.
                connections: Arc::new(|now| Ok(demo_snapshot(Os::Windows, now))),
            },
        }
    }

    fn run(&self, line: &str, stdin: &str) -> Ran {
        let args: Vec<String> = line.split_whitespace().map(str::to_owned).collect();
        let mut input = std::io::Cursor::new(stdin.as_bytes().to_vec());
        let mut out = Vec::new();
        let mut err = Vec::new();
        let exit = {
            let mut io = Io {
                stdin: &mut input,
                out: &mut out,
                err: &mut err,
            };
            vestige_cli::run(&args, &mut io, &self.context())
        };
        Ran {
            exit,
            out: String::from_utf8(out).unwrap(),
            err: String::from_utf8(err).unwrap(),
        }
    }

    /// A profile with one address, agreement given.
    fn ready(&self) {
        assert_eq!(self.run("consent", "yes\n").exit, Exit::Ok);
        assert_eq!(
            self.run("profile add-email", &format!("{EMAIL}\n")).exit,
            Exit::Ok
        );
    }
}

fn schema() -> (boon::Schemas, boon::SchemaIndex) {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/schema/vestige-export-v1.schema.json");
    let value: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    let mut schemas = boon::Schemas::new();
    let mut compiler = boon::Compiler::new();
    compiler
        .add_resource("urn:vestige:export:v1", value)
        .unwrap();
    let index = compiler
        .compile("urn:vestige:export:v1", &mut schemas)
        .unwrap();
    (schemas, index)
}

#[test]
fn help_and_version_in_both_languages() {
    let h = Harness::new();
    let en = h.run("help", "");
    assert_eq!(en.exit, Exit::Ok);
    assert!(en.out.contains("Commands:") && en.out.contains("Exit codes:"));
    for command in [
        "status",
        "profile add-email",
        "check",
        "report",
        "plan",
        "connections",
        "generate",
    ] {
        assert!(en.out.contains(command), "{command} in help");
    }
    let fr = h.run("help --lang fr", "");
    assert!(fr.out.contains("Commandes\u{a0}:") && fr.out.contains("Codes de sortie\u{a0}:"));
    let version = h.run("--version", "");
    assert_eq!(version.exit, Exit::Ok);
    assert_eq!(
        version.out.trim(),
        format!("vestige {}", env!("CARGO_PKG_VERSION"))
    );
}

#[test]
fn the_binary_reports_usage_errors_and_its_version() {
    // Commands that never open storage only: no test may start the binary on real data.
    let bin = env!("CARGO_BIN_EXE_vestige");
    let version = std::process::Command::new(bin)
        .arg("--version")
        .output()
        .unwrap();
    assert_eq!(version.status.code(), Some(0));
    let help = std::process::Command::new(bin)
        .args(["help", "--lang", "fr"])
        .output()
        .unwrap();
    assert_eq!(help.status.code(), Some(0));
    assert!(String::from_utf8_lossy(&help.stdout).contains("Commandes"));
    let bad = std::process::Command::new(bin).arg(EMAIL).output().unwrap();
    assert_eq!(bad.status.code(), Some(2));
    let err = String::from_utf8_lossy(&bad.stderr);
    assert!(
        !err.contains(EMAIL),
        "the mistyped address is never echoed: {err}"
    );
}

#[test]
fn the_profile_is_masked_unless_full_and_values_come_from_stdin() {
    let h = Harness::new();
    let added = h.run("profile add-email", &format!("{EMAIL}\n"));
    assert_eq!(added.exit, Exit::Ok, "{}", added.all());
    assert!(!added.all().contains(EMAIL), "{}", added.all());
    assert!(added.out.contains("Email 1 ("));
    h.run("profile add-email", &format!("{EMAIL_2}\n"));
    h.run("profile add-username", &format!("{USER}\n"));

    let shown = h.run("profile", "");
    assert!(
        !shown.all().contains(EMAIL) && !shown.all().contains(USER),
        "{}",
        shown.all()
    );
    assert!(shown.out.contains("Email 2 (") && shown.out.contains("Username 1 ("));

    let full = h.run("profile --full", "");
    assert!(full.out.contains(EMAIL) && full.out.contains(USER));
    assert!(
        full.out.contains("Full details are shown"),
        "warning in the text output"
    );
    assert!(
        full.err.contains("Full details are shown"),
        "and on standard error"
    );

    // Duplicates, the cap and bad values.
    assert_eq!(
        h.run("profile add-email", &format!("{EMAIL}\n")).exit,
        Exit::Usage
    );
    assert_eq!(
        h.run("profile add-email", "not-an-address\n").exit,
        Exit::Usage
    );
    assert_eq!(h.run("profile add-email", "").exit, Exit::Usage);
    // A value typed on the command line is refused and never echoed.
    let typed = h.run(&format!("profile add-email {EMAIL}"), "");
    assert_eq!(typed.exit, Exit::Usage);
    assert!(!typed.all().contains(EMAIL));

    // Removal by number, then the rest is renumbered.
    assert_eq!(h.run("profile remove-email 1", "").exit, Exit::Ok);
    assert_eq!(h.run("profile remove-email 5", "").exit, Exit::Usage);
    let after = h.run("profile --full", "");
    assert!(!after.out.contains(EMAIL) && after.out.contains(EMAIL_2));
    assert_eq!(h.run("profile remove-username 1", "").exit, Exit::Ok);
}

#[test]
fn the_profile_cap_is_ten_addresses() {
    let h = Harness::new();
    for n in 0..10 {
        let ran = h.run("profile add-email", &format!("user{n}@example.com\n"));
        assert_eq!(ran.exit, Exit::Ok);
    }
    let full = h.run("profile add-email", "user10@example.com\n");
    assert_eq!(full.exit, Exit::Usage);
}

#[test]
fn a_check_needs_agreement_and_an_address_first() {
    let h = Harness::new();
    let ran = h.run("check", "");
    assert_eq!(ran.exit, Exit::Storage, "{}", ran.all());
    assert!(ran.err.contains("vestige consent"));
    assert_eq!(h.run("consent", "no\n").exit, Exit::Storage);
    assert_eq!(h.run("consent", "yes\n").exit, Exit::Ok);
    assert_eq!(h.run("check", "").exit, Exit::Usage, "no address yet");
    assert_eq!(h.request_count(), 0, "nothing was sent");
    // French answer works too.
    let h2 = Harness::new();
    assert_eq!(h2.run("consent --lang fr", "oui\n").exit, Exit::Ok);
}

#[test]
fn a_check_end_to_end_masked_with_report_json_and_exit_codes() {
    let h = Harness::new();
    h.ready();
    let ran = h.run("check --password-stdin --lang fr", &format!("{PASSWORD}\n"));
    assert_ne!(ran.exit, Exit::Usage, "{}", ran.all());
    assert!(matches!(ran.exit, Exit::Ok), "{}", ran.all());
    assert!(!ran.all().contains(EMAIL), "{}", ran.all());
    assert!(
        !ran.all().contains(PASSWORD),
        "the password is never printed: {}",
        ran.all()
    );
    assert!(ran.out.contains("/ 100"), "score shown: {}", ran.out);
    assert!(
        ran.err.contains("Requêtes envoyées"),
        "request summary: {}",
        ran.err
    );
    assert!(h.request_count() >= 2, "breach lookup and password range");

    // The report: same content, nothing sent.
    let before = h.request_count();
    let report = h.run("report", "");
    assert_eq!(report.exit, Exit::Ok);
    assert!(report.out.contains("masked"), "masked note: {}", report.out);
    assert!(!report.out.contains(EMAIL));
    assert_eq!(h.request_count(), before, "report sends nothing");

    // --full shows the address and warns in the text and on stderr.
    let full = h.run("report --full", "");
    assert!(full.out.contains(EMAIL));
    assert!(
        full.out.contains("Full details are shown") && full.err.contains("Full details are shown")
    );

    // JSON: the app's export format, valid against its schema, masked by default.
    let json = h.run("report --json", "");
    assert_eq!(json.exit, Exit::Ok);
    assert!(!json.out.contains(EMAIL));
    let value: serde_json::Value = serde_json::from_str(&json.out).unwrap();
    let (schemas, index) = schema();
    schemas.validate(&value, index).unwrap();

    // --fail-on: the fixture's score is at least low, so `low` always fails.
    assert_eq!(h.run("report --fail-on low", "").exit, Exit::FailOn);

    // The plan.
    let plan = h.run("plan", "");
    assert_eq!(plan.exit, Exit::Ok);
    assert!(plan.out.starts_with("1. "), "{}", plan.out);
}

#[test]
fn an_incomplete_check_exits_4_and_never_says_clean() {
    let h = Harness::new();
    h.ready();
    // Nothing checked yet.
    assert_eq!(h.run("report", "").exit, Exit::Incomplete);
    // The service is down: no result, nothing saved to fall back on.
    h.services_answer(503);
    let down = h.run("check", "");
    assert_eq!(down.exit, Exit::Incomplete, "{}", down.all());
    assert!(down.out.contains("incomplete"), "{}", down.out);
    // Offline: nothing is sent at all.
    h.services_up();
    let before = h.request_count();
    let offline = h.run("check --offline", "");
    assert_eq!(offline.exit, Exit::Incomplete, "{}", offline.all());
    assert_eq!(h.request_count(), before, "offline sends nothing");
}

#[test]
fn the_username_check_needs_the_notice_and_masks_usernames() {
    let h = Harness::new();
    h.ready();
    h.run("profile add-username", &format!("{USER}\n"));
    let refused = h.run("check --usernames", "");
    assert_eq!(refused.exit, Exit::Storage, "{}", refused.all());
    assert!(refused.err.contains("--accept-notice"));
    assert!(
        refused.err.contains("Each site will see a request"),
        "the notice is shown"
    );
    assert_eq!(
        h.request_count(),
        0,
        "nothing sent before the notice is accepted"
    );

    let ran = h.run("check --usernames --accept-notice", "");
    assert_eq!(ran.exit, Exit::Ok, "{}", ran.all());
    assert!(!ran.all().contains(USER), "username masked: {}", ran.all());
    assert!(
        ran.out.contains("FoundSite"),
        "the found profile is listed: {}",
        ran.out
    );
    // Accepted once: not asked again.
    assert_eq!(h.run("check --usernames", "").exit, Exit::Ok);
    let full = h.run("report --full", "");
    assert!(
        full.out.contains(USER),
        "the profile address appears only with --full"
    );
}

#[test]
fn output_files_are_never_overwritten_without_force() {
    let h = Harness::new();
    h.ready();
    h.run("check", "");
    let file = h.dir.parent().unwrap().join("report.json");
    let file_arg = file.display().to_string();
    let first = h.run(&format!("report --json --output {file_arg}"), "");
    assert_eq!(first.exit, Exit::Ok, "{}", first.all());
    assert!(
        first.out.is_empty(),
        "written to the file, not the terminal"
    );
    std::fs::write(&file, b"keep me").unwrap();
    let again = h.run(&format!("report --json --output {file_arg}"), "");
    assert_eq!(again.exit, Exit::Usage);
    assert!(again.err.contains("--force"));
    assert_eq!(std::fs::read(&file).unwrap(), b"keep me", "untouched");
    let forced = h.run(&format!("report --json --output {file_arg} --force"), "");
    assert_eq!(forced.exit, Exit::Ok);
    assert!(
        std::fs::read_to_string(&file)
            .unwrap()
            .contains("vestige-export")
    );
}

#[test]
fn the_app_holding_the_data_gives_exit_5() {
    let h = Harness::new();
    h.ready();
    // What the open app does: it holds the database and its lock.
    let held = vestige_storage::Database::open_in_dir(&h.dir, h.secrets.as_ref()).unwrap();
    let ran = h.run("status", "");
    assert_eq!(ran.exit, Exit::Storage, "{}", ran.all());
    assert!(ran.err.contains("Close the Vestige window"), "{}", ran.err);
    drop(held);
    assert_eq!(h.run("status", "").exit, Exit::Ok);
}

#[test]
fn status_shows_counts_only() {
    let h = Harness::new();
    h.ready();
    let ran = h.run("status", "");
    assert_eq!(ran.exit, Exit::Ok);
    assert!(ran.out.contains("1 email address(es)"), "{}", ran.out);
    assert!(ran.out.contains("none yet"));
    assert!(!ran.out.contains(EMAIL));
    assert_eq!(
        h.run("status --full", "").exit,
        Exit::Usage,
        "status has nothing to unmask"
    );
}

#[test]
fn connections_hide_addresses_unless_full() {
    let h = Harness::new();
    let ran = h.run("connections", "");
    assert_eq!(ran.exit, Exit::Ok, "{}", ran.all());
    // The made-up snapshot uses documentation addresses; none may show by default.
    for range in ["192.0.2.", "198.51.100.", "203.0.113."] {
        assert!(!ran.out.contains(range), "{range} shown: {}", ran.out);
    }
    let json = h.run("connections --json", "");
    let value: serde_json::Value = serde_json::from_str(&json.out).unwrap();
    assert_eq!(value["format"], "vestige-connections");
    assert!(
        value["report"]["rows"]
            .as_array()
            .unwrap()
            .iter()
            .all(|r| r["endpoints"].as_array().unwrap().is_empty() && r["path"].is_null())
    );
    let full = h.run("connections --json --full", "");
    assert!(full.err.contains("Full details are shown"));
    assert!(full.out.contains("\"path\": \""), "folders with --full");
}

#[test]
fn generate_prints_only_the_password() {
    let h = Harness::new();
    let ran = h.run("generate --length 32 --no-symbols", "");
    assert_eq!(ran.exit, Exit::Ok);
    let password = ran.out.trim_end();
    assert_eq!(password.len(), 32);
    assert!(
        password.chars().all(|c| c.is_ascii_alphanumeric()),
        "{password}"
    );
    assert!(ran.err.is_empty());
    assert_ne!(h.run("generate", "").out, h.run("generate", "").out);
}
