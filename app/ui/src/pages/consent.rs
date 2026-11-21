//! First run, step 1 of 3: what Vestige does, in two sentences, and the required "this is my
//! own information" agreement (the ethical-use disclaimer). Language switch on the same screen.

use leptos::ev::SubmitEvent;
use leptos::prelude::*;
use leptos::task::spawn_local;

use crate::app::{LanguageSwitch, Wordmark};
use crate::i18n::use_tr;
use crate::ipc;

#[component]
pub(crate) fn ConsentScreen(on_accepted: Callback<()>) -> impl IntoView {
    let tr = use_tr();
    let checked = RwSignal::new(false);
    let busy = RwSignal::new(false);
    let failed = RwSignal::new(false);

    let submit = move |ev: SubmitEvent| {
        ev.prevent_default();
        if !checked.get() || busy.get() {
            return;
        }
        busy.set(true);
        failed.set(false);
        spawn_local(async move {
            match ipc::accept_consent(true).await {
                Ok(()) => on_accepted.run(()),
                Err(_) => {
                    failed.set(true);
                    busy.set(false);
                }
            }
        });
    };

    view! {
        <main id="main" class="center-screen">
            <form
                class="card consent first-run"
                on:submit=submit
                aria-labelledby="consent-title"
            >
                <div class="card-top">
                    <Wordmark />
                    <LanguageSwitch />
                </div>
                <p class="first-run-step">
                    {move || tr.t_counts("walkthrough-step", &[("current", 1), ("total", 3)])}
                </p>
                <h1 id="consent-title">{move || tr.t("firstrun-welcome-title")}</h1>
                <p class="first-run-lead">{move || tr.t("firstrun-welcome-body")}</p>
                <label class="checkbox checkbox-large">
                    <input
                        type="checkbox"
                        required=true
                        prop:checked=move || checked.get()
                        on:change=move |ev| checked.set(event_target_checked(&ev))
                    />
                    <span>{move || tr.t("firstrun-agree")}</span>
                </label>
                <p class="subtle small">{move || tr.t("consent-own-only")}</p>
                <Show when=move || failed.get()>
                    <p class="error" role="alert">{move || tr.t("error-save")}</p>
                </Show>
                <div class="actions">
                    <button
                        type="submit"
                        class="btn btn-primary btn-main"
                        disabled=move || !checked.get() || busy.get()
                    >
                        {move || tr.t("consent-continue")}
                    </button>
                </div>
            </form>
        </main>
    }
}
