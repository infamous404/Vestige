//! Language rules, checked in CI:
//! - banned French terms (anglicisms and words the OQLF advises against) in every French text the
//!   user sees: the French message file and the French fields of the data files;
//! - missing keys: every message exists in both languages (also in `translations.rs`);
//! - orphan keys: every message is used somewhere in the code;
//! - pseudo-locale: every message survives the pseudo-locale transform (longer text, accents)
//!   with its placeables intact, so the browser-preview layout check (`#pseudo`) shows real text.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use fluent_bundle::FluentResource;
use fluent_syntax::ast::{Entry, Expression, InlineExpression, Pattern, PatternElement};
use vestige_i18n::{Locale, pseudo};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// Banned terms and the word to use instead. Matched as whole words, case-insensitively, in
/// visible text only (not in message ids, variables or example addresses).
const BANNED_FR: [(&str, &str); 6] = [
    ("cryptage", "chiffrement"),
    ("crypter", "chiffrer"),
    ("e-mail", "courriel"),
    ("email", "courriel"),
    ("phishing", "hameçonnage"),
    ("cookie", "témoin"),
];

/// Visible text of a pattern: text elements and the text of select variants; placeables
/// (`{ $name }`) are left out.
fn visible(pattern: &Pattern<&str>, out: &mut String) {
    for element in &pattern.elements {
        match element {
            PatternElement::TextElement { value } => out.push_str(value),
            PatternElement::Placeable { expression } => match expression {
                Expression::Select { variants, .. } => {
                    for v in variants {
                        out.push(' ');
                        visible(&v.value, out);
                    }
                }
                Expression::Inline(InlineExpression::StringLiteral { value }) => {
                    out.push_str(value);
                }
                Expression::Inline(_) => out.push(' '),
            },
        }
    }
}

fn banned_in(text: &str) -> Vec<&'static str> {
    // Words, keeping inner dashes and apostrophes; tokens with `@` (example addresses) skipped.
    let lower = text.to_lowercase();
    let words: Vec<&str> = lower
        .split(|c: char| !(c.is_alphanumeric() || c == '-' || c == '@' || c == '.'))
        .map(|w| w.trim_matches(['-', '.']))
        .filter(|w| !w.contains('@'))
        .collect();
    BANNED_FR
        .iter()
        .filter(|(term, _)| {
            words.iter().any(|w| {
                *w == *term
                    || w.strip_suffix('s') == Some(*term)
                    || w.starts_with(&format!("{term}-"))
            })
        })
        .map(|(term, _)| *term)
        .collect()
}

#[test]
fn no_banned_terms_in_french_messages() {
    let resource = FluentResource::try_new(Locale::FrCa.source().to_owned()).unwrap();
    let mut problems = Vec::new();
    for entry in resource.entries() {
        if let Entry::Message(m) = entry
            && let Some(value) = &m.value
        {
            let mut text = String::new();
            visible(value, &mut text);
            for term in banned_in(&text) {
                problems.push(format!("fr message {}: « {term} »", m.id.name));
            }
        }
    }
    assert!(problems.is_empty(), "{problems:#?}\nUse: {BANNED_FR:?}");
}

/// French values in the YAML data files: the text after `fr:` (all values are single-line).
fn french_yaml_values(text: &str) -> Vec<(usize, String)> {
    text.lines()
        .enumerate()
        .filter_map(|(i, line)| {
            line.trim_start()
                .strip_prefix("fr:")
                .map(|rest| (i + 1, rest.to_owned()))
        })
        .collect()
}

#[test]
fn no_banned_terms_in_french_data_files() {
    let r = root();
    let mut files: Vec<PathBuf> = std::fs::read_dir(r.join("crates/remediation/guides"))
        .unwrap()
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|x| x == "yaml"))
        .collect();
    files.push(r.join("crates/practices/best-practices.yaml"));
    files.push(r.join("crates/connections/known-programs.yaml"));
    let mut problems = Vec::new();
    let mut checked = 0;
    for file in &files {
        let text = std::fs::read_to_string(file).unwrap();
        for (line, value) in french_yaml_values(&text) {
            checked += 1;
            for term in banned_in(&value) {
                problems.push(format!("{}:{line}: « {term} »", file.display()));
            }
        }
    }
    assert!(checked > 50, "only {checked} French values found");
    assert!(problems.is_empty(), "{problems:#?}\nUse: {BANNED_FR:?}");
}

#[test]
fn the_banned_term_check_catches_what_it_should() {
    assert_eq!(banned_in("Le cryptage de vos courriels"), vec!["cryptage"]);
    assert_eq!(banned_in("Un e-mail suspect"), vec!["e-mail"]);
    assert_eq!(banned_in("Des cookies tiers"), vec!["cookie"]);
    assert_eq!(banned_in("Hameçonnage ou phishing"), vec!["phishing"]);
    assert!(banned_in("Écrivez à nom@example.com, chiffrement activé").is_empty());
    assert!(banned_in("Adresse courriel").is_empty());
}

fn message_ids(locale: Locale) -> BTreeSet<String> {
    let resource = FluentResource::try_new(locale.source().to_owned()).unwrap();
    resource
        .entries()
        .filter_map(|e| match e {
            Entry::Message(m) => Some(m.id.name.to_owned()),
            _ => None,
        })
        .collect()
}

#[test]
fn no_missing_keys_in_either_language() {
    let en = message_ids(Locale::EnCa);
    let fr = message_ids(Locale::FrCa);
    let only_en: Vec<_> = en.difference(&fr).collect();
    let only_fr: Vec<_> = fr.difference(&en).collect();
    assert!(
        only_en.is_empty() && only_fr.is_empty(),
        "missing in fr: {only_en:?}; missing in en: {only_fr:?}"
    );
}

/// Ids built at run time from a prefix (`format!("{prefix}{name}")` or a lookup table): the
/// prefix is checked instead of the whole id. Keep this list short and explained.
const DYNAMIC_PREFIXES: [&str; 0] = [];

#[test]
fn no_orphan_keys() {
    let r = root();
    let mut code = String::new();
    let mut stack = vec![r.join("app"), r.join("crates")];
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
                if !matches!(name, "target" | "dist" | "data" | "tests" | "gen") {
                    stack.push(path);
                }
            } else if path.extension().is_some_and(|x| x == "rs") {
                code.push_str(&std::fs::read_to_string(&path).unwrap_or_default());
            }
        }
    }
    let orphans: Vec<String> = message_ids(Locale::EnCa)
        .into_iter()
        .filter(|id| !code.contains(&format!("\"{id}\"")))
        .filter(|id| !DYNAMIC_PREFIXES.iter().any(|p| id.starts_with(p)))
        .collect();
    assert!(
        orphans.is_empty(),
        "messages never used in the code (delete them, or use them): {orphans:?}"
    );
}

#[test]
fn every_message_survives_the_pseudo_locale() {
    let resource = FluentResource::try_new(Locale::EnCa.source().to_owned()).unwrap();
    for entry in resource.entries() {
        if let Entry::Message(m) = entry
            && let Some(value) = &m.value
        {
            let mut text = String::new();
            visible(value, &mut text);
            let p = pseudo(&text);
            assert!(p.starts_with('[') && p.ends_with(']'), "{}", m.id.name);
            assert!(
                p.chars().count() >= text.chars().count(),
                "{}: pseudo text must not be shorter",
                m.id.name
            );
        }
    }
    // Placeables and markup survive untouched; letters get accents; length grows ~40%.
    let p = pseudo("Found in { $count } breaches");
    assert!(p.contains("{ $count }"), "{p}");
    assert!(p.contains('ƒ') || p.contains('Ƒ'), "{p}");
    assert!(p.chars().count() >= ("Found in { $count } breaches".len() * 13) / 10);
}
