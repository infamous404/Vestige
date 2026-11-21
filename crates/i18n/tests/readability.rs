//! Readability of the Simple view (`docs/design/simple-mode-v2.md`, section 8.1), checked in CI.
//!
//! Every Simple message (`simple-*`, and the first-run `firstrun-*`) is measured with LIX:
//! words per sentence + 100 × long words ÷ words, where a long word has more than 6 letters.
//! LIX works for French and English; below 30 is very easy, 30 to 40 easy. The build fails if:
//! - English LIX is above 30, or French LIX above 35 (French words are longer);
//! - the average sentence is above 12 words, or any sentence is above 20 words;
//! - a word from the jargon list appears.
//!
//! Each variant of a plural message counts as its own text; a placeable (`{ $count }`) counts
//! as one short word. A label with no final punctuation ("Check") counts as one sentence.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use fluent_bundle::FluentResource;
use fluent_syntax::ast::{Entry, Expression, Pattern, PatternElement};
use vestige_i18n::Locale;

const MAX_LIX_EN: f64 = 30.0;
const MAX_LIX_FR: f64 = 35.0;
const MAX_AVERAGE_SENTENCE: f64 = 12.0;
const MAX_SENTENCE: usize = 20;

/// Words never used in Simple (whole words, any case). Phrases are matched as text.
const JARGON_EN: [&str; 11] = [
    "hash",
    "process",
    "port",
    "entropy",
    "protocol",
    "ip",
    "asn",
    "http",
    "api",
    "allowlist",
    "breach database",
];
const JARGON_FR: [&str; 9] = [
    "hachage",
    "processus",
    "entropie",
    "protocole",
    "ip",
    "asn",
    "http",
    "api",
    "liste d’autorisation",
];

/// The texts of a pattern: one per select variant, placeables replaced by a short word.
fn texts(pattern: &Pattern<&str>) -> Vec<String> {
    let mut out = vec![String::new()];
    for element in &pattern.elements {
        match element {
            PatternElement::TextElement { value } => {
                for t in &mut out {
                    t.push_str(value);
                }
            }
            PatternElement::Placeable {
                expression: Expression::Select { variants, .. },
            } => {
                let mut next = Vec::new();
                for t in &out {
                    for v in variants {
                        for tail in texts(&v.value) {
                            next.push(format!("{t}{tail}"));
                        }
                    }
                }
                out = next;
            }
            PatternElement::Placeable { .. } => {
                for t in &mut out {
                    t.push('3');
                }
            }
        }
    }
    out
}

/// The Simple texts of one language, with their message ids.
fn simple_texts(locale: Locale) -> Vec<(String, String)> {
    let resource = FluentResource::try_new(locale.source().to_owned()).unwrap();
    let mut all = Vec::new();
    for entry in resource.entries() {
        if let Entry::Message(m) = entry {
            let id = m.id.name;
            if !(id.starts_with("simple-") || id.starts_with("firstrun-")) {
                continue;
            }
            if let Some(value) = &m.value {
                for text in texts(value) {
                    all.push((id.to_owned(), text.trim().to_owned()));
                }
            }
        }
    }
    all
}

fn words(sentence: &str) -> Vec<String> {
    sentence
        .split_whitespace()
        .map(|w| w.trim_matches(|c: char| !c.is_alphanumeric()).to_owned())
        .filter(|w| w.chars().any(char::is_alphanumeric))
        .collect()
}

fn sentences(text: &str) -> Vec<String> {
    let mut out: Vec<String> = text
        .split(['.', '!', '?', '…'])
        .map(str::trim)
        .filter(|s| !words(s).is_empty())
        .map(str::to_owned)
        .collect();
    if out.is_empty() && !words(text).is_empty() {
        out.push(text.to_owned());
    }
    out
}

#[derive(Debug, Default)]
struct Measure {
    words: usize,
    long_words: usize,
    sentences: usize,
    longest: usize,
}

impl Measure {
    fn add(&mut self, text: &str) {
        for s in sentences(text) {
            let w = words(&s);
            self.sentences += 1;
            self.words += w.len();
            self.long_words += w
                .iter()
                .filter(|w| w.chars().filter(|c| c.is_alphabetic()).count() > 6)
                .count();
            self.longest = self.longest.max(w.len());
        }
    }

    #[allow(clippy::cast_precision_loss)] // a few thousand words at most
    fn average_sentence(&self) -> f64 {
        self.words as f64 / self.sentences.max(1) as f64
    }

    #[allow(clippy::cast_precision_loss)]
    fn lix(&self) -> f64 {
        self.average_sentence() + 100.0 * self.long_words as f64 / self.words.max(1) as f64
    }
}

fn jargon_in(text: &str, jargon: &[&str]) -> Vec<String> {
    let lower = text.to_lowercase();
    let list = words(&lower);
    jargon
        .iter()
        .filter(|j| {
            if j.contains(' ') {
                lower.contains(*j)
            } else {
                list.iter().any(|w| w == *j)
            }
        })
        .map(|j| (*j).to_owned())
        .collect()
}

/// Measures one language and returns what breaks the rules.
fn check(locale: Locale, max_lix: f64, jargon: &[&str]) -> (Measure, Vec<String>) {
    let mut total = Measure::default();
    let mut problems = Vec::new();
    for (id, text) in simple_texts(locale) {
        total.add(&text);
        for s in sentences(&text) {
            let n = words(&s).len();
            if n > MAX_SENTENCE {
                problems.push(format!(
                    "{id}: a sentence of {n} words (at most {MAX_SENTENCE})"
                ));
            }
        }
        for j in jargon_in(&text, jargon) {
            problems.push(format!("{id}: jargon \"{j}\""));
        }
    }
    if total.lix() > max_lix {
        problems.push(format!("LIX {:.1} is above {max_lix}", total.lix()));
    }
    if total.average_sentence() > MAX_AVERAGE_SENTENCE {
        problems.push(format!(
            "average sentence {:.1} words is above {MAX_AVERAGE_SENTENCE}",
            total.average_sentence()
        ));
    }
    (total, problems)
}

#[test]
fn simple_english_is_easy_to_read() {
    let (m, problems) = check(Locale::EnCa, MAX_LIX_EN, &JARGON_EN);
    eprintln!(
        "en-CA Simple: LIX {:.1}, {:.1} words per sentence, {} sentences, longest {} words",
        m.lix(),
        m.average_sentence(),
        m.sentences,
        m.longest
    );
    assert!(m.sentences > 50, "the Simple messages were found");
    assert!(problems.is_empty(), "{problems:#?}");
}

#[test]
fn simple_french_is_easy_to_read() {
    let (m, problems) = check(Locale::FrCa, MAX_LIX_FR, &JARGON_FR);
    eprintln!(
        "fr-CA Simple: LIX {:.1}, {:.1} words per sentence, {} sentences, longest {} words",
        m.lix(),
        m.average_sentence(),
        m.sentences,
        m.longest
    );
    assert!(m.sentences > 50, "the Simple messages were found");
    assert!(problems.is_empty(), "{problems:#?}");
}

#[test]
fn the_measure_follows_the_formula() {
    // 2 sentences, 8 words, 2 long words ("computer", "passwords"): 4 + 100 × 2 / 8 = 29.
    let mut m = Measure::default();
    m.add("Your computer is fine. Change your passwords now.");
    assert_eq!((m.sentences, m.words, m.long_words), (2, 8, 2));
    assert!((m.lix() - 29.0).abs() < 0.001);
    // A label with no full stop is one sentence.
    let mut label = Measure::default();
    label.add("Check");
    assert_eq!((label.sentences, label.words), (1, 1));
}

#[test]
fn the_jargon_check_catches_what_it_should() {
    assert_eq!(jargon_in("Open port 443 found.", &JARGON_EN), ["port"]);
    assert_eq!(jargon_in("Your IP address.", &JARGON_EN), ["ip"]);
    assert!(
        jargon_in("Important report.", &JARGON_EN).is_empty(),
        "whole words only"
    );
    assert_eq!(
        jargon_in("Voir la liste d’autorisation.", &JARGON_FR),
        ["liste d’autorisation"]
    );
    assert!(jargon_in("Un processeur rapide.", &JARGON_FR).is_empty());
}

#[test]
fn plural_variants_are_measured_separately() {
    let resource = FluentResource::try_new(
        "m = { $n ->\n    [one] One site.\n   *[other] { $n } sites.\n}\n".to_owned(),
    )
    .unwrap();
    let Some(Entry::Message(m)) = resource.entries().next() else {
        panic!("one message");
    };
    assert_eq!(texts(m.value.as_ref().unwrap()), ["One site.", "3 sites."]);
}
