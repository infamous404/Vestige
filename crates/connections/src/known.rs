//! The reviewed list of known programs (`known-programs.yaml`), embedded at build time.

use vestige_core::connections::KnownProgram;

const LIST: &str = include_str!("../known-programs.yaml");

/// The list could not be read (prevented by the tests below).
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("the known-programs list is invalid: {0}")]
pub struct ListError(String);

/// Every entry of the reviewed list.
///
/// # Errors
/// If the embedded file does not parse (the tests make that a build failure in CI).
pub fn load() -> Result<Vec<KnownProgram>, ListError> {
    parse(LIST)
}

/// Parses a list in the `known-programs.yaml` format (unknown fields are refused).
///
/// # Errors
/// If the text does not parse.
pub fn parse(text: &str) -> Result<Vec<KnownProgram>, ListError> {
    serde_saphyr::from_str(text).map_err(|e| ListError(e.to_string()))
}

/// Everything wrong with a list file, one line each (empty when it is fine). Used by
/// `cargo xtask check-programs` and the tests.
#[must_use]
pub fn problems(text: &str) -> Vec<String> {
    match parse(text) {
        Ok(list) => validate(&list),
        Err(e) => vec![e.to_string()],
    }
}

/// Problems with the list, one line each (empty when it is fine).
#[must_use]
pub fn validate(list: &[KnownProgram]) -> Vec<String> {
    let mut problems = Vec::new();
    let mut ids = std::collections::BTreeSet::new();
    let mut names = std::collections::BTreeSet::new();
    for k in list {
        if !ids.insert(k.id.clone()) {
            problems.push(format!("{}: duplicate id", k.id));
        }
        if k.names.is_empty() {
            problems.push(format!("{}: no process name", k.id));
        }
        for n in &k.names {
            if *n != n.to_lowercase() || n.trim() != n || n.is_empty() {
                problems.push(format!(
                    "{}: name {n:?} must be lower case, no spaces",
                    k.id
                ));
            }
            if k.os == vestige_core::connections::Os::Linux && n.len() > 15 {
                problems.push(format!("{}: Linux names are at most 15 characters", k.id));
            }
            if !names.insert((k.os, n.clone())) {
                problems.push(format!("{}: name {n} is on two entries", k.id));
            }
        }
        for f in &k.folders {
            if *f != f.to_lowercase() || !(f.ends_with('\\') || f.ends_with('/')) {
                problems.push(format!(
                    "{}: folder {f:?} must be lower case and end with a separator",
                    k.id
                ));
            }
        }
        let own_doc = k.source.starts_with("docs/") && k.publisher == "infamous404 (Vestige)";
        if !(k.source.starts_with("https://") || own_doc) {
            problems.push(format!("{}: source must be an https page", k.id));
        }
        let d = k.last_verified.as_bytes();
        let date_ok = d.len() == 10
            && d[4] == b'-'
            && d[7] == b'-'
            && d.iter()
                .enumerate()
                .all(|(i, c)| i == 4 || i == 7 || c.is_ascii_digit());
        if !date_ok {
            problems.push(format!("{}: last_verified must be YYYY-MM-DD", k.id));
        }
        // Sourcing rule (owner, 2026-11-18): an official page for the program, and the process
        // name from the publisher's documentation, or else from the project's own public source
        // code (a public https link), said so in the app. Never a third-party site, and never
        // anything observed on a particular computer.
        match (&k.name_documented, &k.name_source) {
            (false, None) => problems.push(format!(
                "{}: name_documented is false, so name_source (a public source-code link) is required",
                k.id
            )),
            (false, Some(s)) if !s.starts_with("https://") => {
                problems.push(format!(
                    "{}: name_source must be an https link to the project's own public source code",
                    k.id
                ));
            }
            (true, Some(_)) => problems.push(format!(
                "{}: name_source is only for names the publisher does not document",
                k.id
            )),
            _ => {}
        }
        if k.description.en.trim().is_empty() || k.description.fr.trim().is_empty() {
            problems.push(format!("{}: description needs en and fr", k.id));
        }
        if k.description.fr.contains('\'') {
            problems.push(format!(
                "{}: French text uses typographic apostrophes (’)",
                k.id
            ));
        }
    }
    problems
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn the_list_parses_and_follows_its_rules() {
        let list = load().unwrap();
        assert!(list.len() >= 10);
        let problems = validate(&list);
        assert!(problems.is_empty(), "{problems:#?}");
    }

    #[test]
    fn own_docs_sources_exist() {
        for k in load().unwrap() {
            if let Some(path) = k.source.strip_prefix("docs/") {
                let file = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                    .join("../../docs")
                    .join(path);
                assert!(file.exists(), "{}: {} not found", k.id, k.source);
            }
        }
    }
}
