//! `cargo xtask release-notes <tag> <out>`: the draft release's text, in English and French,
//! built from files already kept up to date: the Download section of each README (links,
//! install steps, checksums and attestations, SmartScreen) and the CHANGELOG section of the
//! version. Nothing is written by hand for the release, so the notes never drift.

use std::fs;
use std::path::Path;

/// GitHub's limit for a release body.
const MAX_BODY: usize = 125_000;
const REPO: &str = "https://github.com/infamous404/Vestige";

pub(crate) fn run(args: &[String]) -> Result<(), String> {
    let [tag, out] = args else {
        return Err("usage: cargo xtask release-notes <tag> <out>".into());
    };
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let read = |name: &str| {
        fs::read_to_string(root.join(name)).map_err(|e| format!("cannot read {name}: {e}"))
    };
    let notes = build(
        tag,
        &read("README.md")?,
        &read("README.fr.md")?,
        &read("CHANGELOG.md")?,
    )?;
    fs::write(out, &notes).map_err(|e| format!("cannot write {out}: {e}"))?;
    println!(
        "==> release notes for {tag}: {} characters in {out}",
        notes.len()
    );
    Ok(())
}

pub(crate) fn build(
    tag: &str,
    readme: &str,
    readme_fr: &str,
    changelog: &str,
) -> Result<String, String> {
    let version = tag.strip_prefix('v').unwrap_or(tag);
    // The tag must have its CHANGELOG section: a release never goes out without notes.
    let changes = section(changelog, &format!("## [{version}]"), "## [")
        .ok_or_else(|| format!("CHANGELOG.md has no section for {version}"))?;
    let download = section(readme, "## Download", "\n## ").ok_or("README.md: no Download")?;
    let download_fr = section(readme_fr, "## Téléchargement", "\n## ")
        .ok_or("README.fr.md: no Téléchargement")?;
    // In-page README links point at the README itself (both languages share heading ids here).
    let download = download.replace("](#", &format!("]({REPO}#"));
    let download_fr = download_fr.replace("](#", &format!("]({REPO}/blob/main/README.fr.md#"));
    let notes = format!(
        "# Vestige {version}\n\n\
         English below, then French. / En anglais, puis en français plus bas.\n\n\
         ## Download\n\n{download}\n\
         ## What's new\n\n{changes}\n\
         ---\n\n\
         # Vestige {version} (français)\n\n\
         ## Téléchargement\n\n{download_fr}\n\
         ## Nouveautés\n\n\
         Le détail des changements est en anglais, ci-dessus et dans le \
         [journal des modifications]({REPO}/blob/main/CHANGELOG.md).\n"
    );
    if notes.len() > MAX_BODY {
        return Err(format!(
            "release notes too long: {} characters",
            notes.len()
        ));
    }
    Ok(notes)
}

/// The text after the line starting with `heading`, up to the next `end` (or the end of the text).
fn section(text: &str, heading: &str, end: &str) -> Option<String> {
    let start = text.find(heading)?;
    let body_start = start + text[start..].find('\n')? + 1;
    let body = &text[body_start..];
    let body = body.find(end).map_or(body, |i| &body[..i]);
    Some(body.trim().to_owned() + "\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn real(name: &str) -> String {
        fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join(name)).unwrap()
    }

    #[test]
    fn notes_come_from_the_readmes_and_the_changelog() {
        let notes = build(
            "v1.0.0",
            &real("README.md"),
            &real("README.fr.md"),
            &real("CHANGELOG.md"),
        )
        .unwrap();
        for file in [
            "Vestige-Setup-x64.exe",
            "vestige_amd64.deb",
            "Vestige-x86_64.AppImage",
        ] {
            let link = format!("{REPO}/releases/latest/download/{file}");
            assert_eq!(
                notes.matches(&link).count(),
                2,
                "{file}: one link per language"
            );
        }
        for needed in [
            "SHA256SUMS.txt",
            "gh attestation verify",
            "Windows protected your PC",
            "Windows a protégé votre ordinateur",
            "## What's new",
            "### Release workflow",
        ] {
            assert!(notes.contains(needed), "notes lack {needed}");
        }
        assert!(
            !notes.contains("](#"),
            "in-page links must point at the README"
        );
        // Only the 1.0.0 section, and nothing after the Download sections.
        assert!(!notes.contains("## What it does") && !notes.contains("## Ce qu’elle fait"));
    }

    #[test]
    fn a_tag_without_a_changelog_section_is_refused() {
        let err = build(
            "v9.9.9",
            "## Download\nx\n",
            "## Téléchargement\nx\n",
            "## [1.0.0]\nx\n",
        );
        assert!(err.unwrap_err().contains("9.9.9"));
        let ok = build(
            "v1.0.0",
            "## Download\nd\n## Next\n",
            "## Téléchargement\nt\n",
            "## [1.0.0] — x\nnew\n## [0.9.0]\nold\n",
        )
        .unwrap();
        assert!(ok.contains("new") && !ok.contains("old") && !ok.contains("Next"));
    }
}
