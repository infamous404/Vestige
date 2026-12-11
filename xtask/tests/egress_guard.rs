//! CI guard for the privacy rule: Vestige's own code can only contact the allowlisted lookup
//! hosts (XposedOrNot, the Pwned Passwords range API) and, when the user starts a username check,
//! the sites of the bundled list. The runtime allowlist lives in `vestige-providers::http::Egress`
//! (tested in `crates/providers/tests/egress.rs`); this test makes sure nothing goes around it.
//!
//! A failure here means a change needs the owner's approval before it can land.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::fs;
use std::path::{Path, PathBuf};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

/// Every `.rs` file under the given workspace-relative directories.
fn rust_files(dirs: &[&str]) -> Vec<(String, String)> {
    fn walk(dir: &Path, out: &mut Vec<PathBuf>) {
        let Ok(entries) = fs::read_dir(dir) else {
            return;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                walk(&path, out);
            } else if path.extension().is_some_and(|e| e == "rs") {
                out.push(path);
            }
        }
    }
    let mut files = Vec::new();
    for dir in dirs {
        walk(&root().join(dir), &mut files);
    }
    files
        .into_iter()
        .map(|p| {
            let rel = p
                .strip_prefix(root())
                .unwrap()
                .to_string_lossy()
                .replace('\\', "/");
            (rel, fs::read_to_string(&p).unwrap())
        })
        .collect()
}

/// Production sources of every crate (tests and examples have their own rules below).
const SOURCE_DIRS: [&str; 15] = [
    "crates/core/src",
    "crates/capture/src",
    "crates/clipboard/src",
    "crates/session/src",
    "crates/cli/src",
    "crates/i18n/src",
    "crates/providers/src",
    "crates/storage/src",
    "crates/wmn-data/src",
    "crates/remediation/src",
    "app/ipc/src",
    "app/src-tauri/src",
    "app/ui/src",
    "app/webview2/src",
    "xtask/src",
];

/// Member manifests, except the one crate allowed to talk to the network.
fn manifests_without_network() -> Vec<(String, String)> {
    [
        "crates/core",
        "crates/capture",
        "crates/clipboard",
        "crates/i18n",
        "crates/session",
        "crates/cli",
        "crates/storage",
        "crates/wmn-data",
        "crates/remediation",
        "app/ipc",
        "app/src-tauri",
        "app/ui",
        "app/webview2",
        "xtask",
    ]
    .iter()
    .filter_map(|dir| {
        let path = root().join(dir).join("Cargo.toml");
        fs::read_to_string(&path).ok().map(|t| (dir.to_string(), t))
    })
    .collect()
}

#[test]
fn only_the_providers_crate_has_network_dependencies() {
    const NETWORK_CRATES: [&str; 18] = [
        "reqwest",
        "ureq",
        "hyper",
        "hyper-util",
        "isahc",
        "surf",
        "curl",
        "attohttpc",
        "h2",
        "quinn",
        "tungstenite",
        "tokio-tungstenite",
        "async-tungstenite",
        "tauri-plugin-http",
        "tauri-plugin-updater",
        "tauri-plugin-websocket",
        "tauri-plugin-upload",
        "tauri-plugin-opener",
    ];
    for (dir, manifest) in manifests_without_network() {
        for line in manifest.lines() {
            let name = line
                .split(['=', '.', ' '])
                .next()
                .unwrap_or_default()
                .trim();
            assert!(
                !NETWORK_CRATES.contains(&name),
                "{dir}/Cargo.toml depends on `{name}`: only crates/providers may use the network"
            );
            assert!(
                !(name == "tokio" && line.contains("\"net\"")),
                "{dir}/Cargo.toml enables tokio's `net` feature"
            );
            assert!(
                !name.starts_with("tauri-plugin-shell"),
                "{dir}/Cargo.toml adds the shell plugin (can open URLs)"
            );
        }
    }
}

#[test]
fn http_clients_are_only_built_in_the_polite_client() {
    for (file, text) in rust_files(&SOURCE_DIRS) {
        let builds_client = text.contains("Client::builder")
            || text.contains("ClientBuilder")
            || text.contains("reqwest::Client::new");
        if builds_client {
            assert_eq!(
                file, "crates/providers/src/http.rs",
                "{file} builds an HTTP client: use PoliteClient (it enforces the allowlist)"
            );
        }
        if text.contains("reqwest::") {
            assert!(
                file.starts_with("crates/providers/src/"),
                "{file} uses reqwest directly"
            );
        }
        for socket in ["TcpStream", "UdpSocket", "TcpListener", "tokio::net"] {
            assert!(
                !text.contains(socket),
                "{file} uses `{socket}`: no raw sockets"
            );
        }
    }
}

#[test]
fn the_ui_never_talks_to_the_network() {
    const FORBIDDEN: [&str; 8] = [
        "fetch_with",
        ".fetch(",
        "send_beacon",
        "WebSocket",
        "EventSource",
        "XmlHttpRequest",
        "HtmlImageElement",
        "window.open",
    ];
    for (file, text) in rust_files(&["app/ui/src"]) {
        for bad in FORBIDDEN {
            assert!(
                !text.contains(bad),
                "{file} uses `{bad}`: the UI only talks to Vestige's backend over IPC"
            );
        }
    }
    let ui = fs::read_to_string(root().join("app/ui/Cargo.toml")).unwrap();
    for feature in [
        "\"Request\"",
        "\"Response\"",
        "\"WebSocket\"",
        "\"EventSource\"",
        "\"XmlHttpRequest\"",
    ] {
        assert!(!ui.contains(feature), "app/ui enables web-sys {feature}");
    }
}

#[test]
fn the_production_csp_allows_no_remote_origin() {
    let conf = fs::read_to_string(root().join("app/src-tauri/tauri.conf.json")).unwrap();
    let csp_line = conf
        .lines()
        .find(|l| l.trim_start().starts_with("\"csp\""))
        .expect("a CSP is set");
    assert!(
        csp_line.contains("connect-src 'self' ipc: http://ipc.localhost;"),
        "connect-src must stay IPC-only: {csp_line}"
    );
    for remote in ["https:", "http://*", "wss:", "ws:", "*;"] {
        assert!(
            !csp_line.contains(remote),
            "CSP allows a remote origin ({remote}): {csp_line}"
        );
    }
    assert!(!conf.contains("dangerousRemoteDomainIpcAccess"));
}

/// Hosts that may appear as literals in production code. Only the first group is ever contacted
/// (and only through the runtime allowlist); the rest are shown as text or are local.
const LITERAL_HOSTS: [&str; 15] = [
    // Contacted: the lookup APIs and the optional HIBP API (user's own key only).
    "api.xposedornot.com",
    "api.pwnedpasswords.com",
    "haveibeenpwned.com",
    // Attribution and licence links, shown as text, never fetched.
    "xposedornot.com",
    "github.com",
    "creativecommons.org",
    // Official pages behind the phone plan steps (`PhoneStep::sources`), shown as text on My
    // plan, never fetched or opened by Vestige.
    "www.priv.gc.ca",
    "cyber.gc.ca",
    "lnnte-dncl.gc.ca",
    // My computer's "Get more detail": Npcap's official page, opened in the browser only after
    // the two-step notice (owner, 2026-12-11), never fetched by Vestige.
    "npcap.com",
    // Tauri's in-process schemes.
    "ipc.localhost",
    "tauri.localhost",
    // Fake data in demo mode and unit tests.
    "example.com",
    "provider.example.test",
    "127.0.0.1",
];

#[test]
fn no_unknown_host_appears_in_production_code() {
    for (file, text) in rust_files(&SOURCE_DIRS) {
        for (i, _) in text.match_indices("://") {
            let before = &text[..i];
            if !(before.ends_with("\"https") || before.ends_with("\"http")) {
                continue; // not a string literal URL (e.g. in a doc comment)
            }
            let host: String = text[i + 3..]
                .chars()
                .take_while(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '{' | '}'))
                .collect();
            let known = host.is_empty() // a scheme check such as `starts_with("https://")`
                || host.contains('{') // a template filled at runtime from data
                || LITERAL_HOSTS.contains(&host.as_str())
                || host.ends_with(".example.com")
                || host == "example.org"
                || host.ends_with(".example.org")
                || host.ends_with(".test");
            assert!(
                known,
                "{file}: new host literal `{host}`. Hosts are allowlisted on purpose; adding one \
                 needs the owner's approval (CLAUDE.md privacy rule)"
            );
        }
    }
}

#[test]
fn the_username_check_client_is_only_used_when_the_user_starts_a_check() {
    let commands = fs::read_to_string(root().join("app/src-tauri/src/commands.rs")).unwrap();
    let uses: Vec<usize> = commands
        .match_indices("profile_client")
        .map(|(i, _)| i)
        .collect();
    // The two commands a button starts: "Check my usernames" and "Check this username".
    let body = |name: &str| {
        let start = commands
            .find(&format!("fn {name}("))
            .unwrap_or_else(|| panic!("the {name} command exists"));
        let end = commands[start..].find("\n}\n").map(|e| start + e).unwrap();
        start..end
    };
    let allowed = [body("check_usernames"), body("check_username_once")];
    assert!(!uses.is_empty());
    for i in uses {
        assert!(
            allowed.iter().any(|range| range.contains(&i)),
            "profile_client used outside the user-triggered username-check commands"
        );
    }
    for (file, text) in rust_files(&["app/src-tauri/src"]) {
        if file.ends_with("commands.rs") || file.ends_with("state.rs") {
            continue;
        }
        assert!(
            !text.contains("profile_client"),
            "{file} uses the username-check client"
        );
    }
}
