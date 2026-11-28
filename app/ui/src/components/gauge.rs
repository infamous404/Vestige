//! Circular score gauge: a 270° arc from 0 (bottom left) to 100 (bottom right), a thin inner
//! circle, "Risk score" and the number in the middle, and the level as a shape and a word below
//! it, so a high number never reads as a good grade (owner, 2026-11-28).
//!
//! Drawn with SVG presentation attributes only (no inline styles), so it works under the strict
//! Content-Security-Policy.

use leptos::prelude::*;
use vestige_core::scoring::Level;

use super::LevelBadge;
use crate::i18n::use_tr;

const RADIUS: f64 = 100.0;
const CIRCUMFERENCE: f64 = 2.0 * std::f64::consts::PI * RADIUS;
/// The arc covers three quarters of the circle.
const SWEEP: f64 = CIRCUMFERENCE * 0.75;

fn level_class(level: Level) -> &'static str {
    match level {
        Level::Low => "low",
        Level::Medium => "medium",
        Level::High => "high",
    }
}

fn badge_key(level: Level) -> &'static str {
    match level {
        Level::Low => "level-badge-low",
        Level::Medium => "level-badge-medium",
        Level::High => "level-badge-high",
    }
}

/// `score` and `level` are `None` before the first scan (empty track, "—").
#[component]
pub(crate) fn ScoreGauge(score: Option<u8>, level: Option<Level>) -> impl IntoView {
    let tr = use_tr();
    let track = format!("{SWEEP:.2} {CIRCUMFERENCE:.2}");
    let arc = score.filter(|s| *s > 0).zip(level).map(|(s, l)| {
        let length = SWEEP * f64::from(s.min(100)) / 100.0;
        (format!("{length:.2} {CIRCUMFERENCE:.2}"), level_class(l))
    });
    let label = move || match score.zip(level) {
        Some((s, l)) => tr.t_strings(
            "gauge-label",
            &[("score", s.to_string()), ("level", tr.t(badge_key(l)))],
        ),
        None => tr.t("card-score-empty"),
    };

    view! {
        <div class="gauge" role="img" aria-label=label>
            <svg viewBox="0 0 240 240" aria-hidden="true" focusable="false">
                <circle
                    class="gauge-track"
                    cx="120"
                    cy="120"
                    r="100"
                    stroke-dasharray=track
                    transform="rotate(135 120 120)"
                />
                {arc
                    .map(|(dash, class)| {
                        view! {
                            <circle
                                class=format!("gauge-arc level-{class}")
                                cx="120"
                                cy="120"
                                r="100"
                                stroke-dasharray=dash
                                transform="rotate(135 120 120)"
                            />
                        }
                    })}
                <circle class="gauge-inner" cx="120" cy="120" r="80" />
            </svg>
            <div class="gauge-center" aria-hidden="true">
                <span class="gauge-caption">{move || tr.t("gauge-caption")}</span>
                <span class="gauge-value" class:empty=score.is_none()>
                    {score.map_or_else(|| "—".to_owned(), |s| s.to_string())}
                </span>
                {match level {
                    Some(l) => view! { <LevelBadge level=l /> }.into_any(),
                    None => view! { <span class="badge">{move || tr.t("card-score-empty")}</span> }.into_any(),
                }}
            </div>
            <div class="gauge-labels" aria-hidden="true">
                <span>{move || tr.t("gauge-low")}</span>
                <span>{move || tr.t("gauge-high")}</span>
            </div>
        </div>
    }
}
