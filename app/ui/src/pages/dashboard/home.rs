//! Home, the same in both views (`docs/design/ui-v3.md`, section 12): the result sentence, the
//! risk score gauge with the level as a word, a shape and a colour, **Why?**, the next-step card,
//! the report summary, then Your information with the one Check. Before any check, a calm empty
//! state. Simple shows a short summary (with "Show the full summary"); Advanced adds the date,
//! the full summary and opens Why?. Never a different layout.
//!
//! Both views always show what both must show: the incomplete-check notices, errors, the demo
//! and offline banners, the attributions, and the points of each finding (behind Why?).

use leptos::prelude::*;
use leptos::task::spawn_local;
use vestige_core::explain::{Explainer as _, Subject};
use vestige_core::scan::{PasswordOutcome, ScanResult};
use vestige_core::scoring::Level;
use vestige_ipc::{ActionPlanView, Profile};

use super::format::date_time;
use super::info::YourInformation;
use super::phones::PhoneResults;
use super::results::{Attributions, DegradedNotices, WhyPanel};
use super::usernames::{UsernameActivity, UsernameCtl, UsernameResults};
use crate::components::{NotCheckedBadge, ScoreGauge, focus_soon};
use crate::display::{AdvancedOnly, use_advanced};
use crate::i18n::use_tr;
use crate::icons::{Icon, icon};
use crate::ipc;
use crate::pages::shell::{Nav, Page};

/// The result's headline, by what was found (an incomplete check is never called clean).
fn headline_key(s: &ScanResult) -> &'static str {
    let password_not_checked = matches!(s.password, Some(PasswordOutcome::NotChecked { .. }));
    let stopped = s.profiles.as_ref().is_some_and(|p| p.stopped.is_some());
    if s.summary.unchecked_emails > 0 || password_not_checked || stopped {
        return "simple-result-incomplete";
    }
    let password_leaked =
        matches!(s.password, Some(PasswordOutcome::Checked { times_seen }) if times_seen > 0);
    let profiles_found = s
        .profiles
        .as_ref()
        .is_some_and(|p| p.found().next().is_some());
    if s.summary.breaches == 0 && !password_leaked && !profiles_found {
        return "simple-result-none";
    }
    match s.report.level {
        Level::Low => "simple-result-low",
        Level::Medium => "simple-result-medium",
        Level::High => "simple-result-high",
    }
}

/// The password line, when a password was checked (first run).
pub(crate) fn password_key(outcome: Option<PasswordOutcome>) -> Option<&'static str> {
    match outcome {
        Some(PasswordOutcome::Checked { times_seen }) if times_seen > 0 => {
            Some("simple-password-leaked")
        }
        Some(PasswordOutcome::Checked { .. }) => Some("simple-password-fine"),
        _ => None,
    }
}

#[component]
pub(crate) fn HomeBody(
    profile: RwSignal<Profile>,
    scan: RwSignal<Option<ScanResult>>,
    users: UsernameCtl,
    check: Callback<()>,
    blocker: Signal<Option<&'static str>>,
    phones: RwSignal<Vec<vestige_ipc::PhoneResult>>,
) -> impl IntoView {
    let tr = use_tr();
    let Nav(page) = expect_context::<Nav>();
    // Why? starts folded in both views (with many leaks it is very long) and opens right under
    // the result. Browser preview: `#why` opens it (for screenshots).
    let show_why = RwSignal::new(ipc::preview_flag("why"));
    let no_result = Signal::derive(move || scan.with(Option::is_none));

    view! {
        {move || match scan.get() {
            Some(result) => {
                let stored = StoredValue::new(result);
                let headline = stored.with_value(headline_key);
                let level = stored.with_value(|s| s.report.level);
                let score = stored.with_value(|s| s.report.score);
                // Nothing answered (offline, every provider down): no score, level or summary,
                // which would read as a clean result.
                let nothing = stored.with_value(ScanResult::nothing_checked);
                let password_line = stored.with_value(|s| password_key(s.password));
                let checked = move || {
                    let when = stored.with_value(|s| date_time(s.scanned_at, tr.locale.get()));
                    tr.t_strings("scan-checked-at", &[("when", when)])
                };
                view! {
                    <DegradedNotices scan=stored />
                    <section class="card home-result" aria-labelledby="home-headline">
                        <div class="home-result-text">
                            <h2 id="home-headline" class="simple-headline" tabindex="-1">{move || tr.t(headline)}</h2>
                            {password_line.map(|key| view! { <p class="simple-line">{move || tr.t(key)}</p> })}
                            <div class="simple-level-row">
                                {(headline == "simple-result-incomplete").then(|| view! { <NotCheckedBadge /> })}
                                <button
                                    hidden=nothing
                                    type="button"
                                    class="link-button"
                                    aria-expanded=move || show_why.get().to_string()
                                    aria-controls="why-panel"
                                    on:click=move |_| {
                                        show_why.update(|v| *v = !*v);
                                        if show_why.get_untracked() {
                                            focus_soon("why-title");
                                        }
                                    }
                                >
                                    {move || tr.t("simple-why")}
                                </button>
                            </div>
                            <AdvancedOnly>
                                <p class="subtle small">{checked}</p>
                            </AdvancedOnly>
                        </div>
                        {(!nothing).then(|| view! {
                            <div class="home-gauge">
                                <ScoreGauge score=Some(score) level=Some(level) />
                            </div>
                        })}
                    </section>
                    <Show when=move || show_why.get() && !nothing>
                        <WhyPanel scan=stored />
                    </Show>
                    <NextStep />
                    {(!nothing).then(|| view! { <Summary scan=stored /> })}
                }
                    .into_any()
            }
            // Only phone numbers were checked: their cards below are the result.
            None if !phones.with(Vec::is_empty) => ().into_any(),
            None => {
                view! {
                    <section class="card home-empty" aria-labelledby="home-headline">
                        <h2 id="home-headline" class="simple-headline">{move || tr.t("home-empty-title")}</h2>
                        <p class="simple-line">
                            {move || {
                                let empty = profile
                                    .with(|p| p.emails.is_empty() && p.usernames.is_empty() && p.phones.is_empty());
                                tr.t(if empty { "home-empty-body" } else { "home-empty-ready" })
                            }}
                        </p>
                    </section>
                }
                    .into_any()
            }
        }}

        <YourInformation
            profile=profile
            scan=scan
            users=users
            check=check
            blocker=blocker
            main=no_result
            phones=phones
        />
        <PhoneResults results=phones />
        <UsernameActivity ctl=users />
        <UsernameResults ctl=users profile=profile />

        {move || {
            scan.get()
                .map(|result| {
                    let stored = StoredValue::new(result);
                    view! {
                        <p class="simple-links">
                            <button type="button" class="link-button" on:click=move |_| page.set(Page::History)>
                                {move || tr.t("simple-past-checks")}
                            </button>
                        </p>
                        <Attributions scan=stored />
                        <p class="attribution-notice">{move || tr.t("attribution-notice")}</p>
                    }
                })
        }}
    }
}

/// The report summary and the key exposures. Simple starts short (three sentences at most and
/// the top three exposures) with "Show the full summary"; Advanced starts full.
#[component]
fn Summary(scan: StoredValue<ScanResult>) -> impl IntoView {
    let tr = use_tr();
    let advanced = use_advanced();
    let full = RwSignal::new(advanced.get_untracked());
    Effect::new(move |_| full.set(advanced.get()));
    let more = move || {
        scan.with_value(|s| {
            s.summary.key_exposures.len() > 3
                || tr.with(|i18n| {
                    i18n.explain(Subject::Summary(&s.summary))
                        != i18n.explain(Subject::SummaryShort(&s.summary))
                })
        })
    };
    view! {
        <section class="card card-glow summary-card" aria-labelledby="summary-title">
            <h2 id="summary-title">{move || tr.t("card-summary-title")}</h2>
            // One short line per sentence, never one dense paragraph.
            <div id="summary-text" class="explain-lines">
                {move || {
                    tr.with(|i18n| {
                        scan.with_value(|s| {
                            i18n.explain_lines(if full.get() {
                                Subject::Summary(&s.summary)
                            } else {
                                Subject::SummaryShort(&s.summary)
                            })
                        })
                    })
                    .into_iter()
                    .map(|line| view! { <p>{line}</p> })
                    .collect_view()
                }}
            </div>
            <p class="callout-title">{icon(Icon::Warning)} {move || tr.t("card-key-exposures")}</p>
            <div class="callout callout-warning">
                {move || {
                    let shown = if full.get() { usize::MAX } else { 3 };
                    let items: Vec<String> = scan.with_value(|s| {
                        tr.with(|i18n| {
                            s.summary
                                .key_exposures
                                .iter()
                                .take(shown)
                                .map(|k| i18n.explain(Subject::KeyExposure(k)))
                                .collect()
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
            <Show when=more>
                <button
                    type="button"
                    class="link-button"
                    aria-expanded=move || full.get().to_string()
                    aria-controls="summary-text"
                    on:click=move |_| full.update(|f| *f = !*f)
                >
                    {move || tr.t(if full.get() { "summary-show-short" } else { "summary-show-full" })}
                </button>
            </Show>
        </section>
    }
}

/// "Your next step": the first step of the plan not marked done, with **Show me how** (the main
/// action). When every step is done, it says so; with no step, nothing shows.
#[component]
fn NextStep() -> impl IntoView {
    let tr = use_tr();
    let Nav(page) = expect_context::<Nav>();
    let plan = RwSignal::new(None::<ActionPlanView>);
    spawn_local(async move {
        if let Ok(view) = ipc::get_action_plan().await {
            plan.try_set(Some(view));
        }
    });
    move || {
        let view = plan.get()?;
        if view.steps.is_empty() {
            return None;
        }
        let next = view
            .steps
            .iter()
            .find(|s| !view.resolved.contains(&s.key))
            .cloned();
        Some(match next {
            Some(step) => {
                let (title, _) = crate::pages::plan::heading(tr, &step);
                view! {
                    <section class="card next-step" aria-labelledby="next-step-title">
                        <h2 id="next-step-title" class="next-step-label">{tr.t("simple-next-step")}</h2>
                        <p class="next-step-title">{title}</p>
                        <div class="actions">
                            <button
                                type="button"
                                class="btn btn-primary btn-main"
                                on:click=move |_| page.set(Page::ActionPlan)
                            >
                                {tr.t("simple-show-me")}
                            </button>
                        </div>
                    </section>
                }
                    .into_any()
            }
            None => view! {
                <section class="card next-step" aria-labelledby="next-step-title">
                    <h2 id="next-step-title" class="next-step-label">{tr.t("simple-next-step")}</h2>
                    <p class="next-step-title">{tr.t("simple-all-done")}</p>
                </section>
            }
            .into_any(),
        })
    }
}
