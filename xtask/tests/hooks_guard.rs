//! The privacy scan's safety net (owner, 2026-11-22): the git hooks run the scan with no pipe
//! that could hide its result, and a failing scan blocks the commit.
//!
//! The behaviour test commits in a throwaway repository with the project's real hooks, while a
//! stand-in `cargo` (first on the PATH) plays the scan: failing, then passing.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

/// The project's hooks folder. Not `canonicalize`: on Windows that adds a `\\?\` prefix that git
/// cannot start a hook from.
fn hooks_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .join(".githooks")
}

#[test]
fn hooks_run_the_scan_with_nothing_that_can_hide_a_failure() {
    for (hook, scan) in [
        ("pre-commit", "exec cargo xtask privacy-scan\n"),
        ("pre-push", "exec cargo xtask privacy-scan --history\n"),
    ] {
        let text = fs::read_to_string(hooks_dir().join(hook)).unwrap();
        let code: Vec<&str> = text
            .lines()
            .filter(|l| !l.trim_start().starts_with('#') && !l.trim().is_empty())
            .collect();
        assert_eq!(code.first(), Some(&"set -eu"), "{hook} stops on any error");
        assert!(
            text.ends_with(scan),
            "{hook} ends by running the scan with exec"
        );
        for line in &code {
            assert!(!line.contains('|'), "{hook} pipes a command: {line}");
            assert!(
                !line.contains("|| true"),
                "{hook} ignores a failure: {line}"
            );
        }
    }
}

/// A throwaway folder, deleted when the test ends (standard library only).
struct Throwaway(PathBuf);

impl Throwaway {
    fn new(name: &str) -> Self {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = std::env::temp_dir().join(format!(
            "vestige-hooks-{name}-{}-{nanos}",
            std::process::id()
        ));
        fs::create_dir_all(&dir).unwrap();
        Self(dir)
    }
}

impl Drop for Throwaway {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// A throwaway repository with one staged file, and a folder holding a stand-in `cargo`.
fn sandbox(scan_exit: u8) -> (Throwaway, PathBuf, PathBuf) {
    let tmp = Throwaway::new(if scan_exit == 0 { "pass" } else { "fail" });
    let repo = tmp.0.join("repo");
    let bin = tmp.0.join("bin");
    fs::create_dir_all(&repo).unwrap();
    fs::create_dir_all(&bin).unwrap();
    // The stand-in scan: leaves a mark (proof the hook ran it) and exits with the given code.
    let mark = bin.join("ran").to_string_lossy().replace('\\', "/");
    let fake = format!("#!/bin/sh\necho stand-in > \"{mark}\"\nexit {scan_exit}\n");
    let cargo = bin.join("cargo");
    fs::write(&cargo, fake).unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&cargo, fs::Permissions::from_mode(0o755)).unwrap();
    }
    let git = |args: &[&str]| {
        let ok = Command::new("git")
            .args(args)
            .current_dir(&repo)
            .status()
            .unwrap()
            .success();
        assert!(ok, "git {args:?}");
    };
    git(&["init", "-q"]);
    fs::write(repo.join("note.txt"), "made-up content\n").unwrap();
    git(&["add", "note.txt"]);
    (tmp, repo, bin)
}

fn commit(repo: &Path, bin: &Path) -> bool {
    let path = std::env::var_os("PATH").unwrap_or_default();
    let mut paths = vec![bin.to_path_buf()];
    paths.extend(std::env::split_paths(&path));
    Command::new("git")
        .args([
            "-c",
            &format!("core.hooksPath={}", hooks_dir().display()),
            "-c",
            "user.name=Test",
            "-c",
            "user.email=test@example.com",
            "-c",
            "commit.gpgsign=false",
            "commit",
            "-q",
            "-m",
            "test",
        ])
        .current_dir(repo)
        .env("PATH", std::env::join_paths(paths).unwrap())
        .status()
        .unwrap()
        .success()
}

#[test]
fn a_failing_scan_blocks_the_commit() {
    let (_tmp, repo, bin) = sandbox(1);
    assert!(!commit(&repo, &bin), "the commit must be refused");
    assert!(
        bin.join("ran").exists(),
        "the hook ran the scan (it did not fail to start)"
    );
    let head = Command::new("git")
        .args(["rev-parse", "--verify", "-q", "HEAD"])
        .current_dir(&repo)
        .status()
        .unwrap();
    assert!(!head.success(), "no commit was made");
}

#[test]
fn a_passing_scan_lets_the_commit_through() {
    let (_tmp, repo, bin) = sandbox(0);
    assert!(
        commit(&repo, &bin),
        "the commit goes through when the scan passes"
    );
    assert!(bin.join("ran").exists(), "the hook ran the scan");
}
