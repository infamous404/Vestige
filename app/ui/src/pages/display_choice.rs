//! First-run question, asked once: Simple (recommended) or Advanced. It can be changed at any
//! time in the top bar or in Settings.

use leptos::prelude::*;
use vestige_ipc::DisplayMode;

use crate::display::choose;
use crate::i18n::use_tr;

#[component]
pub(crate) fn DisplayChoice() -> impl IntoView {
    let tr = use_tr();
    let option = move |mode: DisplayMode, title: &'static str, body: &'static str| {
        view! {
            <button type="button" class="choice-card" on:click=move |_| choose(mode)>
                <span class="choice-title">{move || tr.t(title)}</span>
                <span class="choice-body">{move || tr.t(body)}</span>
            </button>
        }
    };
    view! {
        <main id="main" class="center-screen">
            <section class="card walkthrough" aria-labelledby="display-choice-title">
                <h1 id="display-choice-title">{move || tr.t("display-choice-title")}</h1>
                <p class="wt-body">{move || tr.t("display-choice-intro")}</p>
                <div class="choice-row">
                    {option(
                        DisplayMode::Simple,
                        "display-choice-simple",
                        "display-choice-simple-body",
                    )}
                    {option(
                        DisplayMode::Advanced,
                        "display-choice-advanced",
                        "display-choice-advanced-body",
                    )}
                </div>
                <p class="subtle small">{move || tr.t("display-choice-later")}</p>
            </section>
        </main>
    }
}
