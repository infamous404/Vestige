//! `docs/egress.md` is generated from the code's own allowlists, and this test fails when the
//! file and the code drift apart. So the document cannot promise a list the app does not
//! enforce, and a host cannot be added without the change showing up in a reviewed file.
//!
//! To update the file after an approved change:
//! `VESTIGE_WRITE_DOCS=1 cargo test -p vestige-providers --test egress_doc`

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::fmt::Write as _;
use std::path::PathBuf;

use vestige_core::ledger::{DataSent, Purpose};
use vestige_providers::http::{Egress, HIBP_API_HOST, LOOKUP_HOSTS};
use vestige_providers::ledger::LOOKUP_ENDPOINTS;
use vestige_providers::profiles::SiteList;

fn doc_path() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../docs/egress.md")
}

fn purpose_text(purpose: Purpose) -> &'static str {
    match purpose {
        Purpose::BreachLookup => "Breach lookup (Home, \"Check\")",
        Purpose::PasswordCheck => {
            "Password check (Password maker, \"Is my password safe?\", or the command line; optional)"
        }
        Purpose::UsernameCheck => "Username check (Home, \"Check\", or \"Check a name once\")",
    }
}

fn data_text(data: DataSent) -> &'static str {
    match data {
        DataSent::EmailAddress => "one email address per request",
        DataSent::PasswordHashPrefix => {
            "the first 5 characters of the password's SHA-1 fingerprint (never the password)"
        }
        DataSent::Username => "one username per request",
    }
}

fn generate() -> String {
    let all = SiteList::bundled().unwrap();
    let default = all.without_username_in_host();
    let (default_hosts, default_patterns) = default.egress().entries();
    let (all_hosts, all_patterns) = all.egress().entries();
    assert!(default_patterns.is_empty());
    assert_eq!(
        default_hosts, all_hosts,
        "the opt-in sites only add patterns"
    );

    let mut s = String::new();
    let _ = writeln!(s, "# Egress: every host Vestige can contact");
    let _ = writeln!(s);
    let _ = writeln!(
        s,
        "<!-- GENERATED from the allowlists in the code by crates/providers/tests/egress_doc.rs."
    );
    let _ = writeln!(
        s,
        "     Do not edit by hand: the test fails if this file and the code differ. -->"
    );
    let _ = writeln!(s);
    let _ = writeln!(
        s,
        "Vestige's own process sends requests through one client (`PoliteClient`), which refuses \
         any host that is not listed here before anything leaves the computer. Requests are only \
         made when the user starts a check, never in offline mode, and each one is shown in the \
         app's **Requests sent** page (host, time, purpose, kind of data, sizes)."
    );
    let _ = writeln!(s);
    let _ = writeln!(
        s,
        "Not covered: the window is drawn by Microsoft Edge WebView2, which can make connections \
         of its own. Those are not Vestige's requests and are outside this list; see \
         `docs/threat-model.md` for what was measured."
    );
    let _ = writeln!(s);

    let _ = writeln!(s, "## Lookup services ({})", LOOKUP_ENDPOINTS.len());
    let _ = writeln!(s);
    let _ = writeln!(s, "| Host | Purpose | Personal data sent |");
    let _ = writeln!(s, "|---|---|---|");
    for (host, purpose) in LOOKUP_ENDPOINTS {
        let _ = writeln!(
            s,
            "| `{host}` | {} | {} |",
            purpose_text(purpose),
            data_text(purpose.data_sent())
        );
    }
    let _ = writeln!(s);
    let _ = writeln!(
        s,
        "Every request also reveals the user's IP address to the host. `{HIBP_API_HOST}` (Have I \
         Been Pwned's breach API) is in the code for a future \"own API key\" option but is **not** \
         on the allowlist: Vestige cannot contact it."
    );
    let _ = writeln!(s);

    let _ = writeln!(
        s,
        "## Username check: default list ({} hosts, {} sites)",
        default_hosts.len(),
        default.sites.len()
    );
    let _ = writeln!(s);
    let _ = writeln!(
        s,
        "{}. Personal data sent: {}. Source: {} (CC BY-SA 4.0, unmodified).",
        purpose_text(Purpose::UsernameCheck),
        data_text(DataSent::Username),
        all.dataset
    );
    let _ = writeln!(s);
    for host in &default_hosts {
        let _ = writeln!(s, "- `{host}`");
    }
    let _ = writeln!(s);

    let _ = writeln!(
        s,
        "## Username check: opt-in sites ({} host patterns, {} sites)",
        all_patterns.len(),
        default.skipped.username_in_host
    );
    let _ = writeln!(s);
    let _ = writeln!(
        s,
        "**Off by default.** These sites put the username in the host name, so the DNS resolver \
         and the network see it. Vestige can only contact them after the user turns on \"Also \
         check sites that show the username in their address\" in Settings. `*` stands for the \
         username."
    );
    let _ = writeln!(s);
    for parent in &all_patterns {
        let _ = writeln!(s, "- `*.{parent}`");
    }
    s
}

#[test]
fn egress_doc_matches_the_allowlists() {
    // The lookup allowlist is exactly the documented endpoints.
    assert_eq!(
        Egress::lookups().entries().0.len(),
        LOOKUP_HOSTS.len(),
        "no duplicate lookup host"
    );
    let expected = generate();
    let path = doc_path();
    if std::env::var_os("VESTIGE_WRITE_DOCS").is_some() {
        std::fs::write(&path, &expected).unwrap();
    }
    let actual = std::fs::read_to_string(&path)
        .unwrap_or_default()
        .replace("\r\n", "\n");
    assert!(
        actual == expected,
        "docs/egress.md does not match the allowlists in the code. If the change of hosts was \
         approved by the owner, regenerate it with:\n  VESTIGE_WRITE_DOCS=1 cargo test -p \
         vestige-providers --test egress_doc"
    );
}

#[test]
fn the_doc_names_no_host_outside_the_allowlists() {
    let doc = generate();
    let all = SiteList::bundled().unwrap();
    let egress = all.egress();
    let lookups = Egress::lookups();
    for line in doc.lines().filter(|l| l.starts_with("- `")) {
        let host = line.trim_start_matches("- `").trim_end_matches('`');
        let probe = host.replace('*', "zzsampleuser");
        assert!(
            egress.allows(&probe) || lookups.allows(&probe),
            "{host} is in the document but not on an allowlist"
        );
    }
}
