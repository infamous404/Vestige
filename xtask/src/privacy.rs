//! `cargo xtask privacy-scan`: nothing about the person who builds Vestige, or their machine,
//! may end up in the repository or in a build.
//!
//! - `privacy-scan` scans every tracked file.
//! - `privacy-scan --history` also scans every file of every commit of every branch, and the
//!   commit messages and identities (run by the pre-push hook and in CI).
//! - `privacy-scan --files <path>...` scans built files (executables, installers, wasm) for
//!   the local user name, computer name and absolute build paths, as text and as UTF-16.
//!   Linux packages are unpacked first and every file inside is scanned (a `.deb` with
//!   `dpkg-deb -x`, an AppImage's squashfs with `unsquashfs`, nothing from the package is
//!   run); their contents are
//!   compressed, so scanning the package bytes alone would always say "clean". A package that
//!   cannot be unpacked is an error, never "clean".
//!
//! What it looks for: the local user and computer names and home/repository paths (read from
//! the environment at run time, never written anywhere), absolute user paths, public and
//! local-network IP addresses (documentation ranges and loopback are fine), MAC addresses,
//! email addresses outside the reserved example domains, API key formats, and Windows
//! edition/build details. Third-party data is scanned too; the few known-public exceptions
//! are listed in [`ALLOWED`] with a reason.

use std::collections::HashSet;
use std::io::{Read as _, Write as _};
use std::net::{Ipv4Addr, Ipv6Addr};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

/// Exceptions: (path prefix, exact text, reason). Keep this list short and explained.
const ALLOWED: &[(&str, &str, &str)] = &[
    // The test that guards the real-data folder uses this made-up Windows path on purpose.
    (
        "app/src-tauri/src/datadir.rs",
        r"C:\Users\sample",
        "made-up user",
    ),
];

/// Email domains reserved for examples (RFC 2606 / 6761) and the project's own public
/// addresses. Anything else is reported.
const EMAIL_DOMAINS_OK: &[&str] = &[
    "example.com",
    "example.org",
    "example.net",
    ".example",
    ".test",
    ".invalid",
    ".localhost",
];
const EMAILS_OK: &[&str] = &["noreply@anthropic.com"];

/// Third-party place-name data pinned by checksum (libphonenumber's geocoding files, thousands
/// of town names). There, as in a built file, the local user name counts only inside a path: a
/// first name is also part of many real place names. Every other check still applies.
const PLACE_NAME_DATA: &str = "crates/phone-data/data/";

/// Marks a test example in this file that the scan must skip.
const FIXTURE_MARK: &str = concat!("// scan-", "fixture");

/// Author and committer emails must be GitHub "noreply" addresses (or the attribution
/// trailer's address, which only appears in messages).
const IDENTITY_SUFFIX_OK: &str = "@users.noreply.github.com";

/// GitHub's Dependabot, exactly as it signs its own commits on `dependabot/*` branches
/// (owner, 2026-11-19). Allowed only as this exact identity, never by pattern: author
/// `DEPENDABOT_AUTHOR`, committer `DEPENDABOT_COMMITTER` (GitHub's web committer, accepted only
/// on a commit whose author is Dependabot), and the one sign-off line `DEPENDABOT_SIGN_OFF`.
/// Every other part of such a commit's message is still scanned.
const DEPENDABOT_AUTHOR: (&str, &str) = (
    "dependabot[bot]",
    "49699333+dependabot[bot]@users.noreply.github.com",
);
const DEPENDABOT_COMMITTER: (&str, &str) = ("GitHub", "noreply@github.com"); // scan-fixture
const DEPENDABOT_SIGN_OFF: &str = "Signed-off-by: dependabot[bot] <support@github.com>"; // scan-fixture

#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Finding {
    pub(crate) kind: &'static str,
    pub(crate) line: usize,
    pub(crate) text: String,
}

/// Values that identify this machine and its user, taken from the environment.
#[derive(Default)]
pub(crate) struct LocalIdentity {
    needles: Vec<(String, &'static str)>,
    /// The public GitHub handle in the repository's git identity (from the noreply address).
    /// It is published with every commit, so text equal to it is not a finding, even where a
    /// local name overlaps it.
    public_handle: Option<String>,
}

impl LocalIdentity {
    pub(crate) fn from_env() -> Self {
        let mut needles = Vec::new();
        for (var, kind) in [
            ("USERNAME", "local user name"),
            ("USER", "local user name"),
            ("COMPUTERNAME", "computer name"),
            ("HOSTNAME", "computer name"),
        ] {
            if let Ok(value) = std::env::var(var) {
                let value = value.trim().to_owned();
                // Very short or generic names would match everywhere (CI runners: "runner").
                if value.len() >= 4 && !["runner", "root", "user", "admin"].contains(&&*value) {
                    needles.push((value, kind));
                }
            }
        }
        for var in ["USERPROFILE", "HOME", "CARGO_HOME", "RUSTUP_HOME"] {
            if let Ok(value) = std::env::var(var)
                && value.len() > 3
            {
                needles.push((value, "local absolute path"));
            }
        }
        if let Ok(dir) = std::env::current_dir() {
            needles.push((dir.display().to_string(), "repository's absolute path"));
        }
        let public_handle = git(&["config", "user.email"])
            .ok()
            .map(|out| String::from_utf8_lossy(&out).trim().to_ascii_lowercase())
            .and_then(|email| {
                let handle = email.strip_suffix(IDENTITY_SUFFIX_OK)?;
                let handle = handle.split_once('+').map_or(handle, |(_, h)| h);
                (handle.len() >= 3).then(|| handle.to_owned())
            });
        Self {
            needles,
            public_handle,
        }
    }

    /// For tests.
    #[cfg(test)]
    pub(crate) fn with(needles: &[(&str, &'static str)]) -> Self {
        Self {
            needles: needles.iter().map(|(n, k)| ((*n).to_owned(), *k)).collect(),
            public_handle: None,
        }
    }

    fn find(&self, haystack: &[u8], out: &mut Vec<&'static str>) {
        self.find_impl(haystack, out, false);
    }

    /// In built files a user name is a finding only inside a path: a first name can also be
    /// an ordinary word (compression dictionaries carry thousands of words).
    pub(crate) fn find_in_binary(&self, haystack: &[u8], out: &mut Vec<&'static str>) {
        self.find_impl(haystack, out, true);
    }

    fn find_impl(&self, haystack: &[u8], out: &mut Vec<&'static str>, binary: bool) {
        let mut lower = haystack.to_ascii_lowercase();
        if let Some(handle) = &self.public_handle {
            blank_out(&mut lower, handle.as_bytes());
            // Windows stores resource text (an executable's version info: copyright, company)
            // as UTF-16; the public handle can be there too.
            let utf16: Vec<u8> = handle.encode_utf16().flat_map(u16::to_le_bytes).collect();
            blank_out(&mut lower, &utf16);
        }
        for (needle, kind) in &self.needles {
            let variants = if binary && *kind == "local user name" {
                vec![
                    format!(r"users\{needle}"),
                    format!("users/{needle}"),
                    format!("home/{needle}"),
                ]
            } else {
                path_variants(needle)
            };
            for variant in variants {
                let ascii = variant.to_ascii_lowercase().into_bytes();
                let utf16: Vec<u8> = variant
                    .to_ascii_lowercase()
                    .encode_utf16()
                    .flat_map(u16::to_le_bytes)
                    .collect();
                if contains(&lower, &ascii) || contains(&lower, &utf16) {
                    out.push(kind);
                    break;
                }
            }
        }
    }
}

/// Overwrites every occurrence of `needle` with spaces.
fn blank_out(haystack: &mut [u8], needle: &[u8]) {
    if needle.is_empty() || haystack.len() < needle.len() {
        return;
    }
    let mut i = 0;
    while i + needle.len() <= haystack.len() {
        if &haystack[i..i + needle.len()] == needle {
            haystack[i..i + needle.len()].fill(b' ');
            i += needle.len();
        } else {
            i += 1;
        }
    }
}

/// A path as it may appear: as is, with forward slashes, with doubled backslashes.
fn path_variants(value: &str) -> Vec<String> {
    let mut v = vec![value.to_owned()];
    if value.contains('\\') {
        v.push(value.replace('\\', "/"));
        v.push(value.replace('\\', r"\\"));
    }
    v
}

fn contains(haystack: &[u8], needle: &[u8]) -> bool {
    !needle.is_empty() && haystack.windows(needle.len()).any(|w| w == needle)
}

/// Scans one text file. `path` is used for the [`ALLOWED`] exceptions.
pub(crate) fn scan_text(path: &str, text: &str, identity: &LocalIdentity) -> Vec<Finding> {
    let mut findings = Vec::new();
    for (index, line) in text.lines().enumerate() {
        // The scanner's own test examples, marked one by one; only in this file.
        if path == "xtask/src/privacy.rs" && line.trim_end().ends_with(FIXTURE_MARK) {
            continue;
        }
        let mut kinds = Vec::new();
        if path.starts_with(PLACE_NAME_DATA) {
            identity.find_in_binary(line.as_bytes(), &mut kinds);
        } else {
            identity.find(line.as_bytes(), &mut kinds);
        }
        user_paths(line, &mut kinds);
        ip_addresses(line, &mut kinds);
        mac_addresses(line, &mut kinds);
        emails(line, &mut kinds);
        secrets(line, &mut kinds);
        windows_details(line, &mut kinds);
        kinds.dedup();
        for kind in kinds {
            let allowed = ALLOWED
                .iter()
                .any(|(prefix, exact, _)| path.starts_with(prefix) && line.contains(exact));
            if !allowed {
                findings.push(Finding {
                    kind,
                    line: index + 1,
                    text: excerpt(line),
                });
            }
        }
    }
    findings
}

fn excerpt(line: &str) -> String {
    let trimmed = line.trim();
    let mut s: String = trimmed.chars().take(110).collect();
    if trimmed.chars().count() > 110 {
        s.push('…');
    }
    s
}

/// `C:\Users\<name>`, `C:/Users/<name>`, `/home/<name>`, `/Users/<name>` with a real-looking
/// name (placeholders like `<name>`, `sample` or `you` are fine).
fn user_paths(line: &str, out: &mut Vec<&'static str>) {
    const OK_NAMES: &[&str] = &[
        "sample",
        "public",
        "default",
        "you",
        "user",
        "username",
        "name",
        "runneradmin",
        "runner",
        "me",
        "example",
    ];
    let lower = line.to_ascii_lowercase();
    for marker in [r":\users\", ":/users/", r":\\users\\", "/home/", "/users/"] {
        let mut from = 0;
        while let Some(pos) = lower[from..].find(marker) {
            let start = from + pos + marker.len();
            // `/home/` and `/users/` count only at the start of a path, not inside a web
            // address like `https://example.com/users/{account}`.
            let unix = marker.starts_with('/');
            let at_path_start = from + pos == 0
                || matches!(
                    lower.as_bytes()[from + pos - 1],
                    b' ' | b'"' | b'\'' | b'`' | b'(' | b'=' | b'\t' | b'~'
                );
            if unix && !at_path_start {
                from = start;
                continue;
            }
            let name: String = lower[start..]
                .chars()
                .take_while(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-'))
                .collect();
            if !name.is_empty() && !OK_NAMES.contains(&name.as_str()) {
                out.push("absolute user path");
                return;
            }
            from = start;
        }
    }
}

fn ip_addresses(line: &str, out: &mut Vec<&'static str>) {
    // IPv4: maximal runs of digits and dots.
    for token in line.split(|c: char| !(c.is_ascii_digit() || c == '.')) {
        let token = token.trim_matches('.');
        // A network range (`40.96.0.0/12`) names no single machine.
        if token.matches('.').count() != 3 || line.contains(&format!("{token}/")) {
            continue;
        }
        let Ok(ip) = token.parse::<Ipv4Addr>() else {
            continue;
        };
        let [a, b, c, d] = ip.octets();
        let documentation = matches!((a, b, c), (192, 0, 2) | (198, 51, 100) | (203, 0, 113));
        let harmless = ip.is_loopback()
            || ip.is_unspecified()
            || ip.is_broadcast()
            || documentation
            || a == 255 // netmasks
            || (b, c, d) == (0, 0, 0); // version numbers like 6.0.0.0
        if harmless {
            continue;
        }
        out.push(if ip.is_private() || ip.is_link_local() {
            "local network IP address"
        } else {
            "public IP address"
        });
    }
    // IPv6: runs of hex digits and colons with at least 4 colons.
    for token in line.split(|c: char| !(c.is_ascii_hexdigit() || c == ':')) {
        let token = token.trim_matches(':');
        if token.matches(':').count() < 4 {
            continue;
        }
        let Ok(ip) = token.parse::<Ipv6Addr>() else {
            continue;
        };
        let first = ip.segments()[0];
        let documentation = ip.segments()[..2] == [0x2001, 0x0db8];
        if documentation {
            continue;
        }
        if (0x2000..=0x3fff).contains(&first) {
            out.push("public IP address");
        } else if first & 0xffc0 == 0xfe80 || first & 0xfe00 == 0xfc00 {
            out.push("local network IP address");
        }
    }
}

fn mac_addresses(line: &str, out: &mut Vec<&'static str>) {
    let bytes = line.as_bytes();
    if bytes.len() < 17 {
        return;
    }
    for start in 0..=bytes.len() - 17 {
        let w = &bytes[start..start + 17];
        let sep = w[2];
        if sep != b':' && sep != b'-' {
            continue;
        }
        let shape = (0..17).all(|i| {
            if i % 3 == 2 {
                w[i] == sep
            } else {
                w[i].is_ascii_hexdigit()
            }
        });
        let bounded = (start == 0
            || !bytes[start - 1].is_ascii_hexdigit() && bytes[start - 1] != sep)
            && (start + 17 == bytes.len()
                || !bytes[start + 17].is_ascii_hexdigit() && bytes[start + 17] != sep);
        if !(shape && bounded) {
            continue;
        }
        let hex: String = w
            .iter()
            .filter(|b| b.is_ascii_hexdigit())
            .map(|&b| b as char)
            .collect();
        let hex = hex.to_ascii_lowercase();
        // All zeros / all ones, and the documentation block 00-00-5E-00-53-xx (RFC 7042).
        if hex == "000000000000" || hex == "ffffffffffff" || hex.starts_with("00005e0053") {
            continue;
        }
        out.push("MAC address");
        return;
    }
}

fn emails(line: &str, out: &mut Vec<&'static str>) {
    let bytes = line.as_bytes();
    for (at, _) in line.match_indices('@') {
        let local_start = bytes[..at]
            .iter()
            .rposition(|&b| !(b.is_ascii_alphanumeric() || b"._%+-".contains(&b)))
            .map_or(0, |p| p + 1);
        let domain_end = bytes[at + 1..]
            .iter()
            .position(|&b| !(b.is_ascii_alphanumeric() || b".-".contains(&b)))
            .map_or(bytes.len(), |p| at + 1 + p);
        let local = &line[local_start..at];
        let domain = line[at + 1..domain_end].trim_end_matches('.');
        let tld_ok = domain
            .rsplit('.')
            .next()
            .is_some_and(|tld| tld.len() >= 2 && tld.chars().all(|c| c.is_ascii_alphabetic()));
        // File names like `icon@2x.png` are not addresses.
        let file_name = [".png", ".jpg", ".jpeg", ".svg", ".webp", ".gif", ".ico"]
            .iter()
            .any(|ext| domain.to_ascii_lowercase().ends_with(ext));
        if local.is_empty() || !domain.contains('.') || !tld_ok || file_name {
            continue;
        }
        let address = format!("{local}@{domain}").to_ascii_lowercase();
        let domain = domain.to_ascii_lowercase();
        let ok = EMAILS_OK.contains(&address.as_str())
            || EMAIL_DOMAINS_OK.iter().any(|d| {
                domain == d.trim_start_matches('.')
                    || domain.ends_with(d) && d.starts_with('.')
                    || domain.ends_with(&format!(".{d}"))
            });
        if !ok {
            out.push("email address");
            return;
        }
    }
}

fn secrets(line: &str, out: &mut Vec<&'static str>) {
    let has_run = |prefix: &str, min: usize, class: fn(char) -> bool| {
        line.match_indices(prefix).any(|(i, _)| {
            line[i + prefix.len()..]
                .chars()
                .take_while(|&c| class(c))
                .count()
                >= min
        })
    };
    let alnum = |c: char| c.is_ascii_alphanumeric();
    let upper_digit = |c: char| c.is_ascii_uppercase() || c.is_ascii_digit();
    let token = |c: char| c.is_ascii_alphanumeric() || c == '_' || c == '-';
    if has_run("AKIA", 16, upper_digit)
        || has_run("ghp_", 30, alnum)
        || has_run("gho_", 30, alnum)
        || has_run("github_pat_", 30, token)
        || has_run("sk-ant-", 20, token)
        || has_run("sk-", 32, alnum)
        || has_run("xoxb-", 20, token)
        || has_run("xoxp-", 20, token)
        || (line.contains(concat!("-----", "BEGIN")) && line.contains("PRIVATE KEY"))
    {
        out.push("API key or private key");
    }
}

/// Windows edition and build: they describe the machine a measurement ran on.
fn windows_details(line: &str, out: &mut Vec<&'static str>) {
    let lower = line.to_ascii_lowercase();
    let edition = ["home", "pro", "education", "enterprise"].iter().any(|e| {
        lower.contains(&format!("windows 11 {e}")) || lower.contains(&format!("windows 10 {e}"))
    });
    let words: Vec<&str> = lower
        .split(|c: char| !(c.is_ascii_alphanumeric() || c == '.'))
        .collect();
    // Feature releases are two digits, a capital H and 1 or 2; SVG paths use a small h.
    let feature_release = line.split(|c: char| !c.is_ascii_alphanumeric()).any(|w| {
        let b = w.as_bytes();
        b.len() == 4
            && b[0].is_ascii_digit()
            && b[1].is_ascii_digit()
            && b[2] == b'H'
            && matches!(b[3], b'1' | b'2')
    });
    let build = words.iter().any(|w| {
        w.strip_prefix("10.0.")
            .is_some_and(|b| b.len() == 5 && b.chars().all(|c| c.is_ascii_digit()))
    }) || words
        .windows(2)
        .any(|p| p[0] == "build" && p[1].len() == 5 && p[1].chars().all(|c| c.is_ascii_digit()));
    if edition || feature_release || build {
        out.push("Windows edition or build");
    }
}

fn git(args: &[&str]) -> Result<Vec<u8>, String> {
    let output = Command::new("git")
        .args(args)
        .output()
        .map_err(|e| format!("cannot run git: {e}"))?;
    if !output.status.success() {
        return Err(format!(
            "git {} failed: {}",
            args.join(" "),
            String::from_utf8_lossy(&output.stderr)
        ));
    }
    Ok(output.stdout)
}

/// Reads many blobs at once through `git cat-file --batch`.
fn read_blobs(ids: &[String]) -> Result<Vec<Vec<u8>>, String> {
    let mut child = Command::new("git")
        .args(["cat-file", "--batch"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .map_err(|e| format!("cannot run git: {e}"))?;
    let mut stdin = child.stdin.take().ok_or("no stdin")?;
    let input: String = ids.iter().map(|id| format!("{id}\n")).collect();
    let writer = std::thread::spawn(move || stdin.write_all(input.as_bytes()));
    let mut raw = Vec::new();
    child
        .stdout
        .take()
        .ok_or("no stdout")?
        .read_to_end(&mut raw)
        .map_err(|e| e.to_string())?;
    finish_batch(child, writer)?;
    // Each entry: "<id> <type> <size>\n<content>\n".
    let mut blobs = Vec::with_capacity(ids.len());
    let mut pos = 0;
    while pos < raw.len() {
        let header_end = raw[pos..]
            .iter()
            .position(|&b| b == b'\n')
            .ok_or("bad cat-file output")?;
        let header = String::from_utf8_lossy(&raw[pos..pos + header_end]).into_owned();
        let size: usize = header
            .rsplit(' ')
            .next()
            .and_then(|s| s.parse().ok())
            .ok_or("bad cat-file header")?;
        let start = pos + header_end + 1;
        blobs.push(raw[start..start + size].to_vec());
        pos = start + size + 1;
    }
    // A short answer would skip files and still report "nothing found".
    if blobs.len() != ids.len() {
        return Err(format!(
            "git cat-file returned {} of {} files",
            blobs.len(),
            ids.len()
        ));
    }
    Ok(blobs)
}

/// Waits for a `git cat-file --batch…` child and fails loudly if writing its input or the
/// command itself failed: a scan that read only part of the history must never pass.
fn finish_batch(
    mut child: std::process::Child,
    writer: std::thread::JoinHandle<std::io::Result<()>>,
) -> Result<(), String> {
    writer
        .join()
        .map_err(|_| "git input writer panicked".to_owned())?
        .map_err(|e| format!("cannot write to git: {e}"))?;
    let status = child
        .wait()
        .map_err(|e| format!("git did not finish: {e}"))?;
    if !status.success() {
        return Err(format!("git cat-file failed ({status})"));
    }
    Ok(())
}

fn report(location: &str, findings: &[Finding], total: &mut usize) {
    for f in findings {
        println!("  {location}:{} [{}] {}", f.line, f.kind, f.text);
        *total += 1;
    }
}

fn scan_blob(path: &str, content: &[u8], identity: &LocalIdentity) -> Vec<Finding> {
    let binary = content.iter().take(8000).any(|&b| b == 0);
    if binary {
        let mut kinds = Vec::new();
        identity.find_in_binary(content, &mut kinds);
        return kinds
            .into_iter()
            .map(|kind| Finding {
                kind,
                line: 0,
                text: "(binary file)".into(),
            })
            .collect();
    }
    scan_text(path, &String::from_utf8_lossy(content), identity)
}

pub(crate) fn run(args: &[String]) -> Result<(), String> {
    let identity = LocalIdentity::from_env();
    let mut total = 0;
    match args.first().map(String::as_str) {
        Some("--files") => {
            if args.len() < 2 {
                return Err("usage: cargo xtask privacy-scan --files <path>...".into());
            }
            for path in &args[1..] {
                let path = Path::new(path);
                let data = std::fs::read(path)
                    .map_err(|e| format!("cannot read {}: {e}", path.display()))?;
                let mut kinds = built_file_kinds(&data, &identity);
                let mut inside = String::new();
                if let Some(unpack) = Unpack::of(path) {
                    let files = unpack.scan(path, &identity, &mut kinds)?;
                    inside = format!(", {files} files inside");
                }
                kinds.sort_unstable();
                kinds.dedup();
                let name = path.file_name().map_or_else(
                    || path.display().to_string(),
                    |n| n.to_string_lossy().into(),
                );
                println!(
                    "{name} ({} KiB{inside}): {}",
                    data.len() / 1024,
                    if kinds.is_empty() {
                        "clean".to_owned()
                    } else {
                        kinds.join(", ")
                    }
                );
                total += kinds.len();
            }
        }
        flag => {
            let history = flag == Some("--history");
            if flag.is_some() && !history {
                return Err(
                    "usage: cargo xtask privacy-scan [--history | --files <path>...]".into(),
                );
            }
            // Tracked files of the working tree, and new files git would add (not ignored), so
            // a file is scanned before its first commit.
            println!("==> tracked and new (not ignored) files");
            let listed = git(&[
                "ls-files",
                "-z",
                "--cached",
                "--others",
                "--exclude-standard",
            ])?;
            for path in listed.split(|&b| b == 0).filter(|p| !p.is_empty()) {
                let path = String::from_utf8_lossy(path).into_owned();
                let Ok(content) = std::fs::read(&path) else {
                    continue;
                };
                report(&path, &scan_blob(&path, &content, &identity), &mut total);
            }
            if history {
                println!("==> every file of every commit, all branches");
                let objects = String::from_utf8_lossy(&git(&["rev-list", "--all", "--objects"])?)
                    .into_owned();
                let mut seen = HashSet::new();
                let mut ids = Vec::new();
                let mut paths = Vec::new();
                for line in objects.lines() {
                    if let Some((id, path)) = line.split_once(' ')
                        && seen.insert(id.to_owned())
                    {
                        ids.push(id.to_owned());
                        paths.push(path.to_owned());
                    }
                }
                // Keep blobs only.
                let kinds = git_batch_check(&ids)?;
                let (ids, paths): (Vec<_>, Vec<_>) = ids
                    .into_iter()
                    .zip(paths)
                    .zip(kinds)
                    .filter(|(_, kind)| kind == "blob")
                    .map(|(pair, _)| pair)
                    .unzip();
                for ((id, path), content) in ids.iter().zip(&paths).zip(read_blobs(&ids)?) {
                    let findings = scan_blob(path, &content, &identity);
                    report(
                        &format!("{path} (blob {})", &id[..10]),
                        &findings,
                        &mut total,
                    );
                }
                println!("==> commit identities and messages");
                let log = String::from_utf8_lossy(&git(&[
                    "log",
                    "--all",
                    "--format=%H%x00%an%x00%ae%x00%cn%x00%ce%x00%B%x1e",
                ])?)
                .into_owned();
                for record in log.split('\x1e').map(str::trim).filter(|r| !r.is_empty()) {
                    let fields: Vec<&str> = record.split('\0').collect();
                    let [hash, an, ae, cn, ce, body] = fields[..] else {
                        continue;
                    };
                    let (bad_identities, body) = check_commit((an, ae), (cn, ce), body);
                    for _ in 0..bad_identities {
                        println!(
                            "  commit {}: author/committer email is not a GitHub noreply address",
                            &hash[..10]
                        );
                        total += 1;
                    }
                    report(
                        &format!("commit {} message", &hash[..10]),
                        &scan_text("", &body, &identity),
                        &mut total,
                    );
                }
            }
        }
    }
    if total == 0 {
        println!("==> privacy scan: nothing found");
        Ok(())
    } else {
        Err(format!(
            "privacy scan: {total} finding(s); fix them before pushing"
        ))
    }
}

/// Identity check of one commit: how many of its author and committer emails are not allowed,
/// and the message left to scan. Allowed: GitHub noreply addresses, and Dependabot's exact
/// identity (see [`DEPENDABOT_AUTHOR`]), whose exact sign-off line is removed from the message.
fn check_commit(author: (&str, &str), committer: (&str, &str), body: &str) -> (usize, String) {
    let dependabot = author == DEPENDABOT_AUTHOR;
    let bad = [author, committer]
        .iter()
        .filter(|&&(name, email)| {
            let allowed = email.ends_with(IDENTITY_SUFFIX_OK)
                || (dependabot && (name, email) == DEPENDABOT_COMMITTER);
            !allowed
        })
        .count();
    let body = if dependabot {
        body.lines()
            .filter(|line| line.trim() != DEPENDABOT_SIGN_OFF)
            .collect::<Vec<_>>()
            .join("\n")
    } else {
        body.to_owned()
    };
    (bad, body)
}

fn git_batch_check(ids: &[String]) -> Result<Vec<String>, String> {
    let mut child = Command::new("git")
        .args(["cat-file", "--batch-check=%(objecttype)"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .map_err(|e| format!("cannot run git: {e}"))?;
    let mut stdin = child.stdin.take().ok_or("no stdin")?;
    let input: String = ids.iter().map(|id| format!("{id}\n")).collect();
    let writer = std::thread::spawn(move || stdin.write_all(input.as_bytes()));
    let mut out = String::new();
    child
        .stdout
        .take()
        .ok_or("no stdout")?
        .read_to_string(&mut out)
        .map_err(|e| e.to_string())?;
    finish_batch(child, writer)?;
    let kinds: Vec<String> = out.lines().map(str::to_owned).collect();
    if kinds.len() != ids.len() {
        return Err(format!(
            "git cat-file returned {} of {} object types",
            kinds.len(),
            ids.len()
        ));
    }
    Ok(kinds)
}

/// What a built file reveals: local names and paths, as text and UTF-16.
fn built_file_kinds(data: &[u8], identity: &LocalIdentity) -> Vec<&'static str> {
    let mut kinds = Vec::new();
    identity.find_in_binary(data, &mut kinds);
    let lower = data.to_ascii_lowercase();
    for (needle, kind) in [
        (&br"\users\"[..], "a \\Users\\ path"),
        (b":/users/", "a /Users/ path"),
    ] {
        if contains(&lower, needle) {
            kinds.push(kind);
        }
    }
    kinds
}

/// Linux packages whose files are compressed inside.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Unpack {
    Deb,
    AppImage,
}

impl Unpack {
    fn of(path: &Path) -> Option<Self> {
        match path.extension()?.to_str()? {
            "deb" => Some(Self::Deb),
            "AppImage" => Some(Self::AppImage),
            _ => None,
        }
    }

    /// Unpacks into a fresh temporary folder, scans every file, deletes the folder. Returns
    /// how many files were scanned; at least one, or the package counts as unreadable.
    fn scan(
        self,
        package: &Path,
        identity: &LocalIdentity,
        kinds: &mut Vec<&'static str>,
    ) -> Result<usize, String> {
        let dir = std::env::temp_dir().join(format!(
            "vestige-scan-{}-{}",
            std::process::id(),
            package
                .file_name()
                .map_or_else(String::new, |n| n.to_string_lossy().into())
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
        let result = self
            .unpack(package, &dir)
            .and_then(|root| scan_tree(&root, identity, kinds));
        let _ = std::fs::remove_dir_all(&dir);
        match result {
            Ok(0) => Err(format!("{}: nothing inside to scan", package.display())),
            other => other.map_err(|e| format!("cannot unpack {}: {e}", package.display())),
        }
    }

    fn unpack(self, package: &Path, dir: &Path) -> Result<PathBuf, String> {
        let package = std::fs::canonicalize(package).map_err(|e| e.to_string())?;
        let mut command = match self {
            Self::Deb => {
                let mut c = Command::new("dpkg-deb");
                c.arg("-x").arg(&package).arg(dir);
                c
            }
            Self::AppImage => {
                let data = std::fs::read(&package).map_err(|e| e.to_string())?;
                let offset = squashfs_offset(&data).ok_or("not an AppImage (no squashfs)")?;
                let mut c = Command::new("unsquashfs");
                c.args(["-no-xattrs", "-quiet", "-no-progress", "-o"])
                    .arg(offset.to_string())
                    .arg("-d")
                    .arg(dir.join("squashfs-root"))
                    .arg(&package);
                c
            }
        };
        let output = command
            .stdin(Stdio::null())
            .output()
            .map_err(|e| e.to_string())?;
        if !output.status.success() {
            return Err(format!("unpacking failed ({})", output.status));
        }
        Ok(match self {
            Self::Deb => dir.to_path_buf(),
            Self::AppImage => dir.join("squashfs-root"),
        })
    }
}

/// An AppImage is an ELF program (its runtime) followed by a squashfs image: the image starts
/// where the ELF file ends, after its section headers (how the AppImage runtime finds it).
fn squashfs_offset(data: &[u8]) -> Option<usize> {
    if data.get(..5)? != b"\x7fELF\x02" || data.get(5)? != &1 {
        return None; // 64-bit little-endian ELF only (x86_64)
    }
    let shoff = u64::from_le_bytes(data.get(0x28..0x30)?.try_into().ok()?);
    let entsize = u16::from_le_bytes(data.get(0x3A..0x3C)?.try_into().ok()?);
    let count = u16::from_le_bytes(data.get(0x3C..0x3E)?.try_into().ok()?);
    let end = usize::try_from(shoff)
        .ok()?
        .checked_add(usize::from(entsize) * usize::from(count))?;
    (data.get(end..end.checked_add(4)?)? == b"hsqs").then_some(end)
}

/// Scans every regular file under `root` (links are not followed). Returns the count.
fn scan_tree(
    root: &Path,
    identity: &LocalIdentity,
    kinds: &mut Vec<&'static str>,
) -> Result<usize, String> {
    let mut count = 0;
    let mut stack = vec![root.to_path_buf()];
    while let Some(dir) = stack.pop() {
        for entry in std::fs::read_dir(&dir).map_err(|e| format!("{}: {e}", dir.display()))? {
            let entry = entry.map_err(|e| e.to_string())?;
            let kind = entry.file_type().map_err(|e| e.to_string())?;
            if kind.is_dir() {
                stack.push(entry.path());
            } else if kind.is_file() {
                let data = std::fs::read(entry.path()).map_err(|e| e.to_string())?;
                kinds.extend(built_file_kinds(&data, identity));
                count += 1;
            }
        }
    }
    Ok(count)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A package is unpacked and the files inside are scanned: the leak is inside a
    /// compressed archive, invisible in the package bytes. One that cannot be unpacked is an
    /// error, never "clean".
    #[test]
    fn linux_packages_are_unpacked_before_scanning() {
        let identity = LocalIdentity::with(&[("/home/zzperson", "local absolute path")]); // scan-fixture
        let work = std::env::temp_dir().join(format!("vestige-unpack-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&work);
        std::fs::create_dir_all(&work).unwrap();
        assert_eq!(
            Unpack::of(Path::new("a/vestige_amd64.deb")),
            Some(Unpack::Deb)
        );
        assert_eq!(
            Unpack::of(Path::new("Vestige-x86_64.AppImage")),
            Some(Unpack::AppImage)
        );
        assert_eq!(Unpack::of(Path::new("vestige-app")), None);

        // The squashfs is found right after the ELF part, and only with its magic.
        let mut elf = vec![0u8; 0x40];
        elf[..6].copy_from_slice(b"\x7fELF\x02\x01");
        elf[0x28..0x30].copy_from_slice(&0x40u64.to_le_bytes());
        elf[0x3A..0x3C].copy_from_slice(&0x40u16.to_le_bytes());
        elf[0x3C..0x3E].copy_from_slice(&1u16.to_le_bytes());
        elf.extend([0; 0x40]);
        assert_eq!(squashfs_offset(&elf), None);
        elf.extend(b"hsqs");
        assert_eq!(squashfs_offset(&elf), Some(0x80));
        assert_eq!(squashfs_offset(b"hsqs"), None);

        // Not a real package: an error on every system, never zero findings.
        let fake = work.join("broken.AppImage");
        std::fs::write(&fake, b"not an AppImage").unwrap();
        assert!(
            Unpack::AppImage
                .scan(&fake, &identity, &mut Vec::new())
                .is_err()
        );
        let fake_deb = work.join("broken.deb");
        std::fs::write(&fake_deb, b"not a deb").unwrap();
        assert!(
            Unpack::Deb
                .scan(&fake_deb, &identity, &mut Vec::new())
                .is_err()
        );

        // A real .deb (built with the system's dpkg-deb, as on the Linux release runner).
        if cfg!(target_os = "linux") {
            let tree = work.join("pkg");
            std::fs::create_dir_all(tree.join("DEBIAN")).unwrap();
            std::fs::create_dir_all(tree.join("usr/bin")).unwrap();
            std::fs::write(
                tree.join("DEBIAN/control"),
                "Package: zz-test\nVersion: 1.0\nArchitecture: all\nMaintainer: Nobody <nobody@example.com>\nDescription: test\n",
            )
            .unwrap();
            // Long and repetitive, so the archive's compression hides it from a plain search.
            let leak = "built in /home/zzperson/src ".repeat(200); // scan-fixture
            std::fs::write(tree.join("usr/bin/zz-test"), leak).unwrap();
            let deb = work.join("zz-test.deb");
            let built = Command::new("dpkg-deb")
                .args(["--build", "--root-owner-group"])
                .arg(&tree)
                .arg(&deb)
                .output()
                .unwrap();
            assert!(built.status.success(), "{built:?}");
            let raw = std::fs::read(&deb).unwrap();
            assert!(
                built_file_kinds(&raw, &identity).is_empty(),
                "the package bytes alone hide it"
            );
            let mut found = Vec::new();
            let files = Unpack::Deb.scan(&deb, &identity, &mut found).unwrap();
            assert!(files >= 1);
            assert_eq!(found, ["local absolute path"]);
        }
        std::fs::remove_dir_all(&work).unwrap();
    }

    fn kinds(line: &str) -> Vec<&'static str> {
        let identity = LocalIdentity::with(&[
            ("zzhostname", "computer name"),
            ("zzperson", "local user name"),
        ]);
        scan_text("any.md", line, &identity)
            .into_iter()
            .map(|f| f.kind)
            .collect()
    }

    #[test]
    fn place_names_in_the_phone_data_are_not_the_user_name() {
        let identity = LocalIdentity::with(&[("zzperson", "local user name")]);
        let scan = |path: &str, line: &str| -> Vec<&'static str> {
            scan_text(path, line, &identity)
                .into_iter()
                .map(|f| f.kind)
                .collect()
        };
        let data = "crates/phone-data/data/geocoding/en/1.txt";
        assert!(scan(data, "1239389|Zzperson Island, FL").is_empty());
        assert_eq!(scan("docs/x.md", "Zzperson Island"), ["local user name"]);
        // A path with the user name is still found there, and so is everything else.
        assert_eq!(
            scan(data, r"C:\Users\zzperson\x"), // scan-fixture
            ["local user name", "absolute user path"]
        );
        assert_eq!(scan(data, "talked to 11.22.33.44"), ["public IP address"]); // scan-fixture
    }

    #[test]
    fn finds_personal_details() {
        assert_eq!(kinds("built on ZZHOSTNAME"), ["computer name"]);
        assert_eq!(
            kinds(r"see C:\Users\zzperson\x"), // scan-fixture
            ["local user name", "absolute user path"]
        );
        assert_eq!(kinds(r"C:\Users\alice\AppData"), ["absolute user path"]); // scan-fixture
        assert_eq!(kinds("/home/alice/.cargo"), ["absolute user path"]); // scan-fixture
        assert_eq!(
            kinds("router at 192.168.1.20"), // scan-fixture
            ["local network IP address"]
        );
        assert_eq!(kinds("talked to 11.22.33.44 on 443"), ["public IP address"]); // scan-fixture
        assert_eq!(kinds("addr 2a01:4f8:1:2::5"), ["public IP address"]); // scan-fixture
        assert_eq!(
            kinds("addr fe80::1c2b:3d4e:5f60:7182"), // scan-fixture
            ["local network IP address"]
        );
        assert_eq!(kinds("mac 3C:52:82:1A:2B:3C"), ["MAC address"]); // scan-fixture
        assert_eq!(kinds("mail jane.doe@gmail.com"), ["email address"]); // scan-fixture
        assert_eq!(
            kinds("key AKIAABCDEFGHIJKLMNOP"), // scan-fixture
            ["API key or private key"]
        );
        assert_eq!(kinds("Windows 10 Pro 21H2"), ["Windows edition or build"]); // scan-fixture
        assert_eq!(kinds("OS 10.0.12345"), ["Windows edition or build"]); // scan-fixture
    }

    #[test]
    fn leaves_fake_and_generic_values_alone() {
        for line in [
            "test@example.com and jane@example.org, bob@mail.test",
            "noreply@anthropic.com",
            "127.0.0.1:1420, 0.0.0.0, 203.0.113.42, 198.51.100.7, 192.0.2.1",
            "version 6.0.0.0, mask 255.255.255.0",
            "2001:db8::1 and std::fmt::Display and a::b::c::d::e",
            r"C:\Users\<name>\AppData and %LOCALAPPDATA%\ca.vestige.desktop",
            "00-00-5E-00-53-01",
            "uuid 123e4567-e89b-12d3-a456-426614174000",
            "Windows 11 includes WebView2; WebView2",
            "sk-short",
            "\"icons/128x128@2x.png\"",
            "\"M4 17h4\", \"M12 17h8\"",
            "Microsoft's 40.96.0.0/12 range",
            "https://example.com/users/{account}",
        ] {
            assert!(kinds(line).is_empty(), "{line}: {:?}", kinds(line));
        }
    }

    #[test]
    fn utf16_and_path_variants_are_found_in_binaries() {
        let identity = LocalIdentity::with(&[(r"C:\Users\zzperson", "local absolute path")]); // scan-fixture
        let utf16: Vec<u8> = r"c:\users\zzperson\x" // scan-fixture
            .encode_utf16()
            .flat_map(u16::to_le_bytes)
            .collect();
        let mut found = Vec::new();
        identity.find(&utf16, &mut found);
        identity.find(b"C:/Users/zzperson/.cargo", &mut found); // scan-fixture
        // The public handle is not a finding, even where a local name overlaps it.
        let mut handle = LocalIdentity::with(&[("zzlocal", "local name")]);
        handle.public_handle = Some("qqzzlocalqq".into());
        let mut none = Vec::new();
        handle.find(b"author qqzzlocalqq", &mut none);
        // Also in UTF-16, as in a Windows executable's version info (copyright line).
        let wide: Vec<u8> = "Copyright 2026 qqzzlocalqq"
            .encode_utf16()
            .flat_map(u16::to_le_bytes)
            .collect();
        handle.find_in_binary(&wide, &mut none);
        assert!(none.is_empty());
        // The local name alone, in UTF-16, is still found.
        let alone: Vec<u8> = "C:\\build\\zzlocal\\x"
            .encode_utf16()
            .flat_map(u16::to_le_bytes)
            .collect();
        let mut found_wide = Vec::new();
        handle.find(&alone, &mut found_wide);
        assert_eq!(found_wide, ["local name"]);
        handle.find(b"built on ZZLOCAL", &mut none);
        assert_eq!(none, ["local name"]);
        // In a binary, a user name that is also a word counts only inside a path.
        let named = LocalIdentity::with(&[("zzperson", "local user name")]);
        let mut words = Vec::new();
        named.find_in_binary(b"padrezzpersonllevaunido", &mut words);
        assert!(words.is_empty());
        named.find_in_binary(br"C:\Users\zzperson\CARGO~1\x.c", &mut words); // scan-fixture
        assert_eq!(words, ["local user name"]);
        assert_eq!(found, ["local absolute path", "local absolute path"]);
    }

    #[test]
    fn dependabot_exact_identity_is_allowed_and_its_sign_off_removed() {
        let body = "Build(deps): Bump x from 1 to 2\n\nSigned-off-by: dependabot[bot] <support@github.com>"; // scan-fixture
        let (bad, rest) = check_commit(DEPENDABOT_AUTHOR, DEPENDABOT_COMMITTER, body);
        assert_eq!(bad, 0);
        assert!(!rest.contains("support@github.com")); // scan-fixture
        assert!(scan_text("", &rest, &LocalIdentity::default()).is_empty());
    }

    #[test]
    fn a_human_commit_with_a_real_email_is_still_flagged() {
        let (bad, _) = check_commit(
            ("Jane Doe", "jane.doe@gmail.com"), // scan-fixture
            ("Jane Doe", "jane.doe@gmail.com"), // scan-fixture
            "Fix a typo",
        );
        assert_eq!(bad, 2, "author and committer are both flagged");
        // GitHub's web committer is accepted only on Dependabot's own commits.
        let (bad, _) = check_commit(
            ("someone", "1+someone@users.noreply.github.com"), // scan-fixture
            DEPENDABOT_COMMITTER,
            "Edit on github.com",
        );
        assert_eq!(bad, 1);
        // A human commit carrying Dependabot's sign-off line keeps it, and it is flagged.
        let (_, rest) = check_commit(
            ("someone", "1+someone@users.noreply.github.com"), // scan-fixture
            ("someone", "1+someone@users.noreply.github.com"), // scan-fixture
            DEPENDABOT_SIGN_OFF,
        );
        assert_eq!(scan_text("", &rest, &LocalIdentity::default()).len(), 1);
    }

    #[test]
    fn lookalikes_of_dependabot_get_no_exception() {
        // Right name with another email, right email with another name: no exception.
        // Expected: GitHub's committer is flagged in both; the first author is flagged too (not
        // a noreply address).
        for (author, expected_bad) in [
            (("dependabot[bot]", "dependabot@example.org"), 2),
            (
                (
                    "dependabot",
                    "49699333+dependabot[bot]@users.noreply.github.com",
                ),
                1,
            ),
        ] {
            let (bad, rest) = check_commit(author, DEPENDABOT_COMMITTER, DEPENDABOT_SIGN_OFF);
            assert_eq!(bad, expected_bad, "no exception for {author:?}");
            assert_eq!(
                scan_text("", &rest, &LocalIdentity::default()).len(),
                1,
                "sign-off kept and flagged for {author:?}"
            );
        }
        // A Dependabot commit with any other address in its message is still flagged.
        let (_, rest) = check_commit(
            DEPENDABOT_AUTHOR,
            DEPENDABOT_COMMITTER,
            "Bump\nCo-authored-by: Jane <jane.doe@gmail.com>", // scan-fixture
        );
        assert_eq!(scan_text("", &rest, &LocalIdentity::default()).len(), 1);
    }
}
