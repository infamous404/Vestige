//! The best-practices data file (`best-practices.yaml`), embedded at build time.
//!
//! The owner edits that file by hand (`docs/best-practices-editing.md`); [`load`] parses it and
//! [`problems`] applies the rules from `vestige_core::practices`. The same check runs in the tests
//! and in `cargo xtask check-practices`.

use vestige_core::practices::{Practice, validate};

/// The data file as written in the repository.
pub const DATA: &str = include_str!("../best-practices.yaml");

/// The data file could not be read.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("best-practices.yaml could not be read: {0}")]
pub struct LoadError(pub String);

/// Parses YAML text in the data file's format.
///
/// # Errors
/// [`LoadError`] with the parser's message (line and column) when the text is not valid.
pub fn parse(text: &str) -> Result<Vec<Practice>, LoadError> {
    serde_saphyr::from_str(text).map_err(|e| LoadError(e.to_string()))
}

/// The bundled entries.
///
/// # Errors
/// See [`parse`].
pub fn load() -> Result<Vec<Practice>, LoadError> {
    parse(DATA)
}

/// The bundled entries the app shows: every entry except drafts (`draft: true`), which wait
/// for the owner's review.
///
/// # Errors
/// See [`parse`].
pub fn published() -> Result<Vec<Practice>, LoadError> {
    Ok(load()?.into_iter().filter(|p| !p.draft).collect())
}

/// Everything wrong with `text`: a parse error, or one line per rule broken.
#[must_use]
pub fn problems(text: &str) -> Vec<String> {
    match parse(text) {
        Ok(entries) => validate(&entries),
        Err(e) => vec![e.to_string()],
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn drafts_never_reach_the_app() {
        let all = load().unwrap();
        let shown = published().unwrap();
        assert!(shown.iter().all(|p| !p.draft));
        assert_eq!(
            shown.len(),
            all.iter().filter(|p| !p.draft).count(),
            "every reviewed entry is shown"
        );
        let draft = parse(
            "- id: x
  draft: true
  category: learning
  name: X
  purpose: {en: a, fr: b}
  licence: MIT
  open_source: yes
  maintenance: {en: a, fr: b}
  audit: {en: a, fr: b}
  url: https://example.com/
  source: [https://example.com/]
  last_verified: 2026-11-21
",
        )
        .unwrap();
        assert!(draft[0].draft);
    }

    #[test]
    fn the_bundled_file_follows_every_rule() {
        let problems = problems(DATA);
        assert!(problems.is_empty(), "{problems:#?}");
        assert!(load().unwrap().len() >= 12);
    }

    #[test]
    fn a_missing_field_or_language_fails() {
        let without_source = DATA.replacen("  source:\n", "  sources_missing:\n", 1);
        assert!(!problems(&without_source).is_empty());
        let without_french = DATA.replacen("\n    fr: ", "\n    xx: ", 1);
        assert!(!problems(&without_french).is_empty());
        let without_date = DATA.replacen("  last_verified: 2026-11-17\n", "", 1);
        assert!(!problems(&without_date).is_empty());
    }

    #[test]
    fn excluded_entries_stay_out() {
        let lower = DATA.to_lowercase();
        // Owner's decisions: no closed-source debloat tool, no Quebec projects (yet).
        for name in ["shutup10", "fleurdelix", "oriso", "souveraines"] {
            assert!(!lower.contains(name), "{name}");
        }
    }
}
