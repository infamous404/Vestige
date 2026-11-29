//! What the report says: a list of text blocks built from a result, in one language.
//!
//! Email addresses are masked unless the caller passes the full ones, and profile addresses
//! (which contain the username) are left out unless `full_details` is set.

use vestige_core::explain::{Explainer as _, Subject};
use vestige_core::plan::PlanStep;
use vestige_core::scan::ScanResult;
use vestige_core::scoring::Level;
use vestige_core::{CalendarDate, ProviderId};
use vestige_i18n::I18n;

/// One piece of the report, in reading order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Block {
    /// The document title.
    Title(String),
    /// Small grey line (date, counts).
    Meta(String),
    /// The "this file is sensitive" box.
    Warning(String),
    /// A section title.
    Heading(String),
    /// A smaller title inside a section.
    Subheading(String),
    Paragraph(String),
    Bullet(String),
    /// The score, large, with its level.
    Score {
        score: u8,
        level: String,
    },
}

impl Block {
    /// The block's text (for tests and glyph checks).
    #[must_use]
    pub fn text(&self) -> String {
        match self {
            Self::Title(t)
            | Self::Meta(t)
            | Self::Warning(t)
            | Self::Heading(t)
            | Self::Subheading(t)
            | Self::Paragraph(t)
            | Self::Bullet(t) => t.clone(),
            Self::Score { score, level } => format!("{score} / 100 {level}"),
        }
    }
}

/// Choices for one export.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ReportOptions {
    /// Off by default: email addresses stay masked and profile addresses are left out.
    pub full_details: bool,
    /// The profile's full addresses by result reference (`email_ref`), used only with
    /// `full_details`.
    pub full_emails: Vec<(String, String)>,
    /// Facts of the user's phone numbers (masked; area, carrier and time zones only with
    /// `full_details`, since an area can point to where someone lives).
    pub phones: Vec<vestige_core::phone::PhoneFacts>,
}

fn iso(date: CalendarDate) -> String {
    format!("{:04}-{:02}-{:02}", date.year, date.month, date.day)
}

fn attribution_key(provider: &ProviderId) -> Option<&'static str> {
    if *provider == ProviderId::XPOSEDORNOT {
        Some("attribution-xon")
    } else if *provider == ProviderId::PWNED_PASSWORDS {
        Some("attribution-pwned")
    } else if *provider == ProviderId::WHATSMYNAME {
        Some("attribution-wmn")
    } else {
        None
    }
}

/// Builds the report for `result` and its action plan `steps`.
#[must_use]
pub fn build(
    result: &ScanResult,
    steps: &[PlanStep],
    i18n: &I18n,
    options: &ReportOptions,
) -> Vec<Block> {
    let t = |id: &str| i18n.text(id, None);
    let mut out = vec![
        Block::Title(t("pdf-title")),
        Block::Meta(i18n.text_with_strings("pdf-date", &[("date", iso(result.as_of))])),
    ];
    if result.demo {
        out.push(Block::Meta(t("pdf-demo")));
    }
    out.push(Block::Warning(t(if options.full_details {
        "pdf-warning-full"
    } else {
        "pdf-warning"
    })));

    // Score and summary.
    out.push(Block::Heading(t("card-score-title")));
    out.push(Block::Score {
        score: result.report.score,
        level: t(match result.report.level {
            Level::Low => "level-badge-low",
            Level::Medium => "level-badge-medium",
            Level::High => "level-badge-high",
        }),
    });
    out.push(Block::Heading(t("card-summary-title")));
    out.push(Block::Paragraph(
        i18n.explain(Subject::Summary(&result.summary)),
    ));
    if !result.summary.key_exposures.is_empty() {
        out.push(Block::Subheading(t("card-key-exposures")));
        for exposure in &result.summary.key_exposures {
            out.push(Block::Bullet(i18n.explain(Subject::KeyExposure(exposure))));
        }
    }

    // Why this score.
    let factors: Vec<_> = result
        .report
        .factors
        .iter()
        .filter(|f| !f.contributions.is_empty())
        .collect();
    if !factors.is_empty() {
        out.push(Block::Heading(t("why-title")));
        out.push(Block::Paragraph(t("why-intro")));
        for factor in factors {
            let points = i18n.text_with_strings(
                "why-factor-points",
                &[
                    ("points", i18n.points(factor.points)),
                    ("cap", i18n.points(factor.cap)),
                ],
            );
            out.push(Block::Subheading(format!(
                "{} ({points})",
                i18n.factor(factor.factor)
            )));
            for c in &factor.contributions {
                out.push(Block::Bullet(format!(
                    "+{} {}",
                    i18n.points(c.points),
                    i18n.reason(&c.finding.reason())
                )));
            }
        }
    }

    // What was checked.
    if !result.emails.is_empty() {
        out.push(Block::Heading(t("pdf-emails")));
        for (index, outcome) in result.emails.iter().enumerate() {
            let address = options
                .full_emails
                .iter()
                .find(|(email_ref, _)| options.full_details && *email_ref == outcome.email_ref)
                .map_or_else(|| outcome.masked.clone(), |(_, full)| full.clone());
            // Numbered like in the app, so two similar masked addresses can be told apart.
            let shown = i18n.text_with_strings(
                "email-numbered",
                &[("n", (index + 1).to_string()), ("address", address)],
            );
            let line = if outcome.has_result() {
                i18n.text_with_strings(
                    "pdf-email-line",
                    &[
                        ("email", shown),
                        ("countText", i18n.number(u64::from(outcome.breach_count))),
                    ],
                )
            } else {
                i18n.text_with_strings("pdf-email-unchecked", &[("email", shown)])
            };
            out.push(Block::Bullet(line));
        }
    }
    if !options.phones.is_empty() {
        out.push(Block::Heading(t("pdf-phones")));
        if !options.full_details {
            out.push(Block::Meta(t("pdf-phones-masked")));
        }
        for (i, f) in options.phones.iter().enumerate() {
            let mut line = format!(
                "{} ({}): {}, {}",
                i18n.text_with_strings("home-item-phone", &[("n", (i + 1).to_string())]),
                f.masked,
                t(f.line_type.message_id()),
                i18n.phone_country(f),
            );
            if options.full_details {
                if let Some(area) = &f.area {
                    line.push_str(", ");
                    line.push_str(&i18n.localized(area));
                }
                if let Some(carrier) = &f.carrier {
                    line.push_str(", ");
                    line.push_str(
                        &i18n.text_with_strings(
                            "pdf-phone-carrier",
                            &[("carrier", carrier.clone())],
                        ),
                    );
                }
                if !f.time_zones.is_empty() {
                    line.push_str(", ");
                    line.push_str(&f.time_zones.join(", "));
                }
            }
            out.push(Block::Bullet(line));
        }
        out.push(Block::Meta(t("phone-no-score")));
    }
    if let Some(profiles) = &result.profiles {
        let found: Vec<_> = profiles.found().collect();
        if !found.is_empty() {
            out.push(Block::Heading(t("pdf-profiles")));
            if !options.full_details {
                out.push(Block::Meta(t("pdf-profiles-masked")));
            }
            for hit in found {
                let group = if hit.sensitive {
                    t("profiles-sensitive-tag")
                } else {
                    t(hit.group().message_id())
                };
                let mut line = format!("{} ({group}), {}", hit.site, hit.username);
                if options.full_details {
                    line.push_str(", ");
                    line.push_str(&hit.url);
                }
                out.push(Block::Bullet(line));
            }
        }
    }

    // Action plan.
    if !steps.is_empty() {
        out.push(Block::Heading(t("plan-title")));
        for (i, step) in steps.iter().enumerate() {
            let (title, body) = i18n.plan_step(step);
            out.push(Block::Subheading(format!("{}. {title}", i + 1)));
            out.push(Block::Paragraph(body));
        }
    }

    // Sources.
    out.push(Block::Heading(t("settings-attribution")));
    for provider in result.providers() {
        if let Some(key) = attribution_key(&provider) {
            out.push(Block::Bullet(t(key)));
        }
    }
    out.push(Block::Meta(t("pdf-footer")));
    out
}
