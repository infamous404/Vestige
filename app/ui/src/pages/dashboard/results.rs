//! Scan results: state banners, the score gauge, the report summary with "Key exposures",
//! the "Why this score" panel and the data attribution.

use leptos::prelude::*;
use vestige_core::ProviderId;
use vestige_core::explain::{Explainer as _, Subject};
use vestige_core::findings::finding_id;
use vestige_core::scan::{EmailOutcome, LookupProblem, PasswordOutcome, ScanResult};
use vestige_core::scoring::Finding;

use super::format::date_time;
use crate::components::ScoreGauge;
use crate::display::{AdvancedOnly, use_advanced};
use crate::i18n::{Tr, use_tr};
use crate::icons::{Icon, icon};
use crate::pages::shell::{Nav, Page};

/// When to retry after a rate limit: the provider's hint, or one hour (XposedOrNot's window).
fn retry_at(scanned_at: u64, retry_after_secs: Option<u64>) -> u64 {
    scanned_at.saturating_add(retry_after_secs.unwrap_or(3_600))
}

/// The message for one email whose result is not fresh, in the active language.
/// "Email 2 (j•••@e•••.com)": addresses are numbered in the order they were added.
pub(crate) fn email_label(tr: Tr, index: usize, masked: &str) -> String {
    tr.t_strings(
        "email-numbered",
        &[
            ("n", (index + 1).to_string()),
            ("address", masked.to_owned()),
        ],
    )
}

fn outcome_message(
    tr: Tr,
    index: usize,
    outcome: &EmailOutcome,
    scanned_at: u64,
) -> Option<String> {
    let problem = outcome.problem?;
    let locale = tr.locale.get();
    // Numbered like in the profile, so two similar masked addresses can be told apart.
    let email = ("email", email_label(tr, index, &outcome.masked));
    let when = outcome.fetched_at.map(|t| ("when", date_time(t, locale)));
    let (id, args): (&str, Vec<(&'static str, String)>) = match (problem, when) {
        (LookupProblem::Offline, Some(when)) => ("outcome-offline", vec![email, when]),
        (LookupProblem::Offline, None) => ("outcome-offline-none", vec![email]),
        (LookupProblem::RateLimited { retry_after_secs }, when) => {
            let retry = (
                "retry",
                date_time(retry_at(scanned_at, retry_after_secs), locale),
            );
            match when {
                Some(when) => ("outcome-limited", vec![email, when, retry]),
                None => ("outcome-limited-none", vec![email, retry]),
            }
        }
        (LookupProblem::Unavailable, Some(when)) => ("outcome-down", vec![email, when]),
        (LookupProblem::Unavailable, None) => ("outcome-down-none", vec![email]),
    };
    Some(tr.t_strings(id, &args))
}

fn password_message(tr: Tr, outcome: Option<PasswordOutcome>, scanned_at: u64) -> Option<String> {
    let Some(PasswordOutcome::NotChecked { problem }) = outcome else {
        return None;
    };
    Some(match problem {
        LookupProblem::Offline => tr.t("password-outcome-offline"),
        LookupProblem::RateLimited { retry_after_secs } => tr.t_strings(
            "password-outcome-limited",
            &[(
                "retry",
                date_time(retry_at(scanned_at, retry_after_secs), tr.locale.get()),
            )],
        ),
        LookupProblem::Unavailable => tr.t("password-outcome-down"),
    })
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

/// The lines for checks that did not run fresh (offline, rate limited, service down), in both
/// views: an incomplete result is never shown as clean.
pub(crate) fn degraded_lines(tr: Tr, s: &ScanResult) -> Vec<String> {
    let mut lines: Vec<String> = s
        .emails
        .iter()
        .enumerate()
        .filter_map(|(i, o)| outcome_message(tr, i, o, s.scanned_at))
        .collect();
    lines.extend(password_message(tr, s.password, s.scanned_at));
    lines
}

/// "Some lookups could not run" and why, one line per address (shown in Simple and Advanced).
#[component]
pub(crate) fn DegradedNotices(scan: StoredValue<ScanResult>) -> impl IntoView {
    let tr = use_tr();
    let notices = move || scan.with_value(|s| degraded_lines(tr, s));
    view! {
        <Show when=move || !notices().is_empty()>
            <section class="banner banner-warning" role="status">
                <p class="banner-title">{icon(Icon::Warning)} {move || tr.t("degraded-title")}</p>
                <ul>{move || notices().into_iter().map(|line| view! { <li>{line}</li> }).collect_view()}</ul>
            </section>
        </Show>
    }
}

/// The data sources of a result (their terms require it wherever results are shown).
#[component]
pub(crate) fn Attributions(scan: StoredValue<ScanResult>) -> impl IntoView {
    let tr = use_tr();
    let keys: Vec<&'static str> =
        scan.with_value(|s| s.providers().iter().filter_map(attribution_key).collect());
    view! {
        <p class="attribution">
            {keys.into_iter().map(|key| view! { <span>{move || tr.t(key)}</span> }).collect_view()}
        </p>
    }
}

#[component]
pub(crate) fn Results(scan: ScanResult, show_why: RwSignal<bool>) -> impl IntoView {
    let tr = use_tr();
    let Nav(page) = expect_context::<Nav>();
    // Advanced opens "Why this score" (with IDs), Simple closes it; the button folds or opens
    // it in both views.
    let advanced = crate::display::use_advanced();
    Effect::new(move |_| show_why.set(advanced.get()));
    let scan = StoredValue::new(scan);

    let report = scan.with_value(|s| s.report.clone());
    let checked = move || {
        let when = scan.with_value(|s| date_time(s.scanned_at, tr.locale.get()));
        tr.t_strings("scan-checked-at", &[("when", when)])
    };

    view! {
        <DegradedNotices scan=scan />

        <div class="dash-top">
            <section class="card score-card" aria-labelledby="score-title">
                <h2 id="score-title">{move || tr.t("card-score-title")}</h2>
                <ScoreGauge score=Some(report.score) level=Some(report.level) />
                <p class="subtle small center score-checked">{checked}</p>
            </section>

            <section class="card card-glow summary-card" aria-labelledby="summary-title">
                <h2 id="summary-title">{move || tr.t("card-summary-title")}</h2>
                <p>{move || tr.with(|i18n| get_summary(i18n, &scan))}</p>
                <p class="callout-title">{icon(Icon::Warning)} {move || tr.t("card-key-exposures")}</p>
                <div class="callout callout-warning">
                    {move || {
                        let items: Vec<String> = scan.with_value(|s| {
                            tr.with(|i18n| {
                                s.summary.key_exposures.iter().map(|k| i18n.explain(Subject::KeyExposure(k))).collect()
                            })
                        });
                        if items.is_empty() {
                            view! { <p class="subtle">{tr.t("key-exposures-none")}</p> }.into_any()
                        } else {
                            view! {
                                <ul class="bullet-list">
                                    {items.into_iter().map(|item| view! { <li>{item}</li> }).collect_view()}
                                </ul>
                            }
                                .into_any()
                        }
                    }}
                </div>
                <div class="btn-row">
                        <button
                            type="button"
                            class="btn btn-outline"
                            aria-expanded=move || show_why.get().to_string()
                            aria-controls="why-panel"
                            on:click=move |_| show_why.update(|v| *v = !*v)
                        >
                            {move || if show_why.get() { tr.t("why-hide") } else { tr.t("why-show") }}
                        </button>
                    <button
                        type="button"
                        class="btn btn-outline"
                        on:click=move |_| page.set(Page::ActionPlan)
                    >
                        {move || tr.t("dashboard-view-plan")}
                    </button>
                </div>
                <Attributions scan=scan />
            </section>
        </div>

        <TopActions />

        <Show when=move || show_why.get()>
            <WhyPanel scan=scan />
        </Show>

        <p class="attribution-notice">{move || tr.t("attribution-notice")}</p>
    }
}

fn get_summary(i18n: &vestige_i18n::I18n, scan: &StoredValue<ScanResult>) -> String {
    scan.with_value(|s| i18n.explain(Subject::Summary(&s.summary)))
}

/// Every factor and finding, with its points and plain-language reason, and the score number
/// (Simple shows the number only here, `docs/design/simple-mode-v2.md`).
#[component]
pub(crate) fn WhyPanel(scan: StoredValue<ScanResult>) -> impl IntoView {
    let tr = use_tr();
    let advanced = use_advanced();
    view! {
        <section id="why-panel" class="card why-panel" aria-labelledby="why-title">
            <h2 id="why-title">{move || tr.t("why-title")}</h2>
            <p class="why-score">
                {move || {
                    let score = scan.with_value(|s| s.report.score);
                    tr.t_strings("simple-why-score", &[("score", score.to_string())])
                }}
            </p>
            <p class="muted">{move || tr.t("why-intro")}</p>
            <AdvancedOnly>
                <p class="subtle small">
                    {move || {
                        let version = scan.with_value(|s| s.report.weights_version);
                        tr.t_strings("why-weights-version", &[("version", version.to_string())])
                    }}
                </p>
            </AdvancedOnly>
            {move || {
                // Simple: whole points (they add up exactly to the score). Advanced: hundredths.
                let whole = !advanced.get();
                scan.with_value(|s| {
                    let report = &s.report;
                    let factors = report
                        .factors
                        .iter()
                        .filter(|f| !f.contributions.is_empty())
                        .map(|f| {
                            let header = tr.with(|i18n| {
                                (
                                    i18n.factor(f.factor),
                                    i18n.text(f.factor.help_message_id(), None),
                                    i18n.text_with_strings(
                                        "why-factor-points",
                                        &[
                                            (
                                                "points",
                                                if whole {
                                                    f.contributions
                                                        .iter()
                                                        .map(|c| u32::from(c.whole_points))
                                                        .sum::<u32>()
                                                        .to_string()
                                                } else {
                                                    i18n.points(f.points)
                                                },
                                            ),
                                            (
                                                "cap",
                                                if whole {
                                                    f.cap.rounded().to_string()
                                                } else {
                                                    i18n.points(f.cap)
                                                },
                                            ),
                                        ],
                                    ),
                                )
                            });
                            let items: Vec<(String, String, bool, String)> = tr.with(|i18n| {
                                f.contributions
                                    .iter()
                                    .map(|c| {
                                        (
                                            if whole {
                                                format!("+{}", c.whole_points)
                                            } else {
                                                format!("+{}", i18n.points(c.points))
                                            },
                                            i18n.reason(&c.finding.reason()),
                                            if whole {
                                                c.whole_points == 0
                                            } else {
                                                c.points.hundredths() == 0
                                            },
                                            technical_line(i18n, s, &c.finding),
                                        )
                                    })
                                    .collect()
                            });
                            let capped = f.reached_cap().then(|| {
                                tr.with(|i18n| {
                                    i18n.text_with_strings(
                                        "note-factor-capped",
                                        &[("cap", i18n.points(f.cap))],
                                    )
                                })
                            });
                            view! {
                                <div class="why-factor">
                                    <div class="why-head">
                                        <h3>{header.0}</h3>
                                        <span class="badge">{header.2}</span>
                                    </div>
                                    <p class="subtle small">{header.1}</p>
                                    <ul class="why-list">
                                        {items
                                            .into_iter()
                                            .map(|(points, reason, zero, technical)| {
                                                view! {
                                                    <li class:zero=zero>
                                                        <span class="why-points">{points}</span>
                                                        <span>
                                                            {reason}
                                                            <AdvancedOnly>
                                                                <code class="why-id">{technical.clone()}</code>
                                                            </AdvancedOnly>
                                                        </span>
                                                    </li>
                                                }
                                            })
                                            .collect_view()}
                                    </ul>
                                    {capped.map(|note| view! { <p class="subtle small">{note}</p> })}
                                </div>
                            }
                        })
                        .collect_view();
                    let total_note = report
                        .hard_capped()
                        .then(|| view! { <p class="subtle small">{tr.t("note-total-capped")}</p> });
                    view! {
                        {factors}
                        {total_note}
                    }
                })
            }}
        </section>
    }
}

/// Advanced view: the finding's stable ID (as in the JSON export), its confidence, and the
/// breach date when there is one, e.g. `breach/examplesite · confirmed · 2021-03`.
fn technical_line(i18n: &vestige_i18n::I18n, scan: &ScanResult, finding: &Finding) -> String {
    let confidence = if finding.unverified() {
        i18n.text("confidence-unverified", None)
    } else {
        i18n.text("confidence-confirmed", None)
    };
    let date = match finding {
        Finding::BreachListed { date, .. } | Finding::RecentBreach { date, .. } => *date,
        _ => None,
    };
    let mut line = format!("{} · {confidence}", finding_id(scan, finding));
    if let Some(date) = date {
        line.push_str(&format!(" · {date}"));
    }
    line
}

/// "Your top 3 actions": the first three steps of the action plan that are not marked resolved,
/// so the most useful thing to do is visible without leaving the dashboard.
#[component]
fn TopActions() -> impl IntoView {
    let tr = use_tr();
    let Nav(page) = expect_context::<Nav>();
    let plan = RwSignal::new(None::<vestige_ipc::ActionPlanView>);
    leptos::task::spawn_local(async move {
        if let Ok(view) = crate::ipc::get_action_plan().await {
            plan.try_set(Some(view));
        }
    });
    move || {
        let view = plan.get()?;
        if view.steps.is_empty() {
            return None;
        }
        let open: Vec<_> = view
            .steps
            .iter()
            .filter(|s| !view.resolved.contains(&s.key))
            .take(3)
            .cloned()
            .collect();
        Some(view! {
            <section class="card top-actions" aria-labelledby="top-actions-title">
                <h2 id="top-actions-title">{tr.t("top-actions-title")}</h2>
                {if open.is_empty() {
                    view! { <p class="subtle">{tr.t("top-actions-all-done")}</p> }.into_any()
                } else {
                    view! {
                        <ol class="top-actions-list">
                            {open
                                .iter()
                                .map(|step| {
                                    let (title, subtitle) = crate::pages::plan::heading(tr, step);
                                    view! {
                                        <li>
                                            <strong>{title}</strong>
                                            <span class="subtle">{subtitle}</span>
                                        </li>
                                    }
                                })
                                .collect_view()}
                        </ol>
                    }
                        .into_any()
                }}
                <div class="btn-row">
                    <button
                        type="button"
                        class="btn btn-outline"
                        on:click=move |_| page.set(Page::ActionPlan)
                    >
                        {tr.t("top-actions-open-plan")}
                    </button>
                </div>
            </section>
        })
    }
}
