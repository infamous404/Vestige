//! `cargo xtask release [--no-bundle] [--auditable]`: a release build that carries no trace of
//! the machine it was built on.
//!
//! `--auditable` (CI release builds only, owner 2026-11-18) embeds the dependency list in the
//! executable with `cargo-auditable` (a build tool installed separately, never shipped), so
//! `cargo audit bin` and other scanners can check a shipped binary. The list holds crate names,
//! versions and "crates.io" / "local" only, no paths (checked 2026-11-18). Tauri's build calls
//! xtask itself as its runner, and xtask passes the build on to `cargo auditable build`.
//!
//! A plain `cargo tauri build` embeds absolute paths in the executable and the UI's
//! WebAssembly: crate sources under the Cargo home (`C:\Users\<name>\.cargo\...`), the
//! repository and build folders, the debug-symbol file's full path, and OpenSSL's install
//! folder (OpenSSL's build records it; it lives under the build folder). This command:
//!
//! - builds in a neutral folder outside the user profile (`VESTIGE_BUILD_DIR`, default
//!   `C:\vestige-build` on Windows), so OpenSSL's recorded folder names no user;
//! - remaps the Cargo home, the rustup home, the repository, the build folder and (last) the
//!   home folder in every Rust path (`--remap-path-prefix`), for the Windows and Linux
//!   executables and the WebAssembly alike;
//! - Windows: trims the same prefixes from C source paths (`/d1trimfile:`). Linux: no C path
//!   flag at all, because OpenSSL's build records its whole compiler command line in the binary
//!   (`OpenSSL_version(OPENSSL_CFLAGS)`), so `-ffile-prefix-map=<home path>=...` would itself
//!   put the paths there (found by the first Linux release, 2026-12-12). None is needed: OpenSSL
//!   builds from a copy in the build folder, aws-lc-sys maps its own folder, and SQLCipher uses
//!   `__FILE__` only in debug tracing;
//! - records only the debug file's name, not its path (`/PDBALTPATH:%_PDB%`);
//! - copies the executable and the installer to `target/release/` (where `demo` and `netcheck`
//!   look) and runs `privacy-scan --files` on them.

use std::path::{Path, PathBuf};
use std::process::Command;

const WINDOWS_TRIPLE_ENV: &str = "CARGO_TARGET_X86_64_PC_WINDOWS_MSVC_RUSTFLAGS";
const WASM_TRIPLE_ENV: &str = "CARGO_TARGET_WASM32_UNKNOWN_UNKNOWN_RUSTFLAGS";
const LINUX_TRIPLE_ENV: &str = "CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_RUSTFLAGS";
/// Read by the `cc` crate for every C file built for the Windows target.
const C_FLAGS_ENV: &str = "CFLAGS_x86_64_pc_windows_msvc";
/// Set when Tauri's build should run through `cargo auditable` (see [`auditable_runner`]).
pub(crate) const AUDITABLE_RUNNER_ENV: &str = "VESTIGE_AUDITABLE_RUNNER";

/// Tauri's `--runner` calls `<runner> build <args>`; `cargo-auditable` only runs as
/// `cargo auditable <args>`. With [`AUDITABLE_RUNNER_ENV`] set, xtask is that runner: it hands
/// the arguments to `cargo auditable` and returns its exit code.
pub(crate) fn auditable_runner(args: &[String]) -> std::process::ExitCode {
    let status = Command::new("cargo").arg("auditable").args(args).status();
    match status {
        Ok(s) if s.success() => std::process::ExitCode::SUCCESS,
        Ok(_) => std::process::ExitCode::FAILURE,
        Err(e) => {
            eprintln!("xtask: cannot run cargo auditable: {e}");
            std::process::ExitCode::FAILURE
        }
    }
}

/// The 8.3 short form of a path (`C:\Users\NAME\CARGO~1`), which some C builds use. Asked from
/// `cmd` so no Windows API call (and no `unsafe`) is needed here.
fn short_path(path: &Path) -> Option<String> {
    if !cfg!(windows) || !path.exists() {
        return None;
    }
    let mut command = Command::new("cmd");
    command.args(["/d", "/c"]);
    // `cmd` does not understand the `\"` quoting Rust applies to normal arguments.
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt as _;
        command.raw_arg(format!("for %I in (\"{}\") do @echo %~sI", path.display()));
    }
    let output = command.output().ok()?;
    let text = String::from_utf8_lossy(&output.stdout).trim().to_owned();
    (output.status.success() && !text.is_empty()).then_some(text)
}

fn build_dir() -> PathBuf {
    std::env::var_os("VESTIGE_BUILD_DIR").map_or_else(
        || {
            if cfg!(windows) {
                PathBuf::from(r"C:\vestige-build")
            } else {
                PathBuf::from("/tmp/vestige-build")
            }
        },
        PathBuf::from,
    )
}

/// The flags for one target: every local prefix mapped to a neutral name.
pub(crate) fn remap_flags(prefixes: &[(PathBuf, &str)], windows: bool) -> Result<String, String> {
    let mut flags = Vec::new();
    for (path, neutral) in prefixes {
        let text = path.display().to_string();
        if text.chars().any(char::is_whitespace) {
            return Err(format!(
                "{text} contains a space, which RUSTFLAGS cannot carry; set VESTIGE_BUILD_DIR \
                 or move the folder"
            ));
        }
        flags.push(format!("--remap-path-prefix={text}={neutral}"));
    }
    if windows {
        flags.push("-Clink-arg=/PDBALTPATH:%_PDB%".into());
    }
    Ok(flags.join(" "))
}

pub(crate) fn run(args: &[String]) -> Result<(), String> {
    let usage = "usage: cargo xtask release [--no-bundle] [--auditable]";
    if args
        .iter()
        .any(|a| a != "--no-bundle" && a != "--auditable")
    {
        return Err(usage.into());
    }
    let no_bundle = args.iter().any(|a| a == "--no-bundle");
    let auditable = args.iter().any(|a| a == "--auditable");
    if auditable {
        let found = Command::new("cargo")
            .args(["auditable", "--version"])
            .output()
            .is_ok_and(|o| o.status.success());
        if !found {
            return Err(
                "--auditable needs cargo-auditable (cargo install --locked cargo-auditable)".into(),
            );
        }
    }
    let repo = std::env::current_dir().map_err(|e| e.to_string())?;
    let build = build_dir();
    let build_text = build.display().to_string().to_ascii_lowercase();
    for var in ["USERNAME", "USER", "USERPROFILE", "HOME"] {
        if let Ok(value) = std::env::var(var)
            && value.len() >= 3
            && build_text.contains(&value.to_ascii_lowercase())
        {
            return Err(format!(
                "the build folder {} contains your user name or profile path; pick another \
                     with VESTIGE_BUILD_DIR",
                build.display()
            ));
        }
    }
    std::fs::create_dir_all(&build)
        .map_err(|e| format!("cannot create {}: {e}", build.display()))?;
    let target_dir = build.join("target");
    let home = std::env::var_os("USERPROFILE")
        .or_else(|| std::env::var_os("HOME"))
        .map(PathBuf::from);
    // The tools' own variables, else their default folders under the home folder.
    let tool_home = |var: &str, default: &str| {
        std::env::var_os(var)
            .map(PathBuf::from)
            .or_else(|| home.as_ref().map(|h| h.join(default)))
    };
    let mut prefixes = vec![(build.clone(), "/build"), (repo.clone(), "/vestige")];
    if let Some(cargo) = tool_home("CARGO_HOME", ".cargo") {
        prefixes.push((cargo, "/cargo"));
    }
    if let Some(rustup) = tool_home("RUSTUP_HOME", ".rustup") {
        prefixes.push((rustup, "/rustup"));
    }
    // Anything else under the home folder (sorted last: it is the shortest).
    if let Some(home) = home {
        prefixes.push((home, "/home"));
    }
    // Longest first, so a nested folder is not cut by its parent's mapping.
    prefixes.sort_by_key(|(p, _)| std::cmp::Reverse(p.as_os_str().len()));

    let mut command = Command::new("cargo");
    command.args(["tauri", "build"]);
    if no_bundle {
        command.arg("--no-bundle");
    } else if cfg!(target_os = "linux") {
        // tauri.conf.json lists the Windows installer; Linux builds the two packages.
        command.args(["--bundles", "deb,appimage"]);
    }
    if auditable {
        let me = std::env::current_exe().map_err(|e| format!("cannot find xtask itself: {e}"))?;
        command
            .arg("--runner")
            .arg(me)
            .env(AUDITABLE_RUNNER_ENV, "1");
        println!("    dependency list embedded with cargo auditable");
    }
    // C code (aws-lc, SQLCipher, OpenSSL) records its source files' paths through `__FILE__`;
    // MSVC's `/d1trimfile:` cuts a prefix from them. Long and 8.3 short forms both appear.
    if cfg!(windows) {
        let mut trims = Vec::new();
        for (path, _) in &prefixes {
            for form in [
                path.display().to_string(),
                short_path(path).unwrap_or_default(),
            ] {
                if form.is_empty() || form.chars().any(char::is_whitespace) {
                    continue;
                }
                let flag = format!("/d1trimfile:{}\\", form.trim_end_matches('\\'));
                if !trims.contains(&flag) {
                    trims.push(flag);
                }
            }
        }
        println!(
            "    C path prefixes trimmed: {} (long and short forms)",
            trims.len()
        );
        command.env(C_FLAGS_ENV, trims.join(" "));
    }
    // Linux: deliberately no C flag with a path (see the top of this file).
    command
        .env("CARGO_TARGET_DIR", &target_dir)
        .env(WINDOWS_TRIPLE_ENV, remap_flags(&prefixes, true)?)
        .env(LINUX_TRIPLE_ENV, remap_flags(&prefixes, false)?)
        .env(WASM_TRIPLE_ENV, remap_flags(&prefixes, false)?)
        .env_remove("RUSTFLAGS")
        .env_remove("CARGO_ENCODED_RUSTFLAGS");
    println!(
        "==> release build in {} (paths remapped; the first build compiles OpenSSL again)",
        target_dir.display()
    );
    // Start from an empty `app/dist`: the browser preview writes development builds there, and
    // the scan below must see exactly the WebAssembly this build produced.
    match std::fs::remove_dir_all(repo.join("app/dist")) {
        Ok(()) => println!("    app/dist emptied (old development builds removed)"),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
        Err(e) => return Err(format!("cannot empty app/dist: {e}")),
    }
    let status = command
        .status()
        .map_err(|e| format!("cannot run cargo tauri build: {e}"))?;
    if !status.success() {
        return Err(format!("cargo tauri build failed ({status})"));
    }

    // Copy the results where the other commands look for them.
    let out = repo.join("target/release");
    std::fs::create_dir_all(&out).map_err(|e| e.to_string())?;
    let exe_name = if cfg!(windows) {
        "vestige-app.exe"
    } else {
        "vestige-app"
    };
    let mut to_scan = vec![out.join(exe_name)];
    std::fs::copy(target_dir.join("release").join(exe_name), &to_scan[0])
        .map_err(|e| format!("cannot copy the executable: {e}"))?;
    if !no_bundle {
        // Windows: the NSIS installer. Linux: the .deb and the AppImage.
        let kinds: &[&str] = if cfg!(windows) {
            &["nsis"]
        } else {
            &["deb", "appimage"]
        };
        for kind in kinds {
            let from = target_dir.join("release/bundle").join(kind);
            std::fs::create_dir_all(out.join("bundle").join(kind)).map_err(|e| e.to_string())?;
            for entry in std::fs::read_dir(&from)
                .map_err(|e| format!("{}: {e}", from.display()))?
                .flatten()
                .filter(|e| e.path().is_file())
            {
                let dest = out.join("bundle").join(kind).join(entry.file_name());
                std::fs::copy(entry.path(), &dest).map_err(|e| e.to_string())?;
                to_scan.push(dest);
            }
        }
    }
    if let Ok(entries) = std::fs::read_dir(repo.join("app/dist")) {
        to_scan.extend(
            entries
                .flatten()
                .map(|e| e.path())
                .filter(|p| p.extension().is_some_and(|x| x == "wasm")),
        );
    }
    println!("==> searching the built files for your user name, computer name and paths");
    let args: Vec<String> = std::iter::once("--files".to_owned())
        .chain(to_scan.iter().map(|p| p.display().to_string()))
        .collect();
    crate::privacy::run(&args)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flags_remap_every_prefix_and_refuse_spaces() {
        let flags = remap_flags(
            &[
                (PathBuf::from(r"C:\vestige-build"), "/build"),
                (PathBuf::from(r"D:\src\vestige"), "/vestige"),
            ],
            true,
        )
        .unwrap();
        assert_eq!(
            flags,
            r"--remap-path-prefix=C:\vestige-build=/build --remap-path-prefix=D:\src\vestige=/vestige -Clink-arg=/PDBALTPATH:%_PDB%"
        );
        assert!(
            !remap_flags(&[(PathBuf::from("/a"), "/x")], false)
                .unwrap()
                .contains("PDB")
        );
        assert!(remap_flags(&[(PathBuf::from(r"C:\My Folder"), "/x")], false).is_err());
    }
}
