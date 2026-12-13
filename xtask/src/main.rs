//! `cargo xtask <command>`: Vestige build and release tooling, in Rust.
//!
//! Commands:
//! - `ci`                 Run the same checks as CI locally (fmt, clippy, tests).
//! - `checksums <dir>`    Write `<dir>/SHA256SUMS.txt` for every file in `<dir>`.
//! - `render-icon <svg|png> <png> [size] [padding%]`: render an SVG, or trim and scale a
//!   transparent PNG, to a square PNG (default 1024 px, no padding). The output is written
//!   fresh, so no metadata of the source file is kept. Used for the app icon (the input of
//!   `cargo tauri icon`) and the logo shown in the window.
//! - `netcheck [--exe <path>] [--seconds <n>]`: measure the outbound connections of a release
//!   build and its WebView2 processes (Windows; see `netcheck.rs` and `docs/threat-model.md`).
//! - `demo [--exe <path>]`: open a build with an empty throwaway data folder (demos, screenshots).
//!   Like `netcheck`, it never uses the real data (see `sandbox.rs`).
//! - `privacy-scan [--history | --files <path>...]`: look for personal or machine details in
//!   tracked files, every commit of every branch, or built files (see `privacy.rs`).
//! - `release [--no-bundle] [--auditable]`: release build with no trace of the build machine (neutral build
//!   folder, remapped paths), then a privacy scan of the results (see `release.rs`).
//! - `check-programs`: check the owner-editable known-programs list of My connections.
//! - `installer-test [<setup.exe>]`: silent install, file check and silent uninstall of the NSIS
//!   installer (Windows CI runner).
//! - `sbom`: CycloneDX SBOM of every workspace crate (`cargo cyclonedx`, a dev tool installed
//!   separately), collected in `target/sbom/`, checked, and scanned for personal details.
//! - `release-notes <tag> <out>`: the draft release's text (en/fr) from the READMEs' Download
//!   sections and the tag's CHANGELOG section (see `notes.rs`).
//! - `sync-blocks <doc> <generated>...`: replace each `<!-- BEGIN name -->…<!-- END name -->`
//!   block in `<doc>` with the same-named block from the generated files (written by the docs
//!   tests to `target/tmp/`).

#![allow(clippy::print_stdout, clippy::print_stderr)] // A CLI tool: printing is its job.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

use sha2::{Digest, Sha256};

mod installer_test;
#[cfg(windows)]
mod netcheck;
mod notes;
mod privacy;
mod release;
mod sandbox;

const SUMS_FILE: &str = "SHA256SUMS.txt";

/// `cargo xtask sbom`: runs `cargo cyclonedx --format json --all` (the same command as the
/// release workflow), moves the `*.cdx.json` files it writes next to each crate into
/// `target/sbom/`, checks each is a CycloneDX document that lists components, then scans them
/// for personal or machine details (an SBOM can carry local paths of path dependencies).
fn sbom() -> Result<(), String> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .ok_or("no workspace root")?
        .to_path_buf();
    println!("==> cargo cyclonedx --format json --all");
    let status = Command::new("cargo")
        .args(["cyclonedx", "--format", "json", "--all"])
        .current_dir(&root)
        .status()
        .map_err(|e| format!("cannot run cargo cyclonedx (installed?): {e}"))?;
    if !status.success() {
        return Err(format!("cargo cyclonedx failed ({status})"));
    }
    let out = root.join("target").join("sbom");
    fs::create_dir_all(&out).map_err(|e| format!("cannot create {}: {e}", out.display()))?;
    let mut found = Vec::new();
    let mut stack = vec![root.clone()];
    while let Some(dir) = stack.pop() {
        let Ok(entries) = fs::read_dir(&dir) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            let name = entry.file_name().to_string_lossy().into_owned();
            if path.is_dir() {
                if !matches!(name.as_str(), "target" | ".git" | "dist" | "node_modules") {
                    stack.push(path);
                }
            } else if name.ends_with(".cdx.json") {
                found.push(path);
            }
        }
    }
    if found.is_empty() {
        return Err("cargo cyclonedx wrote no .cdx.json file".into());
    }
    let root_url = root
        .display()
        .to_string()
        .replace('\\', "/")
        .trim_start_matches('/')
        .to_owned();
    let mut moved = Vec::new();
    for path in found {
        let name = path.file_name().ok_or("bad file name")?;
        let dest = out.join(name);
        // Workspace crates are referenced as `path+file:///<repo root>/crates/...`: the root is
        // replaced by the neutral `/vestige`, as in release builds.
        let text = fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        let text = text.replace(&format!("file:///{root_url}"), "file:///vestige");
        fs::write(&dest, &text).map_err(|e| format!("{}: {e}", dest.display()))?;
        fs::remove_file(&path).map_err(|e| format!("cannot remove {}: {e}", path.display()))?;
        let compact: String = text.chars().filter(|c| !c.is_whitespace()).collect();
        if !compact.contains("\"bomFormat\":\"CycloneDX\"") {
            return Err(format!("{} is not a CycloneDX document", dest.display()));
        }
        let components = compact.matches("\"purl\":").count();
        println!(
            "    {}: {components} components with a package URL",
            dest.file_name().unwrap_or_default().to_string_lossy()
        );
        moved.push(dest.display().to_string());
    }
    println!("==> {} SBOM files in {}", moved.len(), out.display());
    let mut scan = vec!["--files".to_owned()];
    scan.extend(moved);
    privacy::run(&scan)
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    // Called by Tauri's build as its runner (`cargo xtask release --auditable`).
    if std::env::var_os(release::AUDITABLE_RUNNER_ENV).is_some()
        && args.first().map(String::as_str) == Some("build")
    {
        return release::auditable_runner(&args);
    }
    let result = match args.first().map(String::as_str) {
        Some("ci") => ci(),
        Some("checksums") => match args.get(1) {
            Some(dir) => checksums(Path::new(dir)),
            None => Err("usage: cargo xtask checksums <dir>".into()),
        },
        #[cfg(windows)]
        Some("netcheck") => netcheck::run(&args[1..]),
        #[cfg(not(windows))]
        Some("netcheck") => Err("netcheck is Windows-only for now".into()),
        Some("demo") => sandbox::demo(&args[1..]),
        Some("privacy-scan") => privacy::run(&args[1..]),
        Some("check-practices") => check_practices(),
        Some("check-programs") => check_programs(),
        Some("installer-test") => installer_test::run_test(&args[1..]),
        Some("sbom") => sbom(),
        Some("release-notes") => notes::run(&args[1..]),
        Some("release") => release::run(&args[1..]),
        Some("sync-blocks") if args.len() >= 3 => sync_blocks(Path::new(&args[1]), &args[2..]),
        Some("render-icon") if args.len() >= 3 => {
            let size = args
                .get(3)
                .map_or(Ok(1024), |s| s.parse::<u32>())
                .map_err(|_| "size must be a number".to_owned());
            let padding = args
                .get(4)
                .map_or(Ok(0), |s| s.parse::<u32>())
                .map_err(|_| "padding must be a whole percentage".to_owned());
            size.and_then(|size| {
                padding.and_then(|padding| {
                    render_icon(Path::new(&args[1]), Path::new(&args[2]), size, padding)
                })
            })
        }
        _ => Err(usage()),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(msg) => {
            eprintln!("xtask: {msg}");
            ExitCode::FAILURE
        }
    }
}

/// Checks the owner-editable best-practices file as it is on disk now (no rebuild needed).
fn check_practices() -> Result<(), String> {
    let path = Path::new("crates/practices/best-practices.yaml");
    let text = std::fs::read_to_string(path)
        .map_err(|e| format!("cannot read {}: {e}", path.display()))?;
    let problems = vestige_practices::problems(&text);
    if problems.is_empty() {
        let entries = vestige_practices::parse(&text).unwrap_or_default();
        let drafts: Vec<&str> = entries
            .iter()
            .filter(|e| e.draft)
            .map(|e| e.id.as_str())
            .collect();
        println!(
            "==> {}: {} entries, all rules met",
            path.display(),
            entries.len()
        );
        if !drafts.is_empty() {
            println!(
                "    {} draft(s), shown only in development builds and throwaway folders: {}",
                drafts.len(),
                drafts.join(", ")
            );
        }
        Ok(())
    } else {
        for p in &problems {
            println!("  {p}");
        }
        Err(format!("{}: {} problem(s)", path.display(), problems.len()))
    }
}

/// `cargo xtask check-programs`: the owner-editable known-programs list
/// (`crates/connections/known-programs.yaml`, guide in `docs/known-programs-editing.md`).
fn check_programs() -> Result<(), String> {
    let path = Path::new("crates/connections/known-programs.yaml");
    let text = std::fs::read_to_string(path)
        .map_err(|e| format!("cannot read {}: {e}", path.display()))?;
    let problems = vestige_connections::known::problems(&text);
    if !problems.is_empty() {
        for p in &problems {
            println!("  {p}");
        }
        return Err(format!("{}: {} problem(s)", path.display(), problems.len()));
    }
    let list = vestige_connections::known::parse(&text).map_err(|e| e.to_string())?;
    println!(
        "==> {}: {} entries, all rules met",
        path.display(),
        list.len()
    );
    for category in vestige_core::connections::KnownCategory::ALL {
        let of = |os| {
            list.iter()
                .filter(|k| k.category == category && k.os == os)
                .count()
        };
        let (win, linux) = (
            of(vestige_core::connections::Os::Windows),
            of(vestige_core::connections::Os::Linux),
        );
        if win + linux > 0 {
            println!("    {category:?}: {win} Windows, {linux} Linux");
        }
    }
    let name_only = list.iter().filter(|k| k.folders.is_empty()).count();
    println!("    name match only (no documented folder): {name_only}");
    Ok(())
}

fn usage() -> String {
    "usage: cargo xtask <ci | checksums <dir> | netcheck [--exe <path>] [--seconds <n>] | demo [--exe <path>] | privacy-scan [--history | --files <path>...] | check-practices | check-programs | installer-test [<setup.exe>] | sbom | release-notes <tag> <out> | release [--no-bundle] [--auditable] | sync-blocks <doc> <generated>... | render-icon <svg|png> <png> [size] [padding%]>".into()
}

fn ci() -> Result<(), String> {
    let steps: [&[&str]; 3] = [
        &["fmt", "--all", "--check"],
        &[
            "clippy",
            "--workspace",
            "--all-targets",
            "--locked",
            "--",
            "-D",
            "warnings",
        ],
        &["test", "--workspace", "--locked", "--no-fail-fast"],
    ];
    for args in steps {
        println!("==> cargo {}", args.join(" "));
        let status = Command::new(cargo())
            .args(args)
            .status()
            .map_err(|e| format!("could not run cargo: {e}"))?;
        if !status.success() {
            return Err(format!("`cargo {}` failed", args.join(" ")));
        }
    }
    println!("All checks passed.");
    Ok(())
}

fn cargo() -> String {
    std::env::var("CARGO").unwrap_or_else(|_| "cargo".into())
}

fn checksums(dir: &Path) -> Result<(), String> {
    let mut files: Vec<PathBuf> = fs::read_dir(dir)
        .map_err(|e| format!("cannot read {}: {e}", dir.display()))?
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|p| p.is_file() && p.file_name().is_some_and(|n| n != SUMS_FILE))
        .collect();
    files.sort();
    if files.is_empty() {
        return Err(format!("no files in {}", dir.display()));
    }

    let mut out = String::new();
    for path in &files {
        let bytes = fs::read(path).map_err(|e| format!("cannot read {}: {e}", path.display()))?;
        let name = path
            .file_name()
            .and_then(|n| n.to_str())
            .ok_or("non UTF-8 file name")?;
        // Same format as `sha256sum`, so users can verify with standard tools.
        out.push_str(&format!(
            "{}  {name}\n",
            hex::encode(Sha256::digest(&bytes))
        ));
    }
    let sums = dir.join(SUMS_FILE);
    fs::write(&sums, &out).map_err(|e| format!("cannot write {}: {e}", sums.display()))?;
    print!("{out}");
    println!("Wrote {}", sums.display());
    Ok(())
}

/// Finds `<!-- BEGIN name -->\n…<!-- END name -->` blocks: (name, start of body, end of body).
fn find_blocks(text: &str) -> Vec<(String, usize, usize)> {
    let mut blocks = Vec::new();
    let mut pos = 0;
    while let Some(rel) = text[pos..].find("<!-- BEGIN ") {
        let begin = pos + rel;
        let Some(name_end) = text[begin..].find(" -->\n").map(|i| begin + i) else {
            break;
        };
        let name = text[begin + "<!-- BEGIN ".len()..name_end].to_owned();
        let body_start = name_end + " -->\n".len();
        let end_marker = format!("<!-- END {name} -->");
        let Some(body_end) = text[body_start..].find(&end_marker).map(|i| body_start + i) else {
            break;
        };
        blocks.push((name, body_start, body_end));
        pos = body_end + end_marker.len();
    }
    blocks
}

fn sync_blocks(doc: &Path, generated: &[String]) -> Result<(), String> {
    let read =
        |p: &Path| fs::read_to_string(p).map_err(|e| format!("cannot read {}: {e}", p.display()));
    let mut fresh = std::collections::HashMap::new();
    for path in generated {
        let text = read(Path::new(path))?.replace("\r\n", "\n");
        for (name, start, end) in find_blocks(&text) {
            fresh.insert(name, text[start..end].to_owned());
        }
    }
    let mut text = read(doc)?.replace("\r\n", "\n");
    let mut updated = 0;
    // Replace from the end so earlier offsets stay valid.
    for (name, start, end) in find_blocks(&text).into_iter().rev() {
        if let Some(body) = fresh.get(&name) {
            if text[start..end] != **body {
                text.replace_range(start..end, body);
                updated += 1;
                println!("updated block {name}");
            }
        } else {
            println!("warning: no generated block named {name}");
        }
    }
    fs::write(doc, text).map_err(|e| format!("cannot write {}: {e}", doc.display()))?;
    println!("{updated} block(s) updated in {}", doc.display());
    Ok(())
}

fn render_icon(source: &Path, png: &Path, size: u32, padding: u32) -> Result<(), String> {
    use resvg::{tiny_skia, usvg};
    if padding >= 50 {
        return Err("padding must be under 50%".into());
    }
    let data = fs::read(source).map_err(|e| format!("cannot read {}: {e}", source.display()))?;
    let mut pixmap = tiny_skia::Pixmap::new(size, size).ok_or("invalid size")?;
    let inner = size as f32 * (100 - 2 * padding) as f32 / 100.0;
    let is_png = source
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("png"));
    if is_png {
        let image = tiny_skia::Pixmap::decode_png(&data)
            .map_err(|e| format!("invalid PNG {}: {e}", source.display()))?;
        let (x, y, w, h) = opaque_bounds(&image).ok_or("the PNG is fully transparent")?;
        let image = image
            .clone_rect(tiny_skia::IntRect::from_xywh(x, y, w, h).ok_or("invalid crop")?)
            .ok_or("invalid crop")?;
        let scale = inner / w.max(h) as f32;
        let dx = (size as f32 - w as f32 * scale) / 2.0;
        let dy = (size as f32 - h as f32 * scale) / 2.0;
        // Downscale in halving steps first, so the final bicubic pass stays sharp.
        let target_width = w as f32 * scale;
        let mut image = image;
        while target_width < image.width() as f32 / 2.0 {
            let half =
                tiny_skia::Pixmap::new(image.width().div_ceil(2), image.height().div_ceil(2))
                    .ok_or("invalid size")?;
            let mut half = half;
            half.draw_pixmap(
                0,
                0,
                image.as_ref(),
                &tiny_skia::PixmapPaint {
                    quality: tiny_skia::FilterQuality::Bilinear,
                    ..tiny_skia::PixmapPaint::default()
                },
                tiny_skia::Transform::from_scale(0.5, 0.5),
                None,
            );
            image = half;
        }
        let scale = inner / image.width().max(image.height()) as f32;
        pixmap.draw_pixmap(
            0,
            0,
            image.as_ref(),
            &tiny_skia::PixmapPaint {
                quality: tiny_skia::FilterQuality::Bicubic,
                ..tiny_skia::PixmapPaint::default()
            },
            tiny_skia::Transform::from_row(scale, 0.0, 0.0, scale, dx, dy),
            None,
        );
    } else {
        let tree = usvg::Tree::from_data(&data, &usvg::Options::default())
            .map_err(|e| format!("invalid SVG {}: {e}", source.display()))?;
        let (w, h) = (tree.size().width(), tree.size().height());
        let scale = inner / w.max(h);
        let dx = (size as f32 - w * scale) / 2.0;
        let dy = (size as f32 - h * scale) / 2.0;
        resvg::render(
            &tree,
            tiny_skia::Transform::from_row(scale, 0.0, 0.0, scale, dx, dy),
            &mut pixmap.as_mut(),
        );
    }
    if let Some(dir) = png.parent() {
        fs::create_dir_all(dir).map_err(|e| format!("cannot create {}: {e}", dir.display()))?;
    }
    pixmap
        .save_png(png)
        .map_err(|e| format!("cannot write {}: {e}", png.display()))?;
    println!(
        "Wrote {} ({size}×{size}, padding {padding}%)",
        png.display()
    );
    Ok(())
}

/// Smallest rectangle holding every visible pixel (alpha above 24 of 255): `(x, y, w, h)`.
fn opaque_bounds(image: &resvg::tiny_skia::Pixmap) -> Option<(i32, i32, u32, u32)> {
    let (width, height) = (image.width(), image.height());
    let (mut min_x, mut min_y, mut max_x, mut max_y) = (width, height, 0, 0);
    for (i, pixel) in image.pixels().iter().enumerate() {
        // Ignore near-invisible edge noise from the source export.
        if pixel.alpha() > 24 {
            let (x, y) = (i as u32 % width, i as u32 / width);
            min_x = min_x.min(x);
            min_y = min_y.min(y);
            max_x = max_x.max(x);
            max_y = max_y.max(y);
        }
    }
    (min_x <= max_x).then(|| {
        (
            min_x as i32,
            min_y as i32,
            max_x - min_x + 1,
            max_y - min_y + 1,
        )
    })
}
