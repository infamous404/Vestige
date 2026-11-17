//! `docs/scoring.md` must match the code: the weights tables and every worked example are
//! rendered here from `ScoringWeights::DEFAULT` and `scoring::examples`, and compared with the
//! marked blocks in the docs. On mismatch, the expected markdown is written to
//! `target/tmp/scoring_docs_expected.md` so the docs can be updated.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::fmt::Write as _;

use vestige_core::scoring::{
    BreachRef, Decay, ExposureKind, Factor, Finding, Level, MAX_SCORE, RecencyBucket, ScoreReport,
    ScoringWeights, examples, score,
};

const DOCS: &str = include_str!("../../../docs/scoring.md");

fn factor_name(f: Factor) -> &'static str {
    match f {
        Factor::ExposedData => "Exposed data types",
        Factor::ExposedPassword => "Exposed password",
        Factor::Recency => "Recent breaches",
        Factor::BreachCount => "Number of breaches",
        Factor::PublicProfiles => "Public profiles",
    }
}

fn kind_name(k: ExposureKind) -> &'static str {
    match k {
        ExposureKind::Passwords => "Passwords",
        ExposureKind::Financial => "Financial data",
        ExposureKind::GovernmentId => "Government ID",
        ExposureKind::Sensitive => "Sensitive personal data",
        ExposureKind::Phone => "Phone number",
        ExposureKind::Address => "Home address",
        ExposureKind::BirthDate => "Date of birth",
        ExposureKind::Name => "Name",
        ExposureKind::Username => "Username",
        ExposureKind::Location => "IP address / location",
    }
}

fn kind_includes(k: ExposureKind) -> &'static str {
    match k {
        ExposureKind::Passwords => "passwords, password hints, security answers, auth tokens",
        ExposureKind::Financial => "card and bank numbers, credit status, transactions",
        ExposureKind::GovernmentId => "SIN/SSN, passport, driver's licence, other IDs",
        ExposureKind::Sensitive => {
            "health, sexual orientation, religion, ethnicity, private messages, biometrics, \
             breaches flagged sensitive"
        }
        ExposureKind::Phone => "phone numbers",
        ExposureKind::Address => "physical addresses",
        ExposureKind::BirthDate => "dates of birth",
        ExposureKind::Name => "names",
        ExposureKind::Username => "usernames, messenger IDs",
        ExposureKind::Location => "IP addresses, geographic locations",
    }
}

fn level_name(l: Level) -> &'static str {
    match l {
        Level::Low => "Low",
        Level::Medium => "Medium",
        Level::High => "High",
    }
}

fn decay_text(d: Decay) -> String {
    let parts: Vec<String> = d.0.iter().map(|p| format!("{p}%")).collect();
    match parts.split_last() {
        Some((last, rest)) if !rest.is_empty() => format!("{}, then {last}", rest.join(", ")),
        Some((last, _)) => last.clone(),
        None => String::new(),
    }
}

fn group(n: u64) -> String {
    let s = n.to_string();
    let mut out = String::new();
    for (i, ch) in s.chars().enumerate() {
        if i > 0 && (s.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(ch);
    }
    out
}

fn date_text(d: Option<vestige_core::BreachDate>) -> String {
    d.map_or_else(|| "date unknown".into(), |d| d.to_string())
}

fn bucket_text(b: RecencyBucket) -> &'static str {
    match b {
        RecencyBucket::Under1Year => "under 1 year",
        RecencyBucket::From1To2Years => "1–2 years",
        RecencyBucket::From2To4Years => "2–4 years",
        RecencyBucket::From4To8Years => "4–8 years",
        RecencyBucket::Older => "8+ years",
        RecencyBucket::Unknown => "date unknown",
    }
}

fn breach_text(b: &BreachRef) -> String {
    if b.verified {
        b.title.clone()
    } else {
        format!("{} (unverified)", b.title)
    }
}

fn finding_text(f: &Finding) -> String {
    let half = if f.unverified() { " ½" } else { "" };
    match f {
        Finding::ExposedData { kind, breaches, .. } => {
            let names: Vec<String> = breaches.iter().map(breach_text).collect();
            format!("{} ({}){half}", kind_name(*kind), names.join(", "))
        }
        Finding::ExposedPassword { times_seen, common } => format!(
            "Password seen {} times{}",
            group(*times_seen),
            if *common { " (common)" } else { "" }
        ),
        Finding::RecentBreach {
            breach,
            date,
            bucket,
        } => format!(
            "{} ({}): {}{half}",
            breach_text(breach),
            date_text(*date),
            bucket_text(*bucket)
        ),
        Finding::BreachListed { breach, date } => {
            format!("{} ({}){half}", breach_text(breach), date_text(*date))
        }
        Finding::PublicProfile { site, sensitive } => {
            format!("{site}{}", if *sensitive { " (sensitive)" } else { "" })
        }
    }
}

fn render_weights(w: &ScoringWeights) -> String {
    let mut s = String::new();
    let d = &w.exposed_data;
    writeln!(
        s,
        "**Exposed data types**: cap {}, diminishing returns {}.",
        d.cap,
        decay_text(d.decay)
    )
    .unwrap();
    writeln!(s).unwrap();
    writeln!(s, "| Data kind | Points | Includes |").unwrap();
    writeln!(s, "|---|--:|---|").unwrap();
    for k in ExposureKind::ALL {
        writeln!(
            s,
            "| {} | {} | {} |",
            kind_name(k),
            d.weight(k),
            kind_includes(k)
        )
        .unwrap();
    }
    writeln!(s).unwrap();

    let p = &w.exposed_password;
    writeln!(
        s,
        "**Exposed password** (Pwned Passwords): cap {}, diminishing returns {}.",
        p.cap,
        decay_text(p.decay)
    )
    .unwrap();
    writeln!(s).unwrap();
    writeln!(s, "| Checked password | Points |").unwrap();
    writeln!(s, "|---|--:|").unwrap();
    writeln!(s, "| Seen at least once | {} |", p.exposed).unwrap();
    writeln!(
        s,
        "| Seen {}+ times (common) | {} |",
        group(p.common_threshold),
        p.common
    )
    .unwrap();
    writeln!(s).unwrap();

    let r = &w.recency;
    writeln!(s, "**Recent breaches** (per breach, by age on the scan date): cap {}, diminishing returns {}.", r.cap, decay_text(r.decay)).unwrap();
    writeln!(s).unwrap();
    writeln!(s, "| Breach age | Points |").unwrap();
    writeln!(s, "|---|--:|").unwrap();
    for (label, pts) in [
        ("Under 1 year", r.under_1_year),
        ("1 to 2 years", r.from_1_to_2_years),
        ("2 to 4 years", r.from_2_to_4_years),
        ("4 to 8 years", r.from_4_to_8_years),
        ("8 years or more", r.older),
        ("Date unknown", r.unknown_date),
    ] {
        writeln!(s, "| {label} | {pts} |").unwrap();
    }
    writeln!(s).unwrap();

    let b = &w.breach_count;
    writeln!(
        s,
        "**Number of breaches**: {} points per breach, cap {}, diminishing returns {}.",
        b.per_breach,
        b.cap,
        decay_text(b.decay)
    )
    .unwrap();
    writeln!(s).unwrap();

    let pr = &w.public_profiles;
    writeln!(s, "**Public profiles** (confirmed results only): {} points per profile, {} for a sensitive site, cap {}, diminishing returns {}.", pr.per_profile, pr.sensitive_profile, pr.cap, decay_text(pr.decay)).unwrap();
    writeln!(s).unwrap();

    writeln!(
        s,
        "**Unverified breaches**: items backed only by unverified breaches count at {}% (marked ½ in the examples).",
        w.unverified_percent
    )
    .unwrap();
    writeln!(s).unwrap();

    let l = &w.levels;
    writeln!(
        s,
        "**Levels**: Low 0–{}, Medium {}–{}, High {}–{}. Hard cap: {}. Weights version: {}.",
        l.medium_from - 1,
        l.medium_from,
        l.high_from - 1,
        l.high_from,
        MAX_SCORE,
        MAX_SCORE,
        w.version
    )
    .unwrap();
    s
}

fn render_example(ex: &examples::Example, report: &ScoreReport, detailed: bool) -> String {
    let mut s = String::new();
    if report.contributions().next().is_none() {
        writeln!(s, "No findings: every factor is 0.").unwrap();
    } else if detailed {
        writeln!(s, "| Factor | Finding | Base | Weight | Points |").unwrap();
        writeln!(s, "|---|---|--:|--:|--:|").unwrap();
        for f in report
            .factors
            .iter()
            .filter(|f| !f.contributions.is_empty())
        {
            for c in &f.contributions {
                let pts = if c.points == c.decayed {
                    c.points.to_string()
                } else {
                    format!("{} → {} (cap)", c.decayed, c.points)
                };
                writeln!(
                    s,
                    "| {} | {} | {} | {}% | {pts} |",
                    factor_name(f.factor),
                    finding_text(&c.finding),
                    c.base,
                    c.weight_percent
                )
                .unwrap();
            }
            writeln!(
                s,
                "| {} | *subtotal (cap {})* | | | **{}** |",
                factor_name(f.factor),
                f.cap,
                f.points
            )
            .unwrap();
        }
    } else {
        writeln!(s, "| Factor | Findings | Before cap | Cap | Points |").unwrap();
        writeln!(s, "|---|--:|--:|--:|--:|").unwrap();
        for f in report
            .factors
            .iter()
            .filter(|f| !f.contributions.is_empty())
        {
            writeln!(
                s,
                "| {} | {} | {} | {} | **{}** |",
                factor_name(f.factor),
                f.contributions.len(),
                f.uncapped,
                f.cap,
                f.points
            )
            .unwrap();
        }
    }
    writeln!(s).unwrap();
    if report.hard_capped() {
        writeln!(
            s,
            "Total before the hard cap: {}. Capped at {}.",
            report.total_before_hard_cap, MAX_SCORE
        )
        .unwrap();
        writeln!(s).unwrap();
    }
    writeln!(
        s,
        "**Score: {} ({})**. Exact total {}. Example id: `{}`.",
        report.score,
        level_name(report.level),
        report.total,
        ex.id
    )
    .unwrap();
    s
}

/// Extracts the text between `<!-- BEGIN name -->` and `<!-- END name -->`.
fn docs_block(name: &str) -> Option<&'static str> {
    let begin = format!("<!-- BEGIN {name} -->\n");
    let end = format!("<!-- END {name} -->");
    let start = DOCS.find(&begin)? + begin.len();
    let len = DOCS[start..].find(&end)?;
    Some(&DOCS[start..start + len])
}

fn expected_blocks() -> Vec<(String, String)> {
    let mut blocks = vec![(
        "weights".to_owned(),
        render_weights(&ScoringWeights::DEFAULT),
    )];
    for ex in examples::all() {
        let report = score(&ex.input(), &ScoringWeights::DEFAULT);
        let detailed = ex.id != "heavy";
        blocks.push((
            format!("example:{}", ex.id),
            render_example(&ex, &report, detailed),
        ));
    }
    blocks
}

#[test]
fn docs_match_code() {
    let blocks = expected_blocks();
    let mismatched: Vec<&(String, String)> = blocks
        .iter()
        .filter(|(name, text)| docs_block(name).map(str::replace_crlf) != Some(text.clone()))
        .collect();
    if !mismatched.is_empty() {
        let mut out = String::new();
        for (name, text) in &blocks {
            writeln!(out, "<!-- BEGIN {name} -->\n{text}<!-- END {name} -->\n").unwrap();
        }
        let path =
            std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("scoring_docs_expected.md");
        std::fs::write(&path, &out).unwrap();
        let names: Vec<&str> = mismatched.iter().map(|(n, _)| n.as_str()).collect();
        panic!(
            "docs/scoring.md is out of date for {names:?}. Expected blocks written to {}",
            path.display()
        );
    }
}

trait ReplaceCrlf {
    fn replace_crlf(&self) -> String;
}

impl ReplaceCrlf for str {
    fn replace_crlf(&self) -> String {
        self.replace("\r\n", "\n")
    }
}

#[test]
fn examples_cover_every_level_and_the_hard_cap() {
    let reports: Vec<ScoreReport> = examples::all()
        .iter()
        .map(|e| score(&e.input(), &ScoringWeights::DEFAULT))
        .collect();
    for level in Level::ALL {
        assert!(
            reports.iter().any(|r| r.level == level),
            "no example at {level:?}"
        );
    }
    assert!(
        reports.iter().any(ScoreReport::hard_capped),
        "no example hits the hard cap"
    );
    assert_eq!(reports.iter().map(|r| r.score).max(), Some(MAX_SCORE));
}
