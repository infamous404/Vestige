//! Phone results on Home (`docs/design/phone-lookup.md`): one card per saved number, in the
//! style of the other results. Both views show the number masked, its type, country and broad
//! area, and "What someone can learn" (Simple: the first two lines and "Show more"). Advanced
//! adds every field, each saying "Not in the data for this country" when the data has nothing.
//! The full number only appears after "Show the full number" (Advanced), fetched from the
//! backend on that click. Also "Check a number once, without saving it" (Advanced).
//!
//! Nothing here is sent anywhere: the backend works the facts out from the bundled data.

use leptos::prelude::*;
use leptos::task::spawn_local;
use vestige_core::explain::{Explainer as _, Subject};
use vestige_core::phone::{LineType, PhoneFacts, PhoneFormats, steps};
use vestige_ipc::{IpcError, PhoneResult};

use crate::display::{AdvancedOnly, use_advanced};
use crate::i18n::use_tr;
use crate::ipc;
use crate::pages::shell::{Nav, Page};

/// libphonenumber release of the bundled data (shown in Advanced). Kept equal to
/// `vestige_phone_data::LIBPHONENUMBER_VERSION` by a guard test (the window does not link the
/// data crate).
const DATA_VERSION: &str = "9.0.44";
const DATA_DATE: &str = "2026-11-20";

/// More time zones than this are folded (a number for a whole country code can have dozens).
const ZONES_SHOWN: usize = 3;

#[component]
pub(crate) fn PhoneResults(results: RwSignal<Vec<PhoneResult>>) -> impl IntoView {
    let tr = use_tr();
    view! {
        <For
            each=move || results.get().into_iter().enumerate()
            key=|(i, r)| (*i, r.id, r.facts.masked.clone())
            children=move |(i, r)| {
                // Follows the language switch.
                let title = Signal::derive(move || {
                    tr.t_strings("home-item-phone", &[("n", (i + 1).to_string())])
                });
                view! { <PhoneCard id=Some(r.id) facts=r.facts title=title formats=None /> }
            }
        />
    }
}

/// One number's facts. `id` is the saved number's id (for "Show the full number" and the plan);
/// `None` for a one-off number, whose `formats` are already known.
#[component]
fn PhoneCard(
    id: Option<i64>,
    facts: PhoneFacts,
    #[prop(into)] title: Signal<String>,
    formats: Option<PhoneFormats>,
) -> impl IntoView {
    let tr = use_tr();
    let advanced = use_advanced();
    let Nav(page) = expect_context::<Nav>();
    let facts = StoredValue::new(facts);
    let more = RwSignal::new(false);
    let added = RwSignal::new(false);
    let full = RwSignal::new(formats);
    let failed = RwSignal::new(None::<IpcError>);
    let title_id = format!("phone-{}", id.unwrap_or(0));
    let labelled_by = title_id.clone();

    let not_in_data = move || tr.t("phone-not-in-data");
    let type_name = move || facts.with_value(|f| tr.t(f.line_type.message_id()));
    let summary = move || {
        facts.with_value(|f| {
            let mut parts = vec![type_name(), tr.with(|i| i.phone_country(f))];
            if let Some(area) = &f.area_broad {
                parts.push(tr.with(|i| i.localized(area)));
            }
            parts.join(" · ")
        })
    };
    let lines = move || {
        let all = facts.with_value(|f| tr.with(|i| i.explain_lines(Subject::PhoneReveals(f))));
        let shown = if advanced.get() || more.get() {
            all.len()
        } else {
            2
        };
        all.into_iter()
            .take(shown)
            .map(|l| view! { <p>{l}</p> })
            .collect_view()
    };
    let has_more = move || facts.with_value(|f| vestige_core::phone::reveals(f).len() > 2);
    let plan_steps = StoredValue::new(facts.with_value(steps));
    let can_plan = id.is_some() && plan_steps.with_value(|s| !s.is_empty());
    let add_to_plan = move |_| {
        let todo = plan_steps.get_value();
        spawn_local(async move {
            for step in todo {
                if let Err(err) = ipc::add_phone_step(step).await {
                    failed.set(Some(err));
                    return;
                }
            }
            added.set(true);
        });
    };
    let toggle_full = move |_| {
        if full.with_untracked(Option::is_some) && id.is_some() {
            full.set(None);
            return;
        }
        let Some(id) = id else { return };
        spawn_local(async move {
            match ipc::phone_formats(id).await {
                Ok(f) => full.set(Some(f)),
                Err(err) => failed.set(Some(err)),
            }
        });
    };
    let yes_no = move |b: bool| tr.t(if b { "phone-yes" } else { "phone-no" });
    let valid = facts.with_value(|f| f.valid);

    view! {
        <section class="card phone-card" aria-labelledby=labelled_by>
            <h2 id=title_id>{move || format!("{} ({})", title.get(), facts.with_value(|f| f.masked.clone()))}</h2>
            <p class="simple-line">{summary}</p>
            {facts
                .with_value(|f| f.read_as_plus_one)
                .then(|| view! { <p class="subtle small">{move || tr.t("phone-read-as-plus-one")}</p> })}
            <h3 class="small-heading">{move || tr.t("phone-learn-title")}</h3>
            <div class="explain-lines">{lines}</div>
            <Show when=move || has_more() && !advanced.get()>
                <button
                    type="button"
                    class="link-button"
                    aria-expanded=move || more.get().to_string()
                    on:click=move |_| more.update(|m| *m = !*m)
                >
                    {move || tr.t(if more.get() { "phone-show-less" } else { "phone-show-more" })}
                </button>
            </Show>

            <AdvancedOnly>
                <dl class="conn-advanced phone-facts">
                    <dt>{move || tr.t("phone-valid")}</dt>
                    <dd>{move || yes_no(valid)}</dd>
                    <dt>{move || tr.t("phone-possible")}</dt>
                    <dd>{move || yes_no(facts.with_value(|f| f.possible))}</dd>
                    {move || match full.get() {
                        Some(f) => view! {
                            <dt>{move || tr.t("phone-format-international")}</dt>
                            <dd class="mono">{f.international.clone()}</dd>
                            <dt>{move || tr.t("phone-format-national")}</dt>
                            <dd class="mono">{f.national.clone()}</dd>
                            <dt>{move || tr.t("phone-format-e164")}</dt>
                            <dd class="mono">{f.e164.clone()}</dd>
                        }
                            .into_any(),
                        None => view! {
                            <dt>{move || tr.t("phone-format-international")}</dt>
                            <dd class="mono">{facts.with_value(|f| f.masked.clone())}</dd>
                        }
                            .into_any(),
                    }}
                    <dt>{move || tr.t("phone-country")}</dt>
                    <dd>{move || facts.with_value(|f| tr.with(|i| i.phone_country(f)))}</dd>
                    <dt>{move || tr.t("phone-area")}</dt>
                    <dd>
                        {move || {
                            facts.with_value(|f| match &f.area {
                                Some(a) => view! {
                                    {tr.with(|i| i.localized(a))}
                                    <span class="subtle small block">{tr.t("phone-area-note")}</span>
                                    <span class="subtle small block">{tr.t("phone-area-data-name")}</span>
                                }
                                    .into_any(),
                                None => not_in_data().into_any(),
                            })
                        }}
                    </dd>
                    <dt>{move || tr.t("phone-type")}</dt>
                    <dd>
                        {type_name}
                        {facts
                            .with_value(|f| f.line_type == LineType::FixedLineOrMobile)
                            .then(|| view! {
                                <span class="subtle small block">{move || tr.t("phone-type-fixed-or-mobile-note")}</span>
                            })}
                    </dd>
                    <dt>{move || tr.t("phone-carrier")}</dt>
                    <dd>
                        {move || {
                            facts.with_value(|f| match &f.carrier {
                                Some(c) => view! {
                                    {c.clone()}
                                    <span class="subtle small block">{tr.t("phone-carrier-note")}</span>
                                }
                                    .into_any(),
                                None => not_in_data().into_any(),
                            })
                        }}
                    </dd>
                    <dt>{move || tr.t("phone-time-zones")}</dt>
                    <dd>{move || facts.with_value(|f| zones(f, tr))}</dd>
                </dl>
                {id.map(|_| view! {
                    <button type="button" class="btn btn-outline btn-sm" on:click=toggle_full>
                        {move || tr.t(if full.get().is_some() { "phone-hide-full" } else { "phone-show-full" })}
                    </button>
                })}
                <p class="subtle small">
                    {move || {
                        tr.t_strings(
                            "phone-data-date",
                            &[("version", DATA_VERSION.to_owned()), ("date", DATA_DATE.to_owned())],
                        )
                    }}
                </p>
            </AdvancedOnly>

            <p class="note small">{move || tr.t("phone-no-score")}</p>
            {can_plan.then(|| view! {
                <Show
                    when=move || added.get()
                    fallback=move || view! {
                        <button type="button" class="btn btn-outline btn-sm" on:click=add_to_plan>
                            {move || tr.t("phone-add-plan")}
                        </button>
                    }
                >
                    <p class="small">
                        {move || tr.t("phone-added")} " "
                        <button type="button" class="link-button" on:click=move |_| page.set(Page::ActionPlan)>
                            {move || tr.t("simple-nav-plan")}
                        </button>
                    </p>
                </Show>
            })}
            <Show when=move || failed.get().is_some()>
                <p class="error small" role="alert">
                    {move || failed.get().map(|e| tr.t(e.message_id())).unwrap_or_default()}
                </p>
            </Show>
        </section>
    }
}

/// Time zones, folded when there are many.
fn zones(f: &PhoneFacts, tr: crate::i18n::Tr) -> AnyView {
    if f.time_zones.is_empty() {
        return tr.t("phone-not-in-data").into_any();
    }
    let list = f.time_zones.join(", ");
    if f.time_zones.len() <= ZONES_SHOWN {
        return list.into_any();
    }
    let count = f.time_zones.len() as u64;
    view! {
        <details>
            <summary>{tr.t_counts("phone-time-zones-many", &[("count", count)])}</summary>
            <span class="small">{list}</span>
        </details>
    }
    .into_any()
}

/// "Check a number once, without saving it" (Advanced, inside Your information): the facts and
/// formats of the number just typed, on this page only.
#[component]
pub(crate) fn PhoneOnceCheck() -> impl IntoView {
    let tr = use_tr();
    let open = RwSignal::new(false);
    let draft = RwSignal::new(String::new());
    let result = RwSignal::new(None::<vestige_ipc::PhoneOnce>);
    let error = RwSignal::new(None::<IpcError>);
    let on_submit = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        let value = draft.get_untracked();
        spawn_local(async move {
            match ipc::check_phone_once(value).await {
                Ok(r) => {
                    result.set(Some(r));
                    error.set(None);
                    // The number stays in the result only, not in the field.
                    draft.set(String::new());
                }
                Err(err) => error.set(Some(err)),
            }
        });
    };
    view! {
        <button
            type="button"
            class="link-button"
            aria-expanded=move || open.get().to_string()
            aria-controls="phone-once-form"
            on:click=move |_| open.update(|o| *o = !*o)
        >
            {move || tr.t("phone-once-link")}
        </button>
        <Show when=move || open.get()>
            <form id="phone-once-form" class="once-form" on:submit=on_submit>
                <p class="subtle small">{move || tr.t("phone-once-help")}</p>
                <div class="add-row">
                    <input
                        id="phone-once"
                        aria-label=move || tr.t("phone-once-label")
                        class="input"
                        type="tel"
                        autocomplete="off"
                        maxlength="40"
                        placeholder=move || tr.t("home-phone-placeholder")
                        aria-describedby="phone-once-hint"
                        prop:value=move || draft.get()
                        on:input=move |ev| draft.set(event_target_value(&ev))
                    />
                    <button type="submit" class="btn btn-outline btn-sm">
                        {move || tr.t("phone-once-button")}
                    </button>
                </div>
                <p id="phone-once-hint" class="subtle small">{move || tr.t("home-phone-hint")}</p>
                <Show when=move || error.get().is_some()>
                    <p class="error small" role="alert">
                        {move || error.get().map(|e| tr.t(e.message_id())).unwrap_or_default()}
                    </p>
                </Show>
            </form>
            {move || {
                result
                    .get()
                    .map(|r| {
                        view! {
                            <PhoneCard id=None facts=r.facts title=Signal::derive(move || tr.t("phone-once-label")) formats=Some(r.formats) />
                        }
                    })
            }}
        </Show>
    }
}
