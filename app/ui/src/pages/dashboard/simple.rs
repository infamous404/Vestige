//! Home in the Simple view (`docs/design/simple-mode-v2.md`, section 3.1): one sentence for the
//! result, the level as a shape and a word (no number), **Why?**, and the next-step card as the
//! one main action. The profile, the username check and past checks are folded or one link away.
//!
//! Simple shows less, but never hides what both views must show: the incomplete-check notices,
//! errors, the demo and offline banners, the attributions, and the points of each finding
//! (behind Why?, with the score number).

use leptos::prelude::*;
use leptos::task::spawn_local;
use vestige_core::scan::{PasswordOutcome, ScanResult};
use vestige_core::scoring::Level;
use vestige_ipc::{ActionPlanView, Profile};

use super::profile::ProfileCard;
use super::results::{Attributions, DegradedNotices, WhyPanel};
use super::usernames::UsernameChecks;
use crate::components::{LevelBadge, NotCheckedBadge};
use crate::i18n::use_tr;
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

/// The password line, when a password was checked.
fn password_key(s: &ScanResult) -> Option<&'static str> {
    match s.password {
        Some(PasswordOutcome::Checked { times_seen }) if times_seen > 0 => {
            Some("simple-password-leaked")
        }
        Some(PasswordOutcome::Checked { .. }) => Some("simple-password-fine"),
        _ => None,
    }
}

#[component]
pub(crate) fn SimpleHome(
    profile: RwSignal<Profile>,
    scan: RwSignal<Option<ScanResult>>,
    scanning: RwSignal<bool>,
    password: NodeRef<leptos::html::Input>,
    start_scan: Callback<()>,
    can_scan: Signal<bool>,
    demo: Signal<bool>,
) -> impl IntoView {
    let tr = use_tr();
    let Nav(page) = expect_context::<Nav>();
    let show_why = RwSignal::new(ipc::preview_flag("why"));
    // The profile editor opens from the profile line, or by itself when there is no address.
    let editing = RwSignal::new(false);
    let no_address = move || profile.with(|p| p.emails.is_empty());

    view! {
        {move || match scan.get() {
            Some(result) => {
                let stored = StoredValue::new(result);
                let headline = stored.with_value(headline_key);
                let level = stored.with_value(|s| s.report.level);
                let password_line = stored.with_value(password_key);
                view! {
                    <DegradedNotices scan=stored />
                    <section class="card simple-result" aria-labelledby="simple-headline">
                        <h1 id="simple-headline" class="simple-headline">{move || tr.t(headline)}</h1>
                        {password_line.map(|key| view! { <p class="simple-line">{move || tr.t(key)}</p> })}
                        <div class="simple-level-row">
                            <LevelBadge level=level />
                            {(headline == "simple-result-incomplete").then(|| view! { <NotCheckedBadge /> })}
                            <button
                                type="button"
                                class="link-button"
                                aria-expanded=move || show_why.get().to_string()
                                aria-controls="why-panel"
                                on:click=move |_| show_why.update(|v| *v = !*v)
                            >
                                {move || tr.t("simple-why")}
                            </button>
                        </div>
                    </section>
                    <Show when=move || show_why.get()>
                        <WhyPanel scan=stored />
                    </Show>
                    <NextStep start_scan=start_scan can_scan=can_scan />
                    <ProfileLine profile=profile editing=editing demo=demo />
                    <Show when=move || editing.get() && !demo.get()>
                        <ProfileCard profile=profile password=password scan=scan />
                    </Show>
                    <UsernameFold profile=profile scan=scan />
                    <p class="simple-links">
                        <button type="button" class="link-button" on:click=move |_| page.set(Page::History)>
                            {move || tr.t("simple-past-checks")}
                        </button>
                    </p>
                    <Attributions scan=stored />
                }
                    .into_any()
            }
            None => {
                view! {
                    <section class="card simple-result" aria-labelledby="simple-headline">
                        <h1 id="simple-headline" class="simple-headline">
                            {move || {
                                tr.t(if no_address() { "firstrun-email-title" } else { "simple-ready-title" })
                            }}
                        </h1>
                        <p class="simple-line">{move || tr.t("firstrun-what-sent")}</p>
                        <Show when=move || !scanning.get()>
                            <div class="actions">
                                <button
                                    type="button"
                                    class="btn btn-primary btn-main"
                                    disabled=move || !can_scan.get()
                                    on:click=move |_| start_scan.run(())
                                >
                                    {move || tr.t("simple-check")}
                                </button>
                            </div>
                        </Show>
                    </section>
                    <Show when=move || no_address() && !demo.get()>
                        <ProfileCard profile=profile password=password scan=scan />
                    </Show>
                    <Show when=move || !no_address()>
                        <ProfileLine profile=profile editing=editing demo=demo />
                    </Show>
                    <Show when=move || editing.get() && !no_address() && !demo.get()>
                        <ProfileCard profile=profile password=password scan=scan />
                    </Show>
                    <UsernameFold profile=profile scan=scan />
                }
                    .into_any()
            }
        }}
    }
}

/// "Your next step": the first step of the plan not marked done, with **Show me how** (the main
/// action). When every step is done, or there is none, **Check again** is the main action.
#[component]
fn NextStep(start_scan: Callback<()>, can_scan: Signal<bool>) -> impl IntoView {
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
            None => {
                let done_text = (!view.steps.is_empty()).then(|| tr.t("simple-all-done"));
                view! {
                    <section class="card next-step" aria-labelledby="next-step-title">
                        <h2 id="next-step-title" class="next-step-label">{tr.t("simple-next-step")}</h2>
                        {done_text.map(|t| view! { <p class="next-step-title">{t}</p> })}
                        <div class="actions">
                            <button
                                type="button"
                                class="btn btn-primary btn-main"
                                disabled=move || !can_scan.get()
                                on:click=move |_| start_scan.run(())
                            >
                                {tr.t("simple-check-again")}
                            </button>
                        </div>
                    </section>
                }
                    .into_any()
            }
        })
    }
}

/// "Checking: 2 email addresses · Change" (« Adresses vérifiées : 2 · Modifier »).
#[component]
fn ProfileLine(
    profile: RwSignal<Profile>,
    editing: RwSignal<bool>,
    demo: Signal<bool>,
) -> impl IntoView {
    let tr = use_tr();
    view! {
        <Show when=move || !demo.get()>
            <p class="simple-profile-line">
                <span>
                    {move || {
                        tr.t_counts(
                            "simple-profile-line",
                            &[("emails", profile.with(|p| p.emails.len()) as u64)],
                        )
                    }}
                </span>
                " · "
                <button
                    type="button"
                    class="link-button"
                    aria-expanded=move || editing.get().to_string()
                    on:click=move |_| editing.update(|e| *e = !*e)
                >
                    {move || tr.t("simple-change")}
                </button>
            </p>
        </Show>
    }
}

/// "Also check a username", folded.
#[component]
fn UsernameFold(profile: RwSignal<Profile>, scan: RwSignal<Option<ScanResult>>) -> impl IntoView {
    let tr = use_tr();
    view! {
        <details class="card simple-fold">
            <summary>{move || tr.t("simple-username-card")}</summary>
            <UsernameChecks profile=profile scan=scan />
        </details>
    }
}
