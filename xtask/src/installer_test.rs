//! `cargo xtask installer-test [<setup.exe>]` (Windows, CI): installs the NSIS installer
//! silently, checks the installed files, uninstalls silently and checks they are gone.
//!
//! Meant for a throwaway CI runner. The installer is per-user (`installMode: currentUser`), so
//! it installs into `%LOCALAPPDATA%\Vestige` and needs no administrator rights. The app itself
//! is never started, so no Vestige data folder or keychain entry is created; the real data
//! folder is compared before and after (it must not change). Locally: only with no installed copy.

use std::path::{Path, PathBuf};
use std::process::Command;

/// The installer, given or found in `target/release/bundle/nsis/`.
fn find_setup(arg: Option<&String>) -> Result<PathBuf, String> {
    if let Some(path) = arg {
        return Ok(PathBuf::from(path));
    }
    let dir = Path::new("target/release/bundle/nsis");
    std::fs::read_dir(dir)
        .map_err(|e| format!("{}: {e} (run `cargo xtask release` first)", dir.display()))?
        .flatten()
        .map(|e| e.path())
        .find(|p| {
            p.file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|n| n.ends_with("-setup.exe"))
        })
        .ok_or_else(|| format!("no *-setup.exe in {}", dir.display()))
}

fn run(program: &Path, args: &[&str]) -> Result<(), String> {
    println!("    running {} {}", program.display(), args.join(" "));
    let status = Command::new(program)
        .args(args)
        .status()
        .map_err(|e| format!("cannot start {}: {e}", program.display()))?;
    if status.success() {
        Ok(())
    } else {
        Err(format!("{} failed ({status})", program.display()))
    }
}

pub(crate) fn run_test(args: &[String]) -> Result<(), String> {
    if !cfg!(windows) {
        return Err("installer-test is Windows-only (NSIS installer)".into());
    }
    let setup = find_setup(args.first())?;
    let local = std::env::var_os("LOCALAPPDATA").ok_or("LOCALAPPDATA is not set")?;
    let install_dir = PathBuf::from(local).join("Vestige");
    let exe = install_dir.join("vestige-app.exe");
    let uninstaller = install_dir.join("uninstall.exe");
    if exe.exists() {
        return Err(format!(
            "{} already exists: run this on a clean machine (CI runner)",
            exe.display()
        ));
    }

    // Silent uninstall never ticks "delete app data", so the real data folder must not change.
    let real_data = crate::sandbox::RealData::snapshot();
    println!("==> silent install");
    run(&setup, &["/S"])?;
    for (what, path) in [("executable", &exe), ("uninstaller", &uninstaller)] {
        if !path.is_file() {
            return Err(format!(
                "after install: {what} missing at {}",
                path.display()
            ));
        }
        println!("    {what} present: {}", path.display());
    }

    println!("==> silent uninstall");
    // `_?=` runs the uninstaller in place, so this waits for it to finish.
    let in_place = format!("_?={}", install_dir.display());
    run(&uninstaller, &["/S", &in_place])?;
    if exe.exists() {
        return Err(format!("after uninstall: {} is still there", exe.display()));
    }
    println!("    executable removed");
    // Run in place, the uninstaller cannot delete itself: remove it and the then-empty folder.
    std::fs::remove_file(&uninstaller).map_err(|e| format!("leftover uninstaller: {e}"))?;
    let _ = std::fs::remove_dir(&install_dir);
    real_data.verify_unchanged()?;
    println!("    real data folder unchanged");
    println!("==> installer test passed");
    Ok(())
}
