//! Readability of the Simple view (`docs/design/simple-mode-v2.md`, section 8.1), checked in CI.
//!
//! **Every text the Simple view can show is measured**, not only the `simple-*` messages:
//! - message ids written in the window's code (`app/ui/src`), except inside `<AdvancedOnly>`
//!   blocks and the Advanced side of `if advanced.get() { … }` choices;
//! - message ids that enums hand to the window (`message_id`, `help_message_id`, `title_id` in
//!   `app/ipc` and `vestige-core`: errors, reasons, purposes, outcomes, categories);
//! - the "Is this normal?" texts the `Explainer` builds for My computer, and the phone cards'
//!   "What someone can learn from this number".
//!
//! The scan errs on the side of measuring too much (a few Advanced-only texts are measured too).
//! Left out, each with its reason: attributions and credits (wording required by the data
//! licences, names that cannot change), the command-line tool's texts, and the few texts that
//! only Advanced shows through a code shape the scan cannot see ([`ADVANCED_BY_CODE`]).
//!
//! LIX = words per sentence + 100 × long words ÷ words (long = more than 6 letters). It works
//! for French and English; below 30 is very easy, 30 to 40 easy, 40 to 50 medium. The build
//! fails if, in either language:
//! - any sentence has more than 20 words;
//! - a text of 15 words or more has a LIX above 50 (English) or 55 (French);
//! - all texts together have a LIX above 30 (English) or 35 (French), or average more than 12
//!   words per sentence;
//! - a word from the jargon list appears.
//!
//! Each variant of a plural message counts as its own text; a placeable (`{ $count }`) counts
//! as one short word. A label with no final punctuation ("Check") counts as one sentence.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use fluent_bundle::FluentResource;
use fluent_syntax::ast::{Entry, Expression, Pattern, PatternElement};
use vestige_i18n::Locale;

const MAX_LIX_EN: f64 = 30.0;
const MAX_LIX_FR: f64 = 35.0;
const MAX_TEXT_LIX_EN: f64 = 50.0;
const MAX_TEXT_LIX_FR: f64 = 55.0;
/// Texts shorter than this are too short for a per-text LIX to mean anything.
const TEXT_LIX_FROM_WORDS: usize = 15;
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

/// Credits and licence wording: required by the data licences, full of names.
const NOT_MEASURED_PREFIXES: [&str; 6] = [
    "attribution",
    "conn-attribution",
    "settings-font-credit",
    "settings-license",
    "settings-created-by",
    "cli-",
];

/// Shown only in Advanced, through code the scan cannot follow: process numbers sit in a
/// `<Show when=advanced>` block, and the HTTP status and a firewall rule's line are built
/// outside the `<AdvancedOnly>` block that shows them.
const ADVANCED_BY_CODE: [&str; 3] = [
    "conn-details-pids",
    "sites-http-status",
    "firewall-rule-any-port",
];

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn rust_files(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            rust_files(&path, out);
        } else if path.extension().is_some_and(|e| e == "rs") {
            out.push(path);
        }
    }
}

/// The code without its `<AdvancedOnly>` blocks (nested blocks included).
fn without_advanced_blocks(src: &str) -> String {
    const OPEN: &str = "<AdvancedOnly>";
    const CLOSE: &str = "</AdvancedOnly>";
    let mut out = String::new();
    let mut depth = 0_usize;
    let mut rest = src;
    loop {
        let next_open = rest.find(OPEN);
        let next_close = rest.find(CLOSE);
        let (at, is_open) = match (next_open, next_close) {
            (Some(o), Some(c)) if o < c => (o, true),
            (_, Some(c)) => (c, false),
            (Some(o), None) => (o, true),
            (None, None) => {
                if depth == 0 {
                    out.push_str(rest);
                }
                return out;
            }
        };
        if depth == 0 {
            out.push_str(&rest[..at]);
        }
        if is_open {
            depth += 1;
            rest = &rest[at + OPEN.len()..];
        } else {
            depth = depth.saturating_sub(1);
            rest = &rest[at + CLOSE.len()..];
        }
    }
}

/// Removes the Advanced side of the two choice shapes the window uses:
/// `if advanced.get() { "advanced-id" }` and `(…, true) => "advanced-id"` match arms.
fn without_advanced_choices(src: &str) -> String {
    let mut out = String::with_capacity(src.len());
    let mut rest = src;
    while let Some(at) = rest.find("if advanced.get() {") {
        out.push_str(&rest[..at]);
        let after = &rest[at + "if advanced.get() {".len()..];
        let trimmed = after.trim_start();
        if let Some(body) = trimmed.strip_prefix('"')
            && let Some(end) = body.find('"')
        {
            out.push_str("if advanced.get() {");
            rest = &body[end + 1..];
        } else {
            out.push_str("if advanced.get() {");
            rest = after;
        }
    }
    out.push_str(rest);
    out.split('\n')
        .map(|line| match line.find(", true) => \"") {
            Some(at) => &line[..at],
            None => line,
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// String literals that look like message ids (`word-word`).
fn id_literals(src: &str) -> BTreeSet<String> {
    let mut ids = BTreeSet::new();
    for piece in src.split('"').skip(1).step_by(2) {
        let looks_like_id = piece.contains('-')
            && piece.starts_with(|c: char| c.is_ascii_lowercase())
            && piece
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-');
        if looks_like_id {
            ids.insert(piece.to_owned());
        }
    }
    ids
}

/// The bodies of every `fn <name>` in `src`, braces matched.
fn fn_bodies(src: &str, name: &str) -> Vec<String> {
    let mut bodies = Vec::new();
    let marker = format!("fn {name}(");
    let mut from = 0;
    while let Some(found) = src[from..].find(&marker) {
        let start = from + found;
        let Some(open) = src[start..].find('{').map(|o| start + o) else {
            break;
        };
        let mut depth = 0_usize;
        let mut end = open;
        for (i, c) in src[open..].char_indices() {
            match c {
                '{' => depth += 1,
                '}' => {
                    depth -= 1;
                    if depth == 0 {
                        end = open + i;
                        break;
                    }
                }
                _ => {}
            }
        }
        bodies.push(src[open..end].to_owned());
        from = end.max(start + marker.len());
    }
    bodies
}

/// Every message id the Simple view can show (see the module comment).
fn simple_ids() -> BTreeSet<String> {
    let mut ids = BTreeSet::new();
    let mut ui = Vec::new();
    rust_files(&root().join("app/ui/src"), &mut ui);
    for path in ui {
        // Development builds only: the gallery of components with fake data.
        if path.ends_with("design_preview.rs") {
            continue;
        }
        let src = std::fs::read_to_string(&path).unwrap();
        ids.extend(id_literals(&without_advanced_choices(
            &without_advanced_blocks(&src),
        )));
    }
    let mut enums = Vec::new();
    rust_files(&root().join("app/ipc/src"), &mut enums);
    rust_files(&root().join("crates/core/src"), &mut enums);
    for path in enums {
        let src = std::fs::read_to_string(&path).unwrap();
        for name in ["message_id", "message_ids", "help_message_id", "title_id"] {
            for body in fn_bodies(&src, name) {
                ids.extend(id_literals(&body));
            }
        }
    }
    let mut explainer = std::fs::read_to_string(root().join("crates/i18n/src/summary.rs")).unwrap();
    // Home's phone cards: "What someone can learn from this number" (both views).
    explainer.push_str(&std::fs::read_to_string(root().join("crates/i18n/src/phone.rs")).unwrap());
    // Home shows the report summary and its key exposures in both views (owner, 2026-11-28).
    for name in [
        "connections_brief",
        "connections_notes",
        "connections_status",
        "summary_lines",
        "summary_short_lines",
        "connections_notes_lines",
        "key_exposure",
        "profile_sentences",
        "phone_reveal_lines",
    ] {
        for body in fn_bodies(&explainer, name) {
            ids.extend(id_literals(&body));
        }
    }
    ids.retain(|id| {
        !NOT_MEASURED_PREFIXES.iter().any(|p| id.starts_with(p))
            && !ADVANCED_BY_CODE.contains(&id.as_str())
    });
    ids
}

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
fn simple_texts(locale: Locale, ids: &BTreeSet<String>) -> Vec<(String, String)> {
    let resource = FluentResource::try_new(locale.source().to_owned()).unwrap();
    let mut all = Vec::new();
    for entry in resource.entries() {
        if let Entry::Message(m) = entry
            && ids.contains(m.id.name)
            && let Some(value) = &m.value
        {
            for text in texts(value) {
                all.push((m.id.name.to_owned(), text.trim().to_owned()));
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

struct Limits {
    total_lix: f64,
    text_lix: f64,
    jargon: &'static [&'static str],
}

/// Measures one language and returns what breaks the rules.
fn check(locale: Locale, limits: &Limits) -> (Measure, usize, Vec<String>) {
    let ids = simple_ids();
    let all = simple_texts(locale, &ids);
    let mut total = Measure::default();
    let mut problems = Vec::new();
    for (id, text) in &all {
        total.add(text);
        for s in sentences(text) {
            let n = words(&s).len();
            if n > MAX_SENTENCE {
                problems.push(format!(
                    "{id}: a sentence of {n} words (at most {MAX_SENTENCE})"
                ));
            }
        }
        let mut one = Measure::default();
        one.add(text);
        if one.words >= TEXT_LIX_FROM_WORDS && one.lix() > limits.text_lix {
            problems.push(format!(
                "{id}: LIX {:.0} (at most {} for a text of {} words or more)",
                one.lix(),
                limits.text_lix,
                TEXT_LIX_FROM_WORDS
            ));
        }
        for j in jargon_in(text, limits.jargon) {
            problems.push(format!("{id}: jargon \"{j}\""));
        }
    }
    if total.lix() > limits.total_lix {
        problems.push(format!(
            "all Simple texts together: LIX {:.1} is above {}",
            total.lix(),
            limits.total_lix
        ));
    }
    if total.average_sentence() > MAX_AVERAGE_SENTENCE {
        problems.push(format!(
            "average sentence {:.1} words is above {MAX_AVERAGE_SENTENCE}",
            total.average_sentence()
        ));
    }
    let messages = all.iter().map(|(id, _)| id).collect::<BTreeSet<_>>().len();
    (total, messages, problems)
}

#[allow(clippy::print_stderr)] // The measured numbers, shown with `cargo test -- --nocapture`.
fn report(name: &str, m: &Measure, messages: usize) {
    eprintln!(
        "{name} Simple: {messages} messages, LIX {:.1}, {:.1} words per sentence, {} sentences, \
         longest {} words",
        m.lix(),
        m.average_sentence(),
        m.sentences,
        m.longest
    );
}

#[test]
fn every_simple_text_in_english_is_easy_to_read() {
    let limits = Limits {
        total_lix: MAX_LIX_EN,
        text_lix: MAX_TEXT_LIX_EN,
        jargon: &JARGON_EN,
    };
    let (m, messages, problems) = check(Locale::EnCa, &limits);
    report("en-CA", &m, messages);
    assert!(
        messages > 400,
        "the scan found the Simple texts ({messages})"
    );
    assert!(problems.is_empty(), "{problems:#?}");
}

#[test]
fn every_simple_text_in_french_is_easy_to_read() {
    let limits = Limits {
        total_lix: MAX_LIX_FR,
        text_lix: MAX_TEXT_LIX_FR,
        jargon: &JARGON_FR,
    };
    let (m, messages, problems) = check(Locale::FrCa, &limits);
    report("fr-CA", &m, messages);
    assert!(
        messages > 400,
        "the scan found the Simple texts ({messages})"
    );
    assert!(problems.is_empty(), "{problems:#?}");
}

#[test]
fn the_scan_covers_older_texts_and_skips_advanced_ones() {
    let ids = simple_ids();
    // Older texts shown in Simple: "Is this normal?", privacy notes, errors, outcomes.
    for id in [
        "simple-check",
        "firstrun-agree",
        "conn-normal-open-help",
        "conn-limits",
        "generator-privacy-clipboard",
        "ledger-webview-note",
        "settings-delete-all-body",
        "sites-approximate",
        "error-save",
    ] {
        assert!(
            ids.contains(id),
            "{id} is shown in Simple and must be measured"
        );
    }
    // Only inside <AdvancedOnly> blocks or Advanced choices.
    for id in [
        "plan-intro",
        "plan-mark-resolved",
        "generator-bits-explained",
        "conn-details-pids",
        "attribution-wmn",
    ] {
        assert!(!ids.contains(id), "{id} is not measured");
    }
}

#[test]
fn the_advanced_parts_are_removed_before_the_scan() {
    let src = r#"a "keep-me" <AdvancedOnly> "drop-me" <AdvancedOnly> "drop-too" </AdvancedOnly> </AdvancedOnly> "keep-too""#;
    let ids = id_literals(&without_advanced_blocks(src));
    assert_eq!(ids.into_iter().collect::<Vec<_>>(), ["keep-me", "keep-too"]);
    let choice = r#"tr.t(if advanced.get() { "adv-id" } else { "simple-id" })
        (true, true) => "adv-arm",
        (true, false) => "simple-arm","#;
    let ids = id_literals(&without_advanced_choices(choice));
    assert!(ids.contains("simple-id") && ids.contains("simple-arm"));
    assert!(!ids.contains("adv-id") && !ids.contains("adv-arm"));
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
