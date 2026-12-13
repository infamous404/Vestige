//! CI guards for two workspace rules:
//!
//! 1. **Throwaway data only.** Every measurement, test and demo runs the app with a throwaway
//!    data folder, never the user's real data. xtask starts the app only through
//!    `sandbox::Sandbox::command`, and development builds never use the real folder.
//! 2. **No unsafe code**, except in `app/webview2` (the WebView2 COM calls Tauri does not
//!    expose).
//!
//! A failure here means a change needs the owner's approval before it can land.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::fs;
use std::path::{Path, PathBuf};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

fn read(rel: &str) -> String {
    fs::read_to_string(root().join(rel)).unwrap_or_else(|e| panic!("{rel}: {e}"))
}

/// The string between the first pair of quotes after `const <name>`.
fn const_value(source: &str, name: &str) -> String {
    let at = source
        .find(&format!("const {name}"))
        .unwrap_or_else(|| panic!("const {name} not found"));
    source[at..].split('"').nth(1).unwrap().to_owned()
}

#[test]
fn xtask_starts_the_app_only_with_a_throwaway_data_folder() {
    let sandbox = read("xtask/src/sandbox.rs");
    let app = read("crates/session/src/datadir.rs");
    assert_eq!(
        const_value(&sandbox, "DATA_DIR_ENV"),
        const_value(&app, "DATA_DIR_ENV"),
        "xtask and the app must agree on the variable name"
    );
    assert!(sandbox.contains(".env(DATA_DIR_ENV, &self.dir)"));

    // Every other xtask file may only start fixed tools (cargo, taskkill), never a path it
    // was given: the app's path goes through `Sandbox::command`.
    for entry in fs::read_dir(root().join("xtask/src")).unwrap().flatten() {
        let path = entry.path();
        if path.file_name().is_some_and(|n| n == "sandbox.rs") {
            continue;
        }
        // The installer test starts the NSIS installer and its uninstaller (never the app),
        // on a CI runner; it must not mention the app's executable as something to run.
        if path.file_name().is_some_and(|n| n == "installer_test.rs") {
            let text = fs::read_to_string(&path).unwrap();
            assert!(
                !text.contains("run(&exe"),
                "installer test must not start the app"
            );
            continue;
        }
        let text = fs::read_to_string(&path).unwrap();
        for (i, _) in text.match_indices("Command::new(") {
            let arg = &text[i + "Command::new(".len()..];
            assert!(
                arg.starts_with('"') || arg.starts_with("cargo()"),
                "{}: starts a program outside the sandbox: Command::new({}",
                path.display(),
                arg.chars().take(30).collect::<String>()
            );
        }
    }

    let netcheck = read("xtask/src/netcheck.rs");
    assert!(
        netcheck.contains("sandbox\n        .command(&opts.exe)")
            || netcheck.contains("sandbox.command(&opts.exe)")
    );
    assert!(netcheck.contains("RealData::snapshot()"));
    assert!(netcheck.contains("verify_unchanged()"));
    assert!(
        !netcheck.contains("WEBVIEW2_USER_DATA_FOLDER"),
        "the WebView2 profile must stay inside the throwaway data folder"
    );
}

#[test]
fn the_app_resolves_its_data_folder_through_the_guard() {
    let lib = read("app/src-tauri/src/lib.rs");
    assert!(lib.contains("datadir::resolve("));
    assert!(lib.contains("datadir::prepare("));
    // The CLI opens the same data through the same guard (real, development or throwaway).
    let cli = read("crates/cli/src/commands.rs");
    assert!(cli.contains("datadir::resolve("));
    assert!(cli.contains("datadir::prepare("));
    assert!(cli.contains("datadir::secret_store("));
    assert!(
        !cli.contains("OsKeychain"),
        "the CLI opens the OS keychain directly"
    );
    // The data folder's name is the app identifier, in Tauri's config and in the shared code.
    let conf: serde_json::Value =
        serde_json::from_str(&read("app/src-tauri/tauri.conf.json")).unwrap();
    assert_eq!(
        const_value(&read("crates/session/src/datadir.rs"), "APP_IDENTIFIER"),
        conf["identifier"].as_str().unwrap(),
        "APP_IDENTIFIER must match tauri.conf.json"
    );
    // The real keychain is only reachable through `datadir::secret_store`.
    for file in ["lib.rs", "state.rs", "commands.rs", "commands_data.rs"] {
        let text = read(&format!("app/src-tauri/src/{file}"));
        assert!(
            !text.contains("OsKeychain"),
            "{file} opens the OS keychain directly: use datadir::secret_store"
        );
    }
}

/// The two crates allowed `unsafe` code (owner's approvals, 2026-11-16 and 2026-12-06), the one
/// file in each that may hold it, and how many unsafe blocks that file may have at most.
const UNSAFE_ALLOWED: [(&str, &str, usize); 2] = [
    ("app/webview2", "app/webview2/src/lib.rs", 4),
    ("crates/capture", "crates/capture/src/pcap.rs", 8),
];

/// Every `.rs` file of Vestige's own code (build output left out).
fn rust_files(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        if path.is_dir() {
            if !matches!(name.as_str(), "target" | "dist" | "node_modules" | "gen") {
                rust_files(&path, out);
            }
        } else if name.ends_with(".rs") {
            out.push(path);
        }
    }
}

#[test]
fn unsafe_code_is_forbidden_everywhere_but_the_two_approved_files() {
    let workspace = read("Cargo.toml");
    assert!(workspace.contains("unsafe_code = \"forbid\""));

    let members: Vec<String> = workspace
        .split("members = [")
        .nth(1)
        .unwrap()
        .split(']')
        .next()
        .unwrap()
        .split(',')
        .map(|m| m.trim().trim_matches('"').to_owned())
        .filter(|m| !m.is_empty())
        .collect();
    assert!(members.len() >= 12, "{members:?}");
    // Built in pieces so this test does not find itself.
    let kw = concat!("un", "safe");
    let allow = format!("#[allow({kw}_code)]");
    for member in &members {
        let manifest = read(&format!("{member}/Cargo.toml"));
        if let Some((_, file, max)) = UNSAFE_ALLOWED.iter().find(|(m, _, _)| m == member) {
            assert!(
                manifest.contains(&format!("{kw}_code = \"deny\""))
                    && manifest.contains(&format!("{kw}_op_in_{kw}_fn = \"deny\""))
                    && manifest.contains(&format!("undocumented_{kw}_blocks = \"deny\"")),
                "{member} must keep unsafe denied by default and documented"
            );
            let source = read(file);
            let blocks = source.matches(&allow).count();
            assert_eq!(
                blocks,
                source.matches("// SAFETY:").count(),
                "every unsafe block in {file} needs a SAFETY comment"
            );
            assert!(
                blocks <= *max,
                "{file} grew: new unsafe code needs the owner's approval"
            );
        } else {
            assert!(
                manifest.contains(
                    "[lints]
workspace = true"
                ) || manifest.contains(
                    "[lints]
workspace = true"
                ),
                "{member}/Cargo.toml must use the workspace lints (unsafe_code = forbid)"
            );
        }
    }

    // A text check on every source file, so a module-level `allow` cannot slip in either.
    let patterns = [
        format!("{kw} {{"),
        format!("{kw} fn"),
        format!("{kw} impl"),
        format!("{kw} extern"),
        format!("#[{kw}("),
        format!("allow({kw}_code)"),
        format!("{kw}_code = \"allow\""),
    ];
    let mut files = Vec::new();
    for dir in ["crates", "app", "xtask"] {
        rust_files(&root().join(dir), &mut files);
    }
    assert!(files.len() > 100, "{} files", files.len());
    let allowed: Vec<PathBuf> = UNSAFE_ALLOWED
        .iter()
        .map(|(_, f, _)| root().join(f))
        .collect();
    for file in &files {
        if allowed.contains(file) {
            continue;
        }
        let text = fs::read_to_string(file).unwrap();
        for p in &patterns {
            assert!(
                !text.contains(p.as_str()),
                "{} contains `{p}`: unsafe code is allowed only in {:?}",
                file.display(),
                UNSAFE_ALLOWED.map(|(_, f, _)| f)
            );
        }
    }
    // The capture crate's other files forbid unsafe code outright.
    for file in ["packet", "dns", "tally", "recorded"] {
        let source = read(&format!("crates/capture/src/{file}.rs"));
        assert!(
            source.contains(&format!("#![forbid({kw}_code)]")),
            "crates/capture/src/{file}.rs must forbid unsafe code"
        );
    }
}

/// Rule 3, repository privacy: measurement output describes the machine it ran on, so xtask
/// writes it only under the ignored `target/` folder; and the personal-data scan runs before
/// every push (hook) and in CI, over the whole history.
#[test]
fn measurements_stay_out_of_tracked_files_and_the_privacy_scan_guards_pushes() {
    let netcheck = read("xtask/src/netcheck.rs");
    assert!(netcheck.contains(r#"Path::new("target/tmp/netcheck")"#));
    for source in ["xtask/src/netcheck.rs", "xtask/src/sandbox.rs"] {
        let text = read(source);
        for tracked in ["\"docs/", "\"README", "\"CLAUDE.md", "\"crates/", "\"app/"] {
            assert!(
                !text.contains(tracked),
                "{source} names the tracked path {tracked}: measurement output belongs in target/"
            );
        }
    }
    assert!(read("xtask/src/sandbox.rs").contains(r#"Path::new("target/tmp")"#));
    let ignore = read(".gitignore");
    for pattern in [
        "/target/",
        "netlog*.json",
        "*.pcap",
        "*.dmp",
        "*.db",
        "*.pdf",
    ] {
        assert!(
            ignore.lines().any(|l| l.trim() == pattern),
            ".gitignore lacks {pattern}"
        );
    }
    assert!(read(".githooks/pre-push").contains("cargo xtask privacy-scan --history"));
    let ci = read(".github/workflows/ci.yml");
    assert!(ci.contains("cargo xtask privacy-scan --history"));
    assert!(ci.contains("fetch-depth: 0"));
}

/// Only `app/src-tauri/src/open_link.rs` may start another program (the browser, for a
/// best-practices link the user clicked). Anything else that runs a process needs review.
#[test]
fn only_the_link_opener_starts_programs() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let mut offenders = Vec::new();
    let mut stack = vec![root.join("app"), root.join("crates")];
    while let Some(dir) = stack.pop() {
        let Ok(entries) = std::fs::read_dir(&dir) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            let name = path
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or_default();
            if path.is_dir() {
                if !matches!(name, "target" | "dist" | "node_modules" | "gen" | "data") {
                    stack.push(path);
                }
                continue;
            }
            if path.extension().and_then(|e| e.to_str()) != Some("rs") {
                continue;
            }
            let text = std::fs::read_to_string(&path).unwrap_or_default();
            let starts = ["Command::new", "process::Command"]
                .iter()
                .any(|needle| text.contains(needle));
            let rel = path
                .strip_prefix(&root)
                .unwrap_or(&path)
                .to_string_lossy()
                .replace('\\', "/");
            // The CLI's end-to-end test starts the `vestige` binary itself, with commands that
            // never open storage (help, version, a usage error).
            let cli_test = rel == "crates/cli/tests/cli.rs"
                && text.matches("Command::new(").count()
                    == text.matches("Command::new(bin)").count();
            if starts && rel != "app/src-tauri/src/open_link.rs" && !cli_test {
                offenders.push(rel);
            }
        }
    }
    assert!(
        offenders.is_empty(),
        "these files start programs: {offenders:?}"
    );
}

/// The HTTP client's test resolver (`HttpConfig::loopback_names`) is set only by test code: in
/// the app every name goes through the normal resolver and the egress allowlist.
#[test]
fn only_tests_set_the_loopback_resolver() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let mut offenders = Vec::new();
    let mut stack = vec![root.join("app"), root.join("crates")];
    while let Some(dir) = stack.pop() {
        let Ok(entries) = std::fs::read_dir(&dir) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            let name = path
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or_default();
            if path.is_dir() {
                if !matches!(name, "target" | "dist" | "node_modules" | "gen" | "data") {
                    stack.push(path);
                }
                continue;
            }
            if path.extension().and_then(|e| e.to_str()) != Some("rs") {
                continue;
            }
            let rel = path
                .strip_prefix(&root)
                .unwrap_or(&path)
                .to_string_lossy()
                .replace('\\', "/");
            let text = std::fs::read_to_string(&path).unwrap_or_default();
            let is_test = rel.contains("/tests/") || rel == "app/src-tauri/src/flow_tests.rs";
            if text.contains("loopback_names") && !is_test && rel != "crates/providers/src/http.rs"
            {
                offenders.push(rel);
            }
        }
    }
    assert!(
        offenders.is_empty(),
        "only tests may set the loopback resolver: {offenders:?}"
    );
    // In the client itself, the default is empty and the resolver is installed only when set.
    let http = read("crates/providers/src/http.rs");
    assert!(http.contains("loopback_names: Vec::new(),"));
    assert!(http.contains("if !config.loopback_names.is_empty() {"));
}

/// Shared builds go through `cargo xtask release` (no traces of the build machine, built files
/// scanned); the release workflow also writes checksums, an SBOM and a provenance attestation.
#[test]
fn the_release_workflow_builds_through_xtask_release() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let wf = std::fs::read_to_string(root.join(".github/workflows/release.yml")).unwrap();
    assert!(wf.contains("cargo xtask release"));
    assert!(!wf.contains("cargo tauri build"), "use cargo xtask release");
    for needed in [
        "cargo xtask checksums",
        "cargo xtask release --auditable",
        "cargo xtask sbom",
        "attest-build-provenance",
        "draft: true",
        "cargo xtask release-notes",
        "body_path: dist/notes/release-notes.md",
        "rm target/sbom/xtask.cdx.json",
        "dist/sbom/vestige-sbom.zip",
        "fail_on_unmatched_files: true",
        // Fresh draft every run: older drafts for the tag deleted, a published one never touched.
        "select(.tag_name == $tag and .draft == true)",
        "select(.tag_name == $tag and .draft == false)",
    ] {
        assert!(wf.contains(needed), "release.yml lacks {needed}");
    }
    // GitHub refuses attestations on user-owned private repositories: each attestation step
    // runs only once the repository is public (re-run the release then, release checklist).
    let lines: Vec<&str> = wf.lines().collect();
    for (i, line) in lines.iter().enumerate() {
        if line.contains("uses: actions/attest-build-provenance@") {
            assert!(
                i > 0 && lines[i - 1].contains("if: ${{ !github.event.repository.private }}"),
                "release.yml: attestation must be skipped on a private repository"
            );
        }
    }
    // One fixed name per system: the READMEs link to releases/latest/download/<file>.
    for file in [
        "Vestige-Setup-x64.exe",
        "vestige_amd64.deb",
        "Vestige-x86_64.AppImage",
    ] {
        assert!(wf.contains(file), "release.yml does not publish {file}");
        for readme in ["README.md", "README.fr.md"] {
            let text = std::fs::read_to_string(root.join(readme)).unwrap();
            assert!(
                text.contains(&format!(
                    "https://github.com/infamous404/Vestige/releases/latest/download/{file}"
                )),
                "{readme} lacks the download link for {file}"
            );
        }
    }
}

/// The UI's Rust files, with their path relative to `app/ui/src`.
fn ui_files() -> Vec<(String, String)> {
    let base = root().join("app/ui/src");
    let mut out = Vec::new();
    let mut stack = vec![base.clone()];
    while let Some(dir) = stack.pop() {
        for entry in fs::read_dir(&dir).unwrap().flatten() {
            let path = entry.path();
            if path.is_dir() {
                stack.push(path);
            } else if path.extension().is_some_and(|x| x == "rs") {
                let rel = path
                    .strip_prefix(&base)
                    .unwrap()
                    .to_string_lossy()
                    .replace('\\', "/");
                out.push((rel, fs::read_to_string(&path).unwrap()));
            }
        }
    }
    assert!(out.len() > 10, "UI sources not found");
    out
}

/// The body of `fn <name>` in `src` (braces matched).
fn fn_body<'a>(src: &'a str, name: &str) -> &'a str {
    let start = src
        .find(&format!("fn {name}("))
        .unwrap_or_else(|| panic!("fn {name} exists"));
    let open = start + src[start..].find('{').unwrap();
    let mut depth = 0_usize;
    for (i, c) in src[open..].char_indices() {
        match c {
            '{' => depth += 1,
            '}' => {
                depth -= 1;
                if depth == 0 {
                    return &src[open..=open + i];
                }
            }
            _ => {}
        }
    }
    panic!("fn {name} has no end");
}

/// UI v3, batch 1 (`docs/design/ui-v3.md`): one layout for both views. Every page starts with
/// `PageFrame` (its one name as the only `h1`, the same in both views); the sidebar is one table
/// whose entries and names do not depend on the view, and only the Records group (Past checks,
/// Requests sent) is Advanced-only; "Start here" and the top-bar theme button are gone.
#[test]
fn one_layout_for_both_views() {
    const PAGES: [&str; 8] = [
        "dashboard/mod.rs",
        "plan.rs",
        "history.rs",
        "connections.rs",
        "generator.rs",
        "practices.rs",
        "ledger.rs",
        "settings.rs",
    ];
    for page in PAGES {
        let src = read(&format!("app/ui/src/pages/{page}"));
        assert!(
            src.contains("<PageFrame title=\""),
            "{page} uses the page template with a fixed title"
        );
        assert!(
            !src.contains("<h1"),
            "{page} has its own h1 (PageFrame gives the only one)"
        );
        assert!(
            !src.contains("if advanced.get() { \"nav-")
                && !src.contains("if advanced.get() { \"simple-nav-"),
            "{page} switches its name by view"
        );
    }
    let frame = read("app/ui/src/components/page.rs");
    assert!(frame.contains("<h1>") && frame.contains("page-purpose"));

    let shell = read("app/ui/src/pages/shell.rs");
    assert!(
        !shell.contains("SIMPLE_NAV"),
        "one sidebar table for both views"
    );
    assert!(
        !fn_body(&shell, "nav_button").contains("advanced"),
        "a page's name in the sidebar does not depend on the view"
    );
    let groups = &shell[shell.find("const NAV_GROUPS").unwrap()..];
    let groups = &groups[..groups.find("];").unwrap()];
    assert_eq!(
        groups.matches("        true,").count(),
        1,
        "one Advanced-only group"
    );
    let records = &groups[groups.find("\"nav-group-records\"").unwrap()..];
    assert!(
        records.contains("Page::History")
            && records.contains("Page::Ledger")
            && records.contains("true,"),
        "the Advanced-only group is Records (Past checks, Requests sent)"
    );
    assert!(
        !shell.contains("ThemeToggle"),
        "the theme is in Settings, not the top bar"
    );

    assert!(
        !root()
            .join("app/ui/src/pages/dashboard/start_here.rs")
            .exists(),
        "Start here is removed"
    );
    for (rel, src) in ui_files() {
        assert!(!src.contains("StartHere"), "{rel} still shows Start here");
    }
}

/// My computer reads nothing until asked (owner's rule, 2026-11-21). In the window: the
/// connection table and the Wi-Fi state are read only in `read_now`, which needs a `UserAsked`;
/// that proof is made only by a click, the saved "Remember my choice" setting, or the Advanced
/// auto-refresh while it is on (off by default). Nothing else in the window (Home, top bar,
/// Start here, timers) can read. In the backend: only the two My computer commands read, and the
/// country database opens on the first look, not at start. The flow test
/// `my_computer_reads_nothing_until_asked` proves the backend side by counting reads.
#[test]
fn my_computer_reads_nothing_until_asked() {
    // 1. Only `read_now` (My computer page) calls the two reads.
    for (rel, src) in ui_files() {
        for call in ["ipc::connections_snapshot", "ipc::wifi_status"] {
            let n = src.matches(call).count();
            if rel == "pages/connections.rs" {
                assert_eq!(n, 1, "{call} is called once, in read_now");
            } else {
                assert_eq!(n, 0, "{rel} must not read this computer ({call})");
            }
        }
        if rel != "ipc.rs" {
            for command in ["CONNECTIONS_SNAPSHOT", "WIFI_STATUS"] {
                assert!(!src.contains(command), "{rel} calls {command} directly");
            }
        }
    }
    let page = read("app/ui/src/pages/connections.rs");
    let read_now = fn_body(&page, "read_now");
    assert!(
        read_now.contains("ipc::connections_snapshot") && read_now.contains("ipc::wifi_status")
    );
    assert!(
        page.contains("fn read_now(\n    _asked: UserAsked,"),
        "read_now needs a UserAsked"
    );

    // 2. The proof is made only in `impl UserAsked`, in three ways.
    let impl_block = &page[page.find("impl UserAsked {").expect("impl UserAsked")..];
    let impl_block = &impl_block[..impl_block.find("\n}\n").unwrap()];
    assert_eq!(
        page.matches("Self(())").count(),
        impl_block.matches("Self(())").count(),
        "UserAsked is made only in its impl"
    );
    assert!(!page.contains("UserAsked(())") || page.matches("UserAsked(())").count() == 1);
    assert!(fn_body(&page, "clicked").contains("Self(())"));
    assert!(page.contains("fn clicked(_click: &leptos::ev::MouseEvent) -> Self"));
    assert!(fn_body(&page, "remembered").contains("computer_read_on_open"));
    assert!(fn_body(&page, "auto_refresh").contains("turned_on.then_some"));

    // 3. Every call of `read_now` passes a proof made right there, and opening the page reads
    //    only when "Remember my choice" is on.
    // Whitespace removed: rustfmt may split a call over lines.
    let calls: Vec<String> = page
        .match_indices("read_now(")
        .map(|(i, _)| &page[i..page[i..].find(')').map_or(page.len(), |e| i + e)])
        .map(|call| call.split_whitespace().collect::<String>())
        .filter(|call| !call.starts_with("read_now(_asked"))
        .collect();
    assert_eq!(
        calls.len(),
        3,
        "read_now is called from three places: {calls:?}"
    );
    for call in &calls {
        assert!(
            call.starts_with("read_now(asked") || call.starts_with("read_now(UserAsked::clicked"),
            "read_now gets a fresh proof: {call}"
        );
    }
    assert!(page.contains("if let Some(asked) = UserAsked::remembered("));
    assert!(page.contains("if let Some(asked) = UserAsked::auto_refresh("));
    assert!(
        page.contains("let auto = RwSignal::new(false);"),
        "auto-refresh is off by default"
    );
    assert!(
        page.contains("on:click=look"),
        "the button reads through the click handler"
    );

    // 4. Backend: no startup or background read, and the country database opens lazily.
    for file in [
        "commands.rs",
        "commands_data.rs",
        "commands_generator.rs",
        "commands_practices.rs",
        "export.rs",
        "lib.rs",
        "main.rs",
        "results.rs",
        "window.rs",
        "datadir.rs",
    ] {
        let src = read(&format!("app/src-tauri/src/{file}"));
        for read_call in [
            "(state.connections)",
            "(state.wifi)",
            "Geo::bundled",
            "vestige_connections::snapshot",
            "wifi::status",
        ] {
            assert!(
                !src.contains(read_call),
                "{file} reads this computer: {read_call}"
            );
        }
    }
    let state = read("app/src-tauri/src/state.rs");
    assert!(
        !state.contains("Geo::bundled()"),
        "the country database is not opened at start"
    );
    assert!(state.contains("geo: Arc::new(std::sync::OnceLock::new())"));
}

/// Traffic reads nothing before "Start watching" (`docs/design/traffic.md`, section 3). In the
/// window: `ipc::traffic_start` is called once, in `start_watching`, which needs a `WatchClick`
/// made only from a click. In the backend: only `traffic_start` makes a reader, the sampler is
/// never built at start, and the feature has no HTTP client (no network request). The flow test
/// `traffic_reads_only_while_watching_and_sends_nothing` proves it by counting reads.
#[test]
fn traffic_reads_nothing_before_start_watching() {
    for (rel, src) in ui_files() {
        let n = src.matches("ipc::traffic_start").count();
        if rel == "pages/traffic.rs" {
            assert_eq!(n, 1, "traffic_start is called once, in start_watching");
        } else {
            assert_eq!(n, 0, "{rel} must not start watching");
        }
        if rel != "ipc.rs" {
            assert!(
                !src.contains("TRAFFIC_START"),
                "{rel} calls TRAFFIC_START directly"
            );
        }
    }
    let page = read("app/ui/src/pages/traffic.rs");
    assert!(fn_body(&page, "start_watching").contains("ipc::traffic_start"));
    assert!(page.contains("fn start_watching(_click: WatchClick,"));
    assert!(page.contains("fn clicked(_click: &leptos::ev::MouseEvent) -> Self"));
    assert_eq!(
        page.matches("Self(())").count(),
        1,
        "WatchClick is made only from a click"
    );
    assert_eq!(
        page.matches("start_watching(").count(),
        2,
        "start_watching: its definition and one click handler"
    );
    assert!(page.contains("start_watching(WatchClick::clicked(&click), s)"));

    let backend = read("app/src-tauri/src/commands_traffic.rs");
    assert_eq!(
        backend.matches("(state.traffic_wiring.source)()").count(),
        1,
        "only traffic_start makes a reader"
    );
    assert!(fn_body(&backend, "traffic_start").contains("(state.traffic_wiring.source)()"));
    for forbidden in ["reqwest", "PoliteClient", "providers", "ledger"] {
        assert!(
            !backend.contains(forbidden),
            "Traffic must not send anything ({forbidden})"
        );
    }
    for file in ["state.rs", "lib.rs", "main.rs", "commands.rs"] {
        let src = read(&format!("app/src-tauri/src/{file}"));
        assert!(
            !src.contains("Sampler::new") && !src.contains("traffic_wiring.source"),
            "{file} starts reading traffic"
        );
    }
    let sampler = read("crates/connections/src/traffic.rs");
    assert!(!sampler.contains("reqwest") && !sampler.contains("tracing::"));
}

/// Expert mode: the capture library is loaded only by `vestige_capture::run`, which only the
/// production wiring calls, with the path from the standard-install check; the capture thread
/// starts only in `traffic_start` (a click), only with the opt-in on and never in demo mode,
/// and is told to stop whenever watching ends.
#[test]
fn capture_loads_the_library_only_after_the_opt_in_while_watching() {
    let backend = read("app/src-tauri/src/commands_traffic.rs");
    assert_eq!(backend.matches("vestige_capture::run(").count(), 1);
    // The path comes from the standard-install check only (whitespace ignored: rustfmt).
    let compact: String = backend.split_whitespace().collect();
    assert!(compact.contains(
        "matchvestige_connections::capture::library(){Some((_,path))=>vestige_capture::run(&path,stop,tally),"
    ));
    let start = fn_body(&backend, "traffic_start");
    assert!(start.contains(
        "!demo && with_db(&state, |db| Ok(flag(db, SettingKey::TrafficCapture))).unwrap_or(false)"
    ));
    assert!(start.contains(".filter(|_| capture_on)"));
    assert_eq!(backend.matches("traffic_wiring.capture").count(), 1);
    assert!(start.contains("traffic_wiring.capture"));
    // Every way watching ends drops the session, which tells capture to stop.
    assert!(backend.contains("impl Drop for TrafficSession"));
    assert_eq!(
        backend
            .matches("s.capture_stop.store(true, Ordering::Relaxed);")
            .count(),
        2,
        "the time limit and a failed reading stop capture too"
    );
    for dir in ["app/src-tauri/src", "crates/cli/src", "crates/session/src"] {
        for entry in fs::read_dir(root().join(dir)).unwrap() {
            let path = entry.unwrap().path();
            let name = path.file_name().unwrap().to_string_lossy().into_owned();
            if name == "commands_traffic.rs" || name == "flow_tests.rs" {
                continue;
            }
            let text = fs::read_to_string(&path).unwrap_or_default();
            assert!(
                !text.contains("vestige_capture::run") && !text.contains("libloading"),
                "{dir}/{name} must not load the capture library"
            );
        }
    }
    // The library path: absolute, from the fixed install locations only.
    let lib = read("crates/capture/src/lib.rs");
    assert!(lib.contains("path.is_absolute()") && lib.contains("if !loadable(library)"));
    let detect = read("crates/connections/src/capture.rs");
    assert!(!detect.contains("env::var") && !detect.contains("current_dir"));
    // Metadata only: no file is written and nothing logs packet data.
    for file in [
        "lib.rs",
        "pcap.rs",
        "packet.rs",
        "dns.rs",
        "tally.rs",
        "recorded.rs",
    ] {
        let whole = read(&format!("crates/capture/src/{file}"));
        let src = whole.split("#[cfg(test)]").next().unwrap_or_default();
        for forbidden in [
            "std::fs", "File::", "tracing", "println", "eprintln", "log::",
        ] {
            assert!(!src.contains(forbidden), "capture/{file} uses {forbidden}");
        }
    }
}

/// The Firewall tab reads nothing until asked and never changes anything: `ipc::firewall_status`
/// is called once, in `look`, which needs a `FirewallClick` made only from a click; the reader
/// only reads files or settings (no command is run, nothing is written).
#[test]
fn firewall_reads_only_after_a_click_and_never_writes() {
    for (rel, src) in ui_files() {
        let n = src.matches("ipc::firewall_status").count();
        if rel == "pages/firewall.rs" {
            assert_eq!(n, 1, "firewall_status is called once, in look");
        } else {
            assert_eq!(n, 0, "{rel} must not read the firewall");
        }
    }
    let page = read("app/ui/src/pages/firewall.rs");
    assert!(fn_body(&page, "look").contains("ipc::firewall_status"));
    assert!(page.contains(
        "fn look(
    _click: FirewallClick,"
    ));
    assert_eq!(
        page.matches("Self(())").count(),
        1,
        "FirewallClick is made only from a click"
    );
    assert!(page.contains("look(FirewallClick::clicked(&ev), report, loading)"));
    let reader = read("crates/connections/src/firewall.rs");
    for forbidden in [
        "Command::new",
        "fs::write",
        "File::create",
        "OpenOptions",
        "remove_file",
    ] {
        assert!(
            !reader.contains(forbidden),
            "the firewall reader must not {forbidden}"
        );
    }
}

/// Test 3 of the Simple/Advanced design (`docs/design/simple-advanced.md`): what Simple must
/// never hide is never inside an `<AdvancedOnly>` block: warnings, notices and confirmations,
/// "approximate, never proof", "unverified" labels, incomplete-check banners, errors and their
/// reasons, score points, attributions and data sources.
#[test]
fn simple_never_hides_warnings_attributions_errors_or_points() {
    const PROTECTED_PREFIXES: [&str; 13] = [
        "notice-",
        "attribution-",
        "uncertain-",
        "skipped-",
        "error-",
        "consent-",
        "webview-notice-",
        "bp-debloat-",
        "bp-leave",
        "settings-delete-all",
        "degraded-",
        "profiles-stopped-",
        "wifi-protection-",
    ];
    const PROTECTED: [&str; 16] = [
        "sites-approximate",
        "conn-approximate",
        "card-unverified",
        "card-unverified-help",
        "step-breach-unverified",
        "why-factor-points",
        "note-factor-capped",
        "note-total-capped",
        "profiles-host-sites-on",
        "profiles-uncertain-title",
        "profiles-uncertain-help",
        "settings-export-warning",
        "settings-host-sites-warning",
        "ledger-webview-note",
        "conn-attribution",
        "generator-privacy-title",
    ];
    // `<AdvancedOnly>` hides from Simple; `<SimpleOnly>` hides from Advanced. Neither may hold
    // what both views must show.
    let mut blocks = 0;
    for (file, text) in ui_files() {
        for tag in ["AdvancedOnly", "SimpleOnly"] {
            let (open, close) = (format!("<{tag}>"), format!("</{tag}>"));
            let mut rest = text.as_str();
            while let Some(start) = rest.find(&open) {
                let after = &rest[start..];
                let end = after
                    .find(&close)
                    .unwrap_or_else(|| panic!("{file}: unclosed {open}"));
                let block = &after[..end];
                assert!(
                    !block[1..].contains(&open),
                    "{file}: nested {open} blocks are not checked; flatten them"
                );
                blocks += 1;
                for id in block.split('"').skip(1).step_by(2) {
                    let protected = PROTECTED.contains(&id)
                        || PROTECTED_PREFIXES.iter().any(|p| id.starts_with(p));
                    assert!(
                        !protected,
                        "{file}: \"{id}\" is inside {open}; both views must show it"
                    );
                }
                assert!(
                    !block.contains(".points(") && !block.contains("why-points"),
                    "{file}: score points are inside {open}"
                );
                rest = &after[end..];
            }
        }
    }
    assert!(blocks >= 15, "only {blocks} view-only blocks found");
}

/// Home is one layout for both views (`docs/design/ui-v3.md`, section 12), so the rule above
/// covers its hidden blocks; this checks it still shows what both views must show: the
/// incomplete-check notices, the attributions, Why? with the points, and the shared banners
/// (demo, offline, running check, errors).
#[test]
fn home_shows_what_both_views_must_show() {
    let home = read("app/ui/src/pages/dashboard/home.rs");
    for needed in [
        "<DegradedNotices",
        "<Attributions",
        "<WhyPanel",
        "attribution-notice",
        "simple-result-incomplete",
        "<NotCheckedBadge",
        "<ScoreGauge",
        "<Summary",
    ] {
        assert!(home.contains(needed), "Home no longer shows {needed}");
    }
    let dashboard = read("app/ui/src/pages/dashboard/mod.rs");
    for needed in [
        "demo-banner",
        "offline-banner",
        "scan-running",
        "message_id()",
    ] {
        assert!(dashboard.contains(needed), "Home lost the banner {needed}");
    }
    assert!(
        !dashboard.contains("advanced") && !dashboard.contains("<SimpleHome"),
        "Home has no view switch"
    );
    // The risk score in both views: labelled as a risk, with the level as a shape and a word.
    let gauge = read("app/ui/src/components/gauge.rs");
    assert!(gauge.contains("gauge-caption") && gauge.contains("<LevelBadge"));
    let block: String = home
        .split("<AdvancedOnly>")
        .skip(1)
        .filter_map(|part| part.split("</AdvancedOnly>").next())
        .collect();
    assert!(
        !block.contains("<ScoreGauge") && !block.contains("<Summary"),
        "the gauge and the summary show in both views"
    );
    // Why? shows every finding's points and the score number.
    let results = read("app/ui/src/pages/dashboard/results.rs");
    let why = results
        .split("pub(crate) fn WhyPanel")
        .nth(1)
        .expect("WhyPanel exists");
    assert!(why.contains("why-points") && why.contains("simple-why-score"));
}

/// Home (`docs/design/ui-v3.md`, section 12): one block holds what Vestige checks, one button
/// starts a check, no button only looks disabled (each says why, next to it), and the password
/// check lives on the Password maker, never on Home.
#[test]
fn home_has_one_check_and_says_why_it_cannot_run() {
    let dir = root().join("app/ui/src/pages/dashboard");
    let mut checks = 0;
    for entry in std::fs::read_dir(&dir).expect("dashboard folder") {
        let path = entry.expect("entry").path();
        let src = std::fs::read_to_string(&path).expect("read");
        let name = path.file_name().unwrap().to_string_lossy().to_string();
        checks += src.matches("check.run(").count();
        assert!(
            !src.contains("type=\"password\""),
            "{name}: the password check belongs on the Password maker"
        );
        for old in [
            "dashboard-new-scan",
            "profiles-check\"",
            "once-title",
            "<ProfileCard profile",
        ] {
            assert!(!src.contains(old), "{name} still has {old}");
        }
        // Every disabled control names its reason (aria-describedby) in the same tag.
        let mut rest = src.as_str();
        while let Some(i) = rest.find("disabled=") {
            let tag_start = rest[..i].rfind('<').expect("inside a tag");
            let tag_end = i + rest[i..].find('>').expect("tag end");
            let tag = &rest[tag_start..tag_end];
            assert!(
                tag.contains("aria-describedby="),
                "{name}: a button that can be disabled says why next to it:
{tag}"
            );
            rest = &rest[tag_end..];
        }
    }
    assert_eq!(checks, 1, "Home has exactly one button that starts a check");
    let info = read("app/ui/src/pages/dashboard/info.rs");
    assert!(
        info.contains("const OFFERED: [Self; 3] = [Self::Email, Self::Username, Self::Phone];")
    );
    let generator = read("app/ui/src/pages/generator.rs");
    for needed in [
        "generator-check-title",
        "profile-password-help",
        "type=\"password\"",
        "node_ref=field",
    ] {
        assert!(generator.contains(needed), "Password maker lost {needed}");
    }
}

/// Test 4: the Simple/Advanced mode is read in `display.rs` only (the root component provides
/// it); pages go through its API: `<AdvancedOnly>`, `<SimpleOnly>`, `<AdvancedOrWhileOn>` and
/// `use_advanced()` (Advanced opens rows, cards and panels). There is no page-level switch.
#[test]
fn the_display_mode_is_read_only_through_the_display_module() {
    for (file, text) in ui_files() {
        let code: String = text
            .lines()
            .filter(|l| !l.trim_start().starts_with("//"))
            .collect::<Vec<_>>()
            .join("\n");
        let allowed_ctx = matches!(file.as_str(), "display.rs" | "app.rs");
        if !allowed_ctx {
            assert!(
                !code.contains("DisplayCtx"),
                "{file} reads the display mode"
            );
            assert!(
                !code.contains("is_advanced()"),
                "{file} checks the display mode itself"
            );
            assert!(
                !code.contains(".display_chosen") || file == "ipc.rs",
                "{file} reads the first-run choice"
            );
        }
        assert!(
            !code.contains("conn-advanced-toggle") && !code.contains("\"sites-technical\""),
            "{file}: a page-level Advanced button is back; the global switch controls every page"
        );
        if !matches!(file.as_str(), "display.rs" | "app.rs" | "ipc.rs") {
            assert!(
                !code.contains("s.display") && !code.contains("status.display"),
                "{file} reads the display mode from the app status"
            );
        }
    }
}

/// Licence (owner, 2026-11-18): the code is Apache-2.0, copyright "infamous404" (handle only,
/// no real name or email). Every workspace crate declares a licence (the workspace one, or its
/// own for the data-only crates), and LICENSE and NOTICE are present. cargo-deny checks the
/// workspace crates' licences against `deny.toml` too.
#[test]
fn every_crate_has_a_licence_and_the_notice_is_present() {
    let root = root();
    let workspace = read("Cargo.toml");
    assert!(
        workspace.contains("license = \"Apache-2.0\""),
        "workspace licence"
    );
    assert!(
        workspace.contains("authors = [\"infamous404\"]"),
        "workspace authors"
    );
    assert!(
        !workspace.contains('@'),
        "no email address in the workspace manifest"
    );
    let licence = read("LICENSE");
    assert!(licence.starts_with("Apache License") && licence.contains("Version 2.0"));
    assert!(
        !root.join("LICENSE-MIT").exists(),
        "the MIT licence file is gone"
    );
    let notice = read("NOTICE");
    assert!(notice.contains("Copyright 2026 infamous404"));
    for credit in [
        "DB-IP",
        "GeoNames",
        "WhatsMyName",
        "Inter",
        "CC BY 4.0",
        "CC BY-SA 4.0",
        "libphonenumber",
        "Open Government Licence",
    ] {
        assert!(notice.contains(credit), "NOTICE lacks {credit}");
    }
    let mut manifests = Vec::new();
    for dir in ["crates", "app"] {
        for entry in fs::read_dir(root.join(dir)).unwrap().flatten() {
            let manifest = entry.path().join("Cargo.toml");
            if manifest.exists() {
                manifests.push(manifest);
            }
        }
    }
    manifests.push(root.join("xtask/Cargo.toml"));
    assert!(manifests.len() >= 14, "found {} crates", manifests.len());
    for manifest in manifests {
        let text = fs::read_to_string(&manifest).unwrap();
        let data_crate =
            text.contains("license = \"CC-BY-4.0\"") || text.contains("license = \"CC-BY-SA-4.0\"");
        assert!(
            text.contains("license.workspace = true") || data_crate,
            "{}: no licence field (use license.workspace = true)",
            manifest.display()
        );
        assert!(
            !text.contains("license = \"MIT OR Apache-2.0\""),
            "{}",
            manifest.display()
        );
    }
}

/// CI rules (owner, 2026-11-18): every action pinned to a full commit SHA, read-only
/// permissions by default, no secrets, the release workflow only on a version tag, and the CI
/// workflow never publishes anything.
#[test]
fn workflows_are_pinned_read_only_and_release_only_on_tags() {
    for name in ["ci.yml", "release.yml"] {
        let text = read(&format!(".github/workflows/{name}"));
        // Build tools: compiled from crates.io source at exact versions, never prebuilt
        // binaries (no cargo-binstall; install-action only for tools that are not build tools).
        assert!(
            !text.contains("binstall"),
            "{name}: no prebuilt build tools"
        );
        for line in text.lines().filter(|l| l.contains("run: cargo install ")) {
            assert!(line.contains("--locked"), "{name}: {line}");
            for tool in line.split_whitespace().skip(4) {
                let version = tool.split_once('@').map(|(_, v)| v).unwrap_or_default();
                assert!(
                    version.split('.').count() == 3
                        && version.split('.').all(|p| p.parse::<u32>().is_ok()),
                    "{name}: {tool} needs an exact version"
                );
            }
        }
        for tool in [
            "trunk@0.22.1",
            "tauri-cli@2.12.4",
            "wasm-bindgen-cli@0.2.130",
        ] {
            assert!(text.contains(tool), "{name}: {tool} not installed");
        }
        // Built once per system, then restored from a cache keyed on the exact versions.
        for step in ["actions/cache/restore@", "actions/cache/save@"] {
            assert!(
                text.contains(step),
                "{name}: build tools not cached ({step})"
            );
        }
        assert!(
            text.contains("key: build-tools-${{ runner.os }}-trunk@0.22.1-tauri-cli@2.12.4-wasm-bindgen-cli@0.2.130-cargo-auditable@0.7.7"),
            "{name}: build-tools cache key must name every exact version"
        );
        let mut uses = 0;
        for line in text.lines() {
            let line = line.trim_start().trim_start_matches("- ");
            if let Some(action) = line.strip_prefix("uses: ") {
                uses += 1;
                let reference = action.split_whitespace().next().unwrap_or_default();
                let sha = reference
                    .rsplit_once('@')
                    .map(|(_, r)| r)
                    .unwrap_or_default();
                assert!(
                    sha.len() == 40 && sha.bytes().all(|b| b.is_ascii_hexdigit()),
                    "{name}: `{reference}` is not pinned to a full commit SHA"
                );
                assert!(
                    action.contains("# v"),
                    "{name}: `{reference}` needs its tag in a comment"
                );
            }
        }
        assert!(uses >= 5, "{name}: only {uses} actions found");
        // The workflows cannot run before the first push: at least they must be valid YAML.
        let parsed: Result<serde_json::Value, _> = serde_saphyr::from_str(&text);
        assert!(parsed.is_ok(), "{name}: not valid YAML: {:?}", parsed.err());
        assert!(
            text.contains("\npermissions:\n  contents: read\n"),
            "{name}: top-level permissions must be read-only"
        );
        assert!(!text.contains("secrets."), "{name}: no secrets are used");
        assert!(!text.contains("pull_request_target"), "{name}");
    }
    let ci = read(".github/workflows/ci.yml");
    assert!(!ci.contains("action-gh-release") && !ci.contains("contents: write"));
    let release = read(".github/workflows/release.yml");
    let on = release
        .split("\non:\n")
        .nth(1)
        .and_then(|rest| rest.split("\n\n").next())
        .unwrap_or_default();
    assert_eq!(
        on.trim(),
        "push:\n    tags: [\"v*\"]",
        "release.yml must run only on a version tag"
    );
    assert!(release.contains("draft: true"));
    // Windows and Linux each write a SHA256SUMS.txt; the draft gets one merged file.
    assert!(
        release.contains("> dist/SHA256SUMS.txt") && release.contains("dist/SHA256SUMS.txt\n"),
        "the draft release must attach one merged SHA256SUMS.txt"
    );
}

/// Phone numbers (`docs/design/phone-lookup.md`) are worked out offline: the phone crates have
/// no network crate, every `log` macro is compiled out (rlibphonenumber traces numbers through
/// `log`), no `log` logger is ever installed, nothing logs a number, and the window's data
/// version matches the bundled data.
#[test]
fn phone_numbers_stay_offline_and_out_of_logs() {
    for manifest in ["crates/phone/Cargo.toml", "crates/phone-data/Cargo.toml"] {
        let text = read(manifest);
        for crate_name in ["reqwest", "hyper", "ureq", "vestige-providers", "tokio"] {
            assert!(
                !text.contains(crate_name),
                "{manifest} depends on {crate_name}"
            );
        }
    }
    let phone = read("crates/phone/Cargo.toml");
    assert!(phone.contains("features = [\"max_level_off\", \"release_max_level_off\"]"));
    assert!(phone.contains("rlibphonenumber = { version = \"=2.2.18\" }"));
    let lock = read("Cargo.lock");
    for logger in [
        "tracing-log",
        "env_logger",
        "simple_logger",
        "log4rs",
        "fern",
    ] {
        assert!(
            !lock.contains(&format!("name = \"{logger}\"")),
            "{logger} would print rlibphonenumber's traces"
        );
    }
    for path in [
        "crates/phone/src/lib.rs",
        "crates/session/src/profile.rs",
        "app/src-tauri/src/commands_phone.rs",
    ] {
        let src = read(path);
        for line in src.lines().filter(|l| l.contains("tracing::")) {
            assert!(
                !line.contains("phone")
                    || line.contains("(\"") && !line.contains("%") && !line.contains("?"),
                "{path}: a log line may name a number: {line}"
            );
        }
    }
    let ui = read("app/ui/src/pages/dashboard/phones.rs");
    let data = read("crates/phone-data/src/lib.rs");
    // The window's copy of the data version must follow the data crate's constants.
    let value_of = |src: &str, name: &str| {
        let marker = format!("{name}: &str = \"");
        let start = src
            .find(&marker)
            .unwrap_or_else(|| panic!("{name} missing"))
            + marker.len();
        src[start..start + src[start..].find('"').unwrap()].to_owned()
    };
    for (ui_name, data_name) in [
        ("DATA_VERSION", "LIBPHONENUMBER_VERSION"),
        ("DATA_DATE", "RELEASE_DATE"),
    ] {
        assert_eq!(
            value_of(&ui, ui_name),
            value_of(&data, data_name),
            "{ui_name}"
        );
    }
}

/// Clean a file (`docs/design/metadata.md`) is local only: the cleaner has no network crate,
/// the window has no Tauri permission (the dialog is opened from Rust), the commands never log
/// a name or a path, and copies are written only through `write_new` (temporary file, then a
/// link or rename that never replaces an existing file).
#[test]
fn clean_a_file_stays_local_and_private() {
    let manifest = read("crates/clean/Cargo.toml");
    for crate_name in [
        "reqwest",
        "hyper",
        "ureq",
        "vestige-providers",
        "tokio",
        "\nzip",
    ] {
        assert!(
            !manifest.contains(crate_name),
            "the cleaner depends on {crate_name}"
        );
    }
    assert!(manifest.contains("lopdf = { version = \"=0.47.0\", default-features = false }"));
    assert!(manifest.contains("quick-xml = { version = \"=0.42.0\", default-features = false }"));
    let capability = read("app/src-tauri/capabilities/default.json");
    assert!(
        capability.contains("\"permissions\": []"),
        "the window gets no Tauri permission"
    );
    let app = read("app/src-tauri/Cargo.toml");
    assert!(app.contains("tauri-plugin-dialog = \"=2.8.4\""));
    let commands = read("app/src-tauri/src/commands_clean.rs");
    for line in commands.lines().filter(|l| l.contains("tracing::")) {
        assert!(
            !line.contains("path")
                && !line.contains("name")
                && !line.contains('%')
                && !line.contains('?'),
            "a log line may name a file: {line}"
        );
    }
    let lib = read("crates/clean/src/lib.rs");
    assert_eq!(
        lib.matches("create_new(true)").count(),
        2,
        "two places create files, both only new ones: the temporary file and the copy used where hard links fail"
    );
    assert!(!lib.contains("File::create(") && !lib.contains("fs::rename("));
    assert!(lib.contains("std::fs::hard_link(&temp, target)"));
    for file in [
        "jpeg.rs",
        "png.rs",
        "webp.rs",
        "pdf.rs",
        "office.rs",
        "zip.rs",
        "tiff.rs",
        "xmp.rs",
    ] {
        let src = read(&format!("crates/clean/src/{file}"));
        assert!(
            !src.contains("std::fs::write") && !src.contains("File::create"),
            "{file} writes files"
        );
    }
}

/// Screenshots happen in demo mode only (owner, 2026-12-06): the screenshot script refuses to
/// take one unless the window shows this marker, which the top bar renders in demo mode only.
#[test]
fn demo_mode_shows_the_marker_the_screenshot_script_checks() {
    let shell = read("app/ui/src/pages/shell.rs");
    let marker = concat!(
        "<Show when=move || status.get().is_some_and(|s| s.demo)>\n",
        "                        <span class=\"trust-chip demo-chip\" id=\"demo-mode-chip\""
    );
    assert!(
        shell.contains(marker),
        "the marker shows exactly when demo mode is on"
    );
    for (rel, src) in ui_files() {
        let n = src.matches("demo-mode-chip").count();
        assert_eq!(
            n,
            usize::from(rel == "pages/shell.rs"),
            "{rel}: one marker only"
        );
    }
}
