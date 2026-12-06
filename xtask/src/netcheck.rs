//! `cargo xtask netcheck`: measures the outbound connections of a Vestige build, including
//! WebView2's child processes, so `docs/threat-model.md` only claims what was measured.
//!
//! What it does (Windows only):
//! 1. Starts the app with a new throwaway data folder (`VESTIGE_DATA_DIR` in
//!    `target/tmp/netcheck/`, see `sandbox.rs`): database, WebView2 profile and keys are all
//!    there or in memory, so every run starts from the same state and **the real data is never
//!    opened** (checked again after the run). Chromium's network log is on (`--log-net-log`),
//!    which names every host WebView2's network stack contacts.
//! 2. Every 250 ms, lists the app's process tree and every TCP connection those processes own
//!    (remote address, port, which process, when it was first seen). Local and loopback
//!    connections are ignored.
//! 3. After the set time, asks the app to close (like clicking the close button), then writes
//!    `target/tmp/netcheck/report.md` and prints it. The report also says where WebView2 kept
//!    its profile, which of Vestige's browser flags reached it, and whether the profile folder
//!    was deleted when the app closed.
//!
//! It does not start any lookup: it measures what the app does on its own. Run it from the
//! repository root after `cargo tauri build`:
//! `cargo xtask netcheck [--exe target/release/vestige-app.exe] [--seconds 120]`.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::fs;
use std::net::IpAddr;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::thread::sleep;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use netstat2::{AddressFamilyFlags, ProtocolFlags, ProtocolSocketInfo, TcpState, get_sockets_info};
use sysinfo::{Pid, ProcessRefreshKind, ProcessesToUpdate, RefreshKind, System, UpdateKind};

use crate::sandbox::{RealData, Sandbox};

const POLL: Duration = Duration::from_millis(250);

struct Options {
    exe: PathBuf,
    seconds: u64,
}

fn parse(args: &[String]) -> Result<Options, String> {
    let mut opts = Options {
        exe: PathBuf::from("target/release/vestige-app.exe"),
        seconds: 120,
    };
    let mut it = args.iter();
    while let Some(arg) = it.next() {
        match arg.as_str() {
            "--exe" => opts.exe = it.next().ok_or("--exe needs a path")?.into(),
            "--seconds" => {
                opts.seconds = it
                    .next()
                    .and_then(|s| s.parse().ok())
                    .ok_or("--seconds needs a number")?;
            }
            other => return Err(format!("unknown option `{other}`")),
        }
    }
    Ok(opts)
}

/// One remote endpoint seen during the run.
struct Seen {
    first_seen: Duration,
    process: String,
}

pub(crate) fn run(args: &[String]) -> Result<(), String> {
    let opts = parse(args)?;
    if !opts.exe.is_file() {
        return Err(format!(
            "{} not found: build it first with `cargo tauri build`",
            opts.exe.display()
        ));
    }
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let dir = Path::new("target/tmp/netcheck");
    let real_data = RealData::snapshot();
    let sandbox = Sandbox::new("netcheck")?;
    let netlog = dir.join(format!("netlog-{stamp}.json"));
    let netlog_abs = std::path::absolute(&netlog).map_err(|e| e.to_string())?;

    println!(
        "==> starting {} for {} s (throwaway data folder, network log on)",
        opts.exe.display(),
        opts.seconds
    );
    let mut child = sandbox
        .command(&opts.exe)
        .env(
            "WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS",
            format!(
                "--log-net-log=\"{}\" --net-log-capture-mode=Default",
                netlog_abs.display()
            ),
        )
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| format!("cannot start the app: {e}"))?;
    let root = Pid::from_u32(child.id());
    let started = Instant::now();

    let mut sys = System::new_with_specifics(
        RefreshKind::nothing().with_processes(ProcessRefreshKind::nothing()),
    )
    .map_err(|e| format!("cannot list processes: {e}"))?;
    let mut seen: BTreeMap<String, Seen> = BTreeMap::new();
    let mut tree_names: BTreeSet<String> = BTreeSet::new();
    // Command lines of the WebView2 processes (flags and folders only; nothing personal).
    let mut webview_args: BTreeSet<String> = BTreeSet::new();
    let with_cmd = ProcessRefreshKind::nothing().with_cmd(UpdateKind::OnlyIfNotSet);
    while started.elapsed() < Duration::from_secs(opts.seconds) {
        if child.try_wait().ok().flatten().is_some() {
            println!("    the app exited early");
            break;
        }
        sys.refresh_processes_specifics(ProcessesToUpdate::All, true, with_cmd);
        let tree = process_tree(&sys, root);
        tree_names.extend(tree.values().cloned());
        for pid in tree.keys().filter(|pid| **pid != root) {
            if let Some(process) = sys.process(*pid) {
                webview_args.extend(
                    process
                        .cmd()
                        .iter()
                        .map(|arg| arg.to_string_lossy().into_owned()),
                );
            }
        }
        if let Ok(sockets) = get_sockets_info(
            AddressFamilyFlags::IPV4 | AddressFamilyFlags::IPV6,
            ProtocolFlags::TCP,
        ) {
            for socket in sockets {
                let ProtocolSocketInfo::Tcp(tcp) = socket.protocol_socket_info else {
                    continue;
                };
                if tcp.state == TcpState::Listen || is_local(tcp.remote_addr) {
                    continue;
                }
                let Some((pid, name)) = socket.associated_pids.iter().find_map(|pid| {
                    let pid = Pid::from_u32(*pid);
                    tree.get(&pid).map(|name| (pid, name))
                }) else {
                    continue;
                };
                // Which WebView2 process (its `--type=`, or the main "browser" process) opened it.
                let name = if pid == root {
                    name.clone()
                } else {
                    let kind = sys
                        .process(pid)
                        .and_then(|p| {
                            p.cmd().iter().find_map(|a| {
                                let a = a.to_string_lossy();
                                let t = a.strip_prefix("--type=")?;
                                let sub = p.cmd().iter().find_map(|b| {
                                    b.to_string_lossy()
                                        .strip_prefix("--utility-sub-type=")
                                        .map(str::to_owned)
                                });
                                Some(match sub {
                                    Some(sub) => format!("{t}, {sub}"),
                                    None => t.to_owned(),
                                })
                            })
                        })
                        .unwrap_or_else(|| "browser".to_owned());
                    format!("{name} ({kind})")
                };
                let key = format!("{}:{}", tcp.remote_addr, tcp.remote_port);
                seen.entry(key).or_insert_with(|| Seen {
                    first_seen: started.elapsed(),
                    process: name,
                });
            }
        }
        sleep(POLL);
    }

    println!("==> asking the app to close");
    // Like clicking the close button (no /F), so WebView2 flushes its network log.
    let _ = Command::new("taskkill")
        .args(["/PID", &child.id().to_string()])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();
    let deadline = Instant::now() + Duration::from_secs(15);
    while Instant::now() < deadline && child.try_wait().ok().flatten().is_none() {
        sleep(POLL);
    }
    if child.try_wait().ok().flatten().is_none() {
        let _ = child.kill();
    }
    sleep(Duration::from_secs(2));

    let hosts = netlog_hosts(&netlog);
    let profile_left = sandbox.dir().join("EBWebView").exists();
    let webview = webview_facts(&webview_args, sandbox.dir(), profile_left);
    let real_data_check = real_data.verify_unchanged();
    let mut report = report(&opts, &seen, &tree_names, hosts.as_ref());
    report.push_str(&webview);
    report.push_str(match &real_data_check {
        Ok(()) => "\n- Real data folder: **unchanged** (file list, sizes and dates compared before and after).\n",
        Err(_) => "\n- Real data folder: **CHANGED DURING THE RUN** (see the error below).\n",
    });
    let path = dir.join("report.md");
    fs::write(&path, &report).map_err(|e| format!("cannot write {}: {e}", path.display()))?;
    println!("{report}");
    println!("==> report written to {}", path.display());
    // The throwaway folder and the raw log are not needed any more.
    sandbox.remove();
    let _ = fs::remove_file(&netlog);
    real_data_check
}

/// The flags Vestige asks WebView2 to run with (`tauri.conf.json`), looked for on the command
/// lines of the WebView2 processes.
const EXPECTED_FLAGS: [&str; 8] = [
    "--disable-background-networking",
    "--disable-component-update",
    "--disable-domain-reliability",
    "--no-proxy-server",
    "--no-pings",
    "--disable-sync",
    "--disable-crash-reporter",
    "--metrics-recording-only",
];

/// What the WebView2 processes' command lines show: where the profile is, and which flags
/// arrived. Plus whether the profile folder was still there after the app closed.
fn webview_facts(args: &BTreeSet<String>, sandbox: &Path, profile_left: bool) -> String {
    let mut s = String::from("\n## WebView2 processes\n\n");
    let joined: Vec<String> = args.iter().map(|a| a.to_lowercase()).collect();
    let sandbox_text = sandbox.to_string_lossy().to_lowercase();
    let data_dirs: Vec<&String> = joined
        .iter()
        .filter(|a| a.contains("--user-data-dir="))
        .collect();
    let inside = !data_dirs.is_empty() && data_dirs.iter().all(|a| a.contains(&sandbox_text));
    let _ = writeln!(
        s,
        "- Profile folder (`--user-data-dir`): {}.",
        if data_dirs.is_empty() {
            "not seen on any command line"
        } else if inside {
            "inside the throwaway data folder, in every WebView2 process"
        } else {
            "**OUTSIDE the throwaway data folder**"
        }
    );
    let has = |needle: &str| joined.iter().any(|a| a.contains(needle));
    let missing: Vec<&str> = EXPECTED_FLAGS
        .iter()
        .copied()
        .filter(|flag| !has(flag))
        .collect();
    let _ = writeln!(
        s,
        "- Vestige's browser flags on the command line: {}.",
        if missing.is_empty() {
            format!("all {} present", EXPECTED_FLAGS.len())
        } else {
            format!("**missing: {}**", missing.join(", "))
        }
    );
    let _ = writeln!(
        s,
        "- Embedded WebView (`--embedded-browser-webview=1`): {}.",
        if has("--embedded-browser-webview=1") {
            "yes"
        } else {
            "not seen"
        }
    );
    let _ = writeln!(
        s,
        "- Profile folder after the app closed: {}.",
        if profile_left {
            "still there (it is deleted at the next start)"
        } else {
            "deleted at exit"
        }
    );
    s
}

/// The process and all its descendants, by pid, with their executable names.
fn process_tree(sys: &System, root: Pid) -> BTreeMap<Pid, String> {
    let mut tree = BTreeMap::new();
    if let Some(p) = sys.process(root) {
        tree.insert(root, p.name().to_string_lossy().into_owned());
    }
    let mut grew = true;
    while grew {
        grew = false;
        for (pid, process) in sys.processes() {
            if tree.contains_key(pid) {
                continue;
            }
            if process
                .parent()
                .is_some_and(|parent| tree.contains_key(&parent))
            {
                tree.insert(*pid, process.name().to_string_lossy().into_owned());
                grew = true;
            }
        }
    }
    tree
}

fn is_local(addr: IpAddr) -> bool {
    addr.is_unspecified() || addr.is_loopback()
}

/// Hosts named in Chromium's network log (requests and DNS lookups). `None` if no log was written.
fn netlog_hosts(path: &Path) -> Option<BTreeSet<String>> {
    let text = fs::read_to_string(path).ok()?;
    let mut hosts = BTreeSet::new();
    for key in ["\"url\":\"", "\"host\":\""] {
        for (i, _) in text.match_indices(key) {
            let rest = &text[i + key.len()..];
            let rest = rest
                .strip_prefix("https://")
                .or_else(|| rest.strip_prefix("http://"))
                .unwrap_or(rest);
            let host: String = rest
                .chars()
                .take_while(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-'))
                .collect();
            if host.contains('.') {
                hosts.insert(host);
            }
        }
    }
    Some(hosts)
}

fn report(
    opts: &Options,
    seen: &BTreeMap<String, Seen>,
    tree: &BTreeSet<String>,
    netlog: Option<&BTreeSet<String>>,
) -> String {
    let app_name = opts
        .exe
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    let mut s = String::new();
    let _ = writeln!(s, "# Network check");
    let _ = writeln!(s);
    let _ = writeln!(
        s,
        "- Executable: `{}`, measured for {} s with a throwaway data folder (new WebView2 profile).",
        opts.exe.display(),
        opts.seconds
    );
    let _ = writeln!(
        s,
        "- Processes in the app's tree: {}.",
        tree.iter().cloned().collect::<Vec<_>>().join(", ")
    );
    let own: Vec<_> = seen.iter().filter(|(_, v)| v.process == app_name).collect();
    let webview: Vec<_> = seen.iter().filter(|(_, v)| v.process != app_name).collect();
    let _ = writeln!(
        s,
        "- Vestige's own process: **{}** remote connection(s).",
        own.len()
    );
    let _ = writeln!(
        s,
        "- WebView2 processes: **{}** remote connection(s).",
        webview.len()
    );
    let _ = writeln!(s);
    if !seen.is_empty() {
        let _ = writeln!(s, "| Remote endpoint | First seen | Process |");
        let _ = writeln!(s, "|---|---|---|");
        for (endpoint, v) in seen {
            let _ = writeln!(
                s,
                "| {endpoint} | +{:.1} s | {} |",
                v.first_seen.as_secs_f64(),
                v.process
            );
        }
        let _ = writeln!(s);
    }
    let Some(netlog) = netlog else {
        let _ = writeln!(
            s,
            "**No Chromium network log was written**: the host names below are unknown. Re-run."
        );
        return s;
    };
    let internal_seen = netlog.contains("tauri.localhost");
    let _ = writeln!(
        s,
        "Chromium network log: captured ({}).",
        if internal_seen {
            "it shows the app loading its own page from `tauri.localhost`"
        } else {
            "but it does not show the app's own page loading: treat it as incomplete"
        }
    );
    let external: Vec<&String> = netlog
        .iter()
        .filter(|h| !matches!(h.as_str(), "ipc.localhost" | "tauri.localhost"))
        .collect();
    let _ = writeln!(
        s,
        "Chromium network log: {} host(s) besides Vestige's own `ipc.localhost` / `tauri.localhost`{}",
        external.len(),
        if external.is_empty() { "." } else { ":" }
    );
    for h in external {
        let _ = writeln!(s, "- {h}");
    }
    let _ = writeln!(s);
    let _ = writeln!(
        s,
        "Connections made outside Chromium's network stack do not appear in its log; the TCP \
         table above catches them, but only their address, not their host name."
    );
    s
}
