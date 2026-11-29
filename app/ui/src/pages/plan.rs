//! Action plan page: numbered, collapsible steps built from the latest results, with the
//! platform's card when Vestige has one. "Resolved" marks are saved locally and never change
//! the score. Opening a step or a card makes no network call; help-page addresses are shown as
//! text to copy.

use leptos::prelude::*;
use leptos::task::spawn_local;
use vestige_core::plan::{PlanStep, StepKind};
use vestige_core::remediation::{ActionKind, Card};
use vestige_i18n::Locale;
use vestige_ipc::{ActionPlanView, IpcError};

use crate::components::{ActionCard, PageFrame};
use crate::display::{AdvancedOnly, use_advanced};
use crate::i18n::{Tr, use_tr};
use crate::icons::{Icon, icon};
use crate::ipc;

fn lang(tr: Tr) -> &'static str {
    if tr.locale.get() == Locale::FrCa {
        "fr"
    } else {
        "en"
    }
}

/// Advanced only: every step, the steps still to do, or the steps done (local, reset when
/// leaving the page).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum StepFilter {
    All,
    ToDo,
    Done,
}

impl StepFilter {
    const ALL: [Self; 3] = [Self::All, Self::ToDo, Self::Done];

    fn message_id(self) -> &'static str {
        match self {
            Self::All => "filter-all",
            Self::ToDo => "plan-filter-to-do",
            Self::Done => "plan-filter-done",
        }
    }

    fn matches(self, resolved: bool) -> bool {
        match self {
            Self::All => true,
            Self::ToDo => !resolved,
            Self::Done => resolved,
        }
    }
}

#[component]
pub(crate) fn ActionPlanPage() -> impl IntoView {
    let tr = use_tr();
    let plan = RwSignal::new(None::<ActionPlanView>);
    // Kept apart from `plan`, so marking a step re-renders only that step (open steps stay open).
    let resolved = RwSignal::new(Vec::<String>::new());
    let error = RwSignal::new(None::<IpcError>);

    spawn_local(async move {
        match ipc::get_action_plan().await {
            Ok(p) => {
                resolved.set(p.resolved.clone());
                plan.set(Some(p));
            }
            Err(err) => error.set(Some(err)),
        }
    });

    let is_resolved = move |key: &str| resolved.with(|r| r.iter().any(|k| k == key));
    let mark = move |key: &str, value: bool| {
        resolved.update(|r| {
            r.retain(|k| k != key);
            if value {
                r.push(key.to_owned());
            }
        });
    };
    let set_resolved = move |key: String, value: bool| {
        mark(&key, value);
        spawn_local(async move {
            if let Err(err) = ipc::set_step_resolved(key.clone(), value).await {
                error.set(Some(err));
                // Put the mark back the way it is stored.
                mark(&key, !value);
            }
        });
    };

    // Simple: "My plan", "2 of 5 done", only the current step open (the next one opens when a
    // step is marked done). Advanced: as before, every step open.
    let advanced = use_advanced();
    let step_filter = RwSignal::new(StepFilter::All);
    view! {
        <PageFrame title="simple-nav-plan" purpose="page-purpose-plan">
            <Show when=move || plan.get().is_some_and(|p| p.demo)>
                <p class="banner banner-warning" role="note">
                    {icon(Icon::Sparkles)} <span>{move || tr.t("plan-demo")}</span>
                </p>
            </Show>
            // Progress (and, in Advanced, the longer intro and the filters); Simple shows the card
            // only once there are steps.
            <Show when=move || advanced.get() || plan.with(|p| p.as_ref().is_some_and(|p| !p.steps.is_empty()))>
            <section class="card plan-header">
                <AdvancedOnly>
                    <p class="subtle">{move || tr.t("plan-intro")}</p>
                    <div class="filters" role="group" aria-label=move || tr.t("plan-filter")>
                        {StepFilter::ALL
                            .into_iter()
                            .map(|f| {
                                view! {
                                    <button
                                        type="button"
                                        class="filter-pill"
                                        class:active=move || step_filter.get() == f
                                        aria-pressed=move || (step_filter.get() == f).to_string()
                                        on:click=move |_| step_filter.set(f)
                                    >
                                        {move || tr.t(f.message_id())}
                                    </button>
                                }
                            })
                            .collect_view()}
                    </div>
                </AdvancedOnly>
                {move || {
                    plan.get()
                        .filter(|p| !p.steps.is_empty())
                        .map(|p| {
                            let done = p.steps.iter().filter(|s| is_resolved(&s.key)).count();
                            let key = if advanced.get() { "plan-progress" } else { "simple-plan-progress" };
                            let total = p.steps.len();
                            let text = tr.t_strings(
                                key,
                                &[("done", done.to_string()), ("total", total.to_string())],
                            );
                            view! {
                                <p class="plan-progress">{text}</p>
                                <progress
                                    class="progress"
                                    max=total.to_string()
                                    value=done.to_string()
                                    aria-hidden="true"
                                ></progress>
                            }
                        })
                }}
            </section>
            </Show>
            {move || {
                error
                    .get()
                    .map(|err| {
                        view! {
                            <p class="banner banner-danger" role="alert">
                                {icon(Icon::Warning)} <span>{tr.t(err.message_id())}</span>
                            </p>
                        }
                    })
            }}
            {move || {
                let Some(p) = plan.get() else {
                    return ().into_any();
                };
                if p.steps.is_empty() {
                    let key = if p.has_scan { "plan-no-steps" } else { "plan-empty" };
                    return view! {
                        <section class="card">
                            <p class="empty-note">{tr.t(key)}</p>
                            {(!p.has_scan).then(super::shell::go_to_dashboard)}
                        </section>
                    }
                        .into_any();
                }
                let cards = StoredValue::new(p.cards.clone());
                // Rebuilt when the language changes, so titles follow it.
                let _ = tr.locale.get();
                // The current step: the first not marked done. Simple rebuilds the list when a
                // mark changes, so the next step opens by itself.
                let current = if advanced.get() {
                    Some(0)
                } else {
                    resolved.track();
                    p.steps.iter().position(|s| !is_resolved(&s.key))
                };
                p.steps
                    .into_iter()
                    .enumerate()
                    .map(|(i, step)| {
                        let key = step.key.clone();
                        let resolved = Signal::derive({
                            let key = key.clone();
                            move || is_resolved(&key)
                        });
                        let hidden = move || advanced.get() && !step_filter.get().matches(resolved.get());
                        view! {
                            <div class="plan-step" class:hidden-row=hidden>
                                {step_view(tr, i, current == Some(i), step, cards, resolved, set_resolved)}
                            </div>
                        }
                    })
                    .collect_view()
                    .into_any()
            }}
        </PageFrame>
    }
}

/// Title and one-line summary of a step, in the current language.
pub(crate) fn heading(tr: Tr, step: &PlanStep) -> (String, String) {
    tr.with(|i18n| i18n.plan_step(step))
}

fn step_view(
    tr: Tr,
    index: usize,
    current: bool,
    step: PlanStep,
    cards: StoredValue<Vec<Card>>,
    resolved: Signal<bool>,
    set_resolved: impl Fn(String, bool) + Copy + Send + Sync + 'static,
) -> impl IntoView {
    let (title, subtitle) = heading(tr, &step);
    let number = u32::try_from(index + 1).unwrap_or(u32::MAX);
    let advanced = use_advanced();
    let step = StoredValue::new(step);
    view! {
        <ActionCard
            number=number
            title=title
            subtitle=subtitle
            resolved=resolved
            open=current || ipc::preview_flag("open-all")
            open_all=use_advanced()
        >
            {move || step.with_value(|s| details(tr, s, cards))}
            // The step's stable key names the finding it comes from (e.g. `breach:<id>`).
            <AdvancedOnly>
                <p class="subtle small">
                    {move || {
                        tr.t_strings(
                            "plan-step-key",
                            &[("key", step.with_value(|s| s.key.clone()))],
                        )
                    }}
                </p>
            </AdvancedOnly>
            <div class="btn-row">
                <button
                    type="button"
                    // One main action per page: only the current step's button is filled.
                    class=move || {
                        if resolved.get() || !current { "btn btn-outline" } else { "btn btn-primary btn-main" }
                    }
                    aria-pressed=move || resolved.get().to_string()
                    on:click=move |_| {
                        let key = step.with_value(|s| s.key.clone());
                        set_resolved(key, !resolved.get_untracked());
                    }
                >
                    {move || {
                        tr.t(match (resolved.get(), advanced.get()) {
                            (true, false) => "simple-not-done",
                            (false, false) => "simple-done",
                            (true, true) => "plan-mark-unresolved",
                            (false, true) => "plan-mark-resolved",
                        })
                    }}
                </button>
            </div>
        </ActionCard>
    }
}

/// The body of a step: the platform card when there is one, general steps otherwise.
fn details(tr: Tr, step: &PlanStep, cards: StoredValue<Vec<Card>>) -> AnyView {
    let card_for = |id: &Option<String>| {
        id.as_ref()
            .and_then(|id| cards.with_value(|c| c.iter().find(|c| &c.id == id).cloned()))
    };
    match &step.kind {
        StepKind::BreachedAccount {
            title,
            verified,
            card,
            ..
        } => {
            let note = (!verified).then(|| {
                view! { <p class="note">{tr.t("step-breach-unverified")}</p> }
            });
            let body = match card_for(card) {
                Some(card) => {
                    // No checked password step for this service: the general steps cover it.
                    let generic = card
                        .actions_of(&[ActionKind::Password])
                        .next()
                        .is_none()
                        .then(|| generic_breach_steps(tr, title.clone()));
                    let guide = card_view(
                        tr,
                        card,
                        &[
                            ActionKind::Password,
                            ActionKind::TwoFactor,
                            ActionKind::Review,
                            ActionKind::Delete,
                        ],
                    );
                    view! { {generic} {guide} }.into_any()
                }
                None => generic_breach_steps(tr, title.clone()).into_any(),
            };
            view! { {note} {body} }.into_any()
        }
        StepKind::PublicProfile { url, card, .. } => {
            let guide = card_for(card)
                .map(|card| card_view(tr, card, &[ActionKind::Privacy, ActionKind::Delete]));
            view! {
                {guide}
                <p class="section-label">{tr.t("step-profile-url")}</p>
                <code class="profile-url">{url.clone()}</code>
            }
            .into_any()
        }
        StepKind::Phone { step } => {
            // The official page the step is based on, as text (links open only from Learn).
            let (en, fr) = step.sources();
            let url = if tr.locale.get_untracked() == vestige_i18n::Locale::FrCa {
                fr
            } else {
                en
            };
            view! {
                <p class="note small source-url">
                    {tr.t_strings("phone-source", &[("url", url.to_owned())])}
                </p>
            }
            .into_any()
        }
        _ => ().into_any(),
    }
}

fn generic_breach_steps(tr: Tr, service: String) -> impl IntoView {
    let s = || [("service", service.clone())];
    view! {
        <p class="label">{tr.t_strings("step-breach-generic-title", &s())}</p>
        <ol class="guide-steps">
            <li>{tr.t("step-breach-generic-1")}</li>
            <li>{tr.t("step-breach-generic-2")}</li>
            <li>{tr.t("step-breach-generic-3")}</li>
            <li>{tr.t("step-breach-generic-4")}</li>
        </ol>
        <p class="note">{tr.t_strings("step-breach-generic-note", &s())}</p>
    }
}

/// A platform card: its steps (with "Not verified" where a step could not be checked in this
/// language), the menus-change note, the last check date and the official sources as text.
pub(crate) fn card_view(tr: Tr, card: Card, kinds: &'static [ActionKind]) -> impl IntoView {
    let lang = lang(tr);
    let advanced = use_advanced();
    let actions: Vec<_> = card.actions_of(kinds).cloned().collect();
    let sources: Vec<_> = card
        .sources
        .iter()
        .filter(|s| actions.iter().any(|a| a.sources.contains(&s.id)))
        .cloned()
        .collect();
    let first_source = sources.first().map(|s| s.url.clone());
    let sources = StoredValue::new(sources);
    view! {
        <div class="guide">
            <p class="label">{tr.t_strings("card-guide-title", &[("service", card.name.clone())])}</p>
            <div class="guide-actions">
                {actions
                    .into_iter()
                    .map(|a| {
                        let verified = a.verified.get(lang);
                        view! {
                            <div class="step-item" class:unverified=!verified>
                                <h4>
                                    {a.title.get(lang).to_owned()}
                                    {(!verified)
                                        .then(|| {
                                            view! {
                                                <span class="tag tag-warning" title=tr.t("card-unverified-help")>
                                                    {tr.t("card-unverified")}
                                                </span>
                                            }
                                        })}
                                </h4>
                                <p>{a.body.get(lang).to_owned()}</p>
                                {a
                                    .path
                                    .as_ref()
                                    .map(|p| {
                                        view! { <span class="path">{p.get(lang).join(" → ")}</span> }
                                    })}
                                {(!verified)
                                    .then(|| view! { <p class="note">{tr.t("card-unverified-help")}</p> })}
                            </div>
                        }
                    })
                    .collect_view()}
            </div>
            <p class="note">{tr.t("card-menus-change")}</p>
            <AdvancedOnly>
                <p class="note">
                    {tr.t_strings("card-last-verified", &[("date", card.last_verified.clone())])}
                    " · "
                    <code>{card.id.clone()}</code>
                </p>
            </AdvancedOnly>
            // Simple: one official help page. Advanced: every source.
            {(!advanced.get_untracked())
                .then(|| {
                    first_source.map(|url| {
                        view! {
                            <p class="simple-help-label">{tr.t("simple-help-link")}</p>
                            <code class="profile-url">{url}</code>
                        }
                    })
                })}
            <AdvancedOnly>
                <p class="section-label">{tr.t("card-sources")}</p>
                <ul class="source-list">
                    {sources
                        .get_value()
                        .into_iter()
                        .map(|s| {
                            view! {
                                <li>
                                    <span class="source-title">{s.title.clone()}</span>
                                    <code class="profile-url">{s.url.clone()}</code>
                                </li>
                            }
                        })
                        .collect_view()}
                </ul>
            </AdvancedOnly>
        </div>
    }
}
