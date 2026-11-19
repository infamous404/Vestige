//! Short first-run walkthrough (4 steps). Skippable; shown once.

use leptos::html;
use leptos::prelude::*;
use leptos::task::spawn_local;

use crate::i18n::use_tr;
use crate::icons::{Icon, icon};
use crate::ipc;

/// Step illustrations: `None` is the Vestige logo (first step), otherwise an icon.
const STEPS: [(Option<Icon>, &str, &str); 4] = [
    (None, "walkthrough-1-title", "walkthrough-1-body"),
    (
        Some(Icon::Form),
        "walkthrough-2-title",
        "walkthrough-2-body",
    ),
    (
        Some(Icon::Shield),
        "walkthrough-3-title",
        "walkthrough-3-body",
    ),
    (
        Some(Icon::Gauge),
        "walkthrough-4-title",
        "walkthrough-4-body",
    ),
];

#[component]
pub(crate) fn Walkthrough(on_done: Callback<()>) -> impl IntoView {
    let tr = use_tr();
    let step = RwSignal::new(0_usize);
    let heading = NodeRef::<html::H1>::new();
    let last = STEPS.len() - 1;

    let finish = move || {
        spawn_local(async move {
            // Not saved: the introduction simply shows again next time.
            let _ = ipc::finish_walkthrough().await;
            on_done.run(());
        });
    };

    // Move focus to the new heading so screen readers announce each step.
    Effect::new(move |previous: Option<usize>| {
        let current = step.get();
        if previous.is_some()
            && let Some(h) = heading.get()
        {
            let _ = h.focus();
        }
        current
    });

    view! {
        <main id="main" class="center-screen">
            <section class="card walkthrough" aria-label=move || tr.t("walkthrough-label")>
                <div class="card-top">
                    <p class="muted small">
                        {move || {
                            tr.t_counts(
                                "walkthrough-step",
                                &[("current", step.get() as u64 + 1), ("total", STEPS.len() as u64)],
                            )
                        }}
                    </p>
                    <button type="button" class="btn btn-ghost" on:click=move |_| finish()>
                        {move || tr.t("walkthrough-skip")}
                    </button>
                </div>
                <div class="wt-art">
                    {move || match STEPS[step.get()].0 {
                        None => view! { <img class="wt-logo" src="images/vestige-mark.png" alt="" /> }.into_any(),
                        Some(i) => view! { <div class="wt-illustration">{icon(i)}</div> }.into_any(),
                    }}
                </div>
                // Every step's text sits invisibly in the same grid cell, so the card always has
                // the height of the longest step (in the current language and width) and the
                // buttons never move between steps.
                <div class="wt-text">
                    {STEPS
                        .iter()
                        .map(|&(_, title, body)| {
                            view! {
                                <div class="wt-sizer" aria-hidden="true">
                                    <h1>{move || tr.t(title)}</h1>
                                    <p class="wt-body">{move || tr.t(body)}</p>
                                </div>
                            }
                        })
                        .collect_view()}
                    <div class="wt-current">
                        <h1 tabindex="-1" node_ref=heading>{move || tr.t(STEPS[step.get()].1)}</h1>
                        <p class="wt-body">{move || tr.t(STEPS[step.get()].2)}</p>
                    </div>
                </div>
                <div class="dots" aria-hidden="true">
                    {(0..STEPS.len())
                        .map(|i| view! { <span class="dot" class:active=move || step.get() == i></span> })
                        .collect_view()}
                </div>
                <div class="actions">
                    <button
                        type="button"
                        class="btn btn-secondary"
                        class:is-hidden=move || step.get() == 0
                        disabled=move || step.get() == 0
                        on:click=move |_| step.update(|s| *s = s.saturating_sub(1))
                    >
                        {move || tr.t("walkthrough-back")}
                    </button>
                    <Show
                        when=move || step.get() < last
                        fallback=move || {
                            view! {
                                <button type="button" class="btn btn-primary" on:click=move |_| finish()>
                                    {move || tr.t("walkthrough-done")}
                                </button>
                            }
                        }
                    >
                        <button
                            type="button"
                            class="btn btn-primary"
                            on:click=move |_| step.update(|s| *s = (*s + 1).min(last))
                        >
                            {move || tr.t("walkthrough-next")}
                        </button>
                    </Show>
                </div>
            </section>
        </main>
    }
}
