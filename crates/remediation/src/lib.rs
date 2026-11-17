//! Remediation cards: one YAML file per platform in `guides/`, both languages, each step checked
//! against the platform's official help page (source URL and date recorded), unverified steps
//! marked as such. Embedded at build time; opening a card never touches the network.
//!
//! Structure: `schema/guide.schema.json` (checked in CI by `xtask/tests/guides_schema.rs`).
//! Rules the schema cannot express are checked here by [`validate`].

use std::collections::BTreeSet;

use vestige_core::CalendarDate;
use vestige_core::remediation::Card;

include!(concat!(env!("OUT_DIR"), "/guides.rs"));

/// The JSON schema every guide follows.
pub const SCHEMA: &str = include_str!("../schema/guide.schema.json");

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum GuideError {
    #[error("{file}: not a valid guide: {message}")]
    Parse { file: String, message: String },
    #[error("{file}: {problems:?}")]
    Invalid { file: String, problems: Vec<String> },
}

/// Parses one guide (YAML) and checks it.
pub fn parse(file: &str, yaml: &str) -> Result<Card, GuideError> {
    let card: Card = serde_saphyr::from_str(yaml).map_err(|e| GuideError::Parse {
        file: file.to_owned(),
        message: e.to_string(),
    })?;
    let problems = validate(file, &card);
    if problems.is_empty() {
        Ok(card)
    } else {
        Err(GuideError::Invalid {
            file: file.to_owned(),
            problems,
        })
    }
}

/// Every bundled guide, sorted by id. Fails if any guide is invalid (CI catches this first).
pub fn load_all() -> Result<Vec<Card>, GuideError> {
    GUIDES
        .iter()
        .map(|(file, yaml)| parse(file, yaml))
        .collect()
}

fn date(s: &str) -> Option<CalendarDate> {
    let mut parts = s.split('-');
    let (y, m, d) = (parts.next()?, parts.next()?, parts.next()?);
    if parts.next().is_some() || y.len() != 4 || m.len() != 2 || d.len() != 2 {
        return None;
    }
    let date = CalendarDate {
        year: y.parse().ok()?,
        month: m.parse().ok()?,
        day: d.parse().ok()?,
    };
    ((1..=12).contains(&date.month) && (1..=31).contains(&date.day)).then_some(date)
}

/// Rules beyond the schema. Returns every problem found (empty = valid).
#[must_use]
pub fn validate(file: &str, card: &Card) -> Vec<String> {
    let mut problems = Vec::new();
    let mut fail = |p: String| problems.push(p);

    if card.id != file {
        fail(format!(
            "id `{}` must match the file name `{file}`",
            card.id
        ));
    }
    if card.name.trim().is_empty() {
        fail("name is empty".into());
    }
    if card.domains.is_empty() {
        fail("no domains".into());
    }
    let Some(last_verified) = date(&card.last_verified) else {
        fail(format!(
            "last_verified `{}` is not YYYY-MM-DD",
            card.last_verified
        ));
        return problems;
    };

    let mut source_ids = BTreeSet::new();
    let mut newest = None;
    if card.sources.is_empty() {
        fail("no sources".into());
    }
    for s in &card.sources {
        if !source_ids.insert(s.id.as_str()) {
            fail(format!("source id `{}` is used twice", s.id));
        }
        if !s.url.starts_with("https://") || s.url.contains(char::is_whitespace) {
            fail(format!(
                "source `{}`: URL must be https without spaces",
                s.id
            ));
        }
        if !matches!(s.lang.as_str(), "en" | "fr") {
            fail(format!("source `{}`: lang must be en or fr", s.id));
        }
        match date(&s.checked) {
            Some(d) => newest = newest.max(Some(d)),
            None => fail(format!(
                "source `{}`: checked `{}` is not YYYY-MM-DD",
                s.id, s.checked
            )),
        }
    }
    if newest.is_some_and(|n| n != last_verified) {
        fail("last_verified must be the date of the most recently checked source".into());
    }

    if card.actions.is_empty() {
        fail("no actions".into());
    }
    let mut action_ids = BTreeSet::new();
    for a in &card.actions {
        let at = format!("action `{}`", a.id);
        if !action_ids.insert(a.id.as_str()) {
            fail(format!("{at}: id used twice"));
        }
        for (what, text) in [("title", &a.title), ("body", &a.body)] {
            if text.en.trim().is_empty() || text.fr.trim().is_empty() {
                fail(format!("{at}: {what} needs both English and French"));
            }
        }
        if let Some(path) = &a.path {
            for (lang, steps) in [("en", &path.en), ("fr", &path.fr)] {
                if steps.is_empty() || steps.iter().any(|s| s.trim().is_empty()) {
                    fail(format!("{at}: path ({lang}) is empty"));
                }
            }
        }
        if a.sources.is_empty() {
            fail(format!("{at}: no source"));
        }
        for id in &a.sources {
            if !source_ids.contains(id.as_str()) {
                fail(format!("{at}: unknown source `{id}`"));
            }
        }
        // "Verified" in a language means checked against a page in that language.
        for (lang, verified) in [("en", a.verified.en), ("fr", a.verified.fr)] {
            let has_source = a
                .sources
                .iter()
                .filter_map(|id| card.source(id))
                .any(|s| s.lang == lang);
            if verified && !has_source {
                fail(format!(
                    "{at}: marked verified in {lang} but cites no {lang} source"
                ));
            }
        }
    }
    problems
}

#[cfg(test)]
mod tests {
    use super::*;

    const GOOD: &str = r#"
id: sample
name: Sample
domains: [sample.example.com]
wmn_sites: [Sample]
last_verified: 2026-11-15
sources:
  - id: help-en
    url: https://help.example.com/en/password
    lang: en
    title: Change your password
    checked: 2026-11-15
  - id: help-fr
    url: https://help.example.com/fr/password
    lang: fr
    title: Changer votre mot de passe
    checked: 2026-11-14
actions:
  - id: password
    kind: password
    title: { en: Change your password, fr: Changer votre mot de passe }
    body: { en: Use a new one., fr: Utilisez-en un nouveau. }
    path:
      en: [Settings, Security, Password]
      fr: [Paramètres, Sécurité, Mot de passe]
    verified: { en: true, fr: true }
    sources: [help-en, help-fr]
"#;

    #[test]
    fn a_good_guide_parses() {
        let card = parse("sample", GOOD).unwrap();
        assert_eq!(card.actions[0].path.as_ref().unwrap().fr[0], "Paramètres");
        assert!(card.covers_domain("www.sample.example.com") || card.covers_domain("example.com"));
    }

    #[test]
    fn missing_french_is_rejected() {
        let yaml = GOOD.replace("fr: Changer votre mot de passe }", "fr: \"\" }");
        assert!(matches!(
            parse("sample", &yaml),
            Err(GuideError::Invalid { .. })
        ));
        let yaml = GOOD.replace(
            "body: { en: Use a new one., fr: Utilisez-en un nouveau. }",
            "body: { en: Use a new one. }",
        );
        assert!(matches!(
            parse("sample", &yaml),
            Err(GuideError::Parse { .. })
        ));
    }

    #[test]
    fn last_verified_is_required_and_consistent() {
        let yaml = GOOD.replace("last_verified: 2026-11-15\n", "");
        assert!(matches!(
            parse("sample", &yaml),
            Err(GuideError::Parse { .. })
        ));
        let yaml = GOOD.replace("last_verified: 2026-11-15", "last_verified: 2026-11-01");
        let Err(GuideError::Invalid { problems, .. }) = parse("sample", &yaml) else {
            panic!("should fail");
        };
        assert!(problems[0].contains("most recently checked"));
        let yaml = GOOD.replace("last_verified: 2026-11-15", "last_verified: soon");
        assert!(parse("sample", &yaml).is_err());
    }

    #[test]
    fn verified_needs_a_source_in_that_language() {
        let yaml = GOOD.replace("sources: [help-en, help-fr]", "sources: [help-en]");
        let Err(GuideError::Invalid { problems, .. }) = parse("sample", &yaml) else {
            panic!("should fail");
        };
        assert!(
            problems.iter().any(|p| p.contains("verified in fr")),
            "{problems:?}"
        );
        let yaml = yaml.replace(
            "verified: { en: true, fr: true }",
            "verified: { en: true, fr: false }",
        );
        assert!(
            parse("sample", &yaml).is_ok(),
            "unverified French is allowed, and shown"
        );
    }

    #[test]
    fn unknown_fields_and_wrong_ids_are_rejected() {
        let yaml = GOOD.replace("name: Sample", "name: Sample\nsponsor: Acme");
        assert!(matches!(
            parse("sample", &yaml),
            Err(GuideError::Parse { .. })
        ));
        assert!(matches!(
            parse("other", GOOD),
            Err(GuideError::Invalid { .. })
        ));
        let yaml = GOOD.replace(
            "url: https://help.example.com/en/password",
            "url: http://help.example.com",
        );
        assert!(parse("sample", &yaml).is_err());
    }

    #[test]
    fn every_bundled_guide_is_valid() {
        let cards = load_all().unwrap();
        assert!(
            (10..=15).contains(&cards.len()),
            "10 to 15 cards (found {})",
            cards.len()
        );
        let mut domains = BTreeSet::new();
        for card in &cards {
            for d in &card.domains {
                assert!(domains.insert(d.clone()), "domain {d} is in two cards");
            }
        }
    }
}
