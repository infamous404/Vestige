//! "How Vestige works": the four short pages that used to open the first run, now a folded card
//! on the Learn page (`docs/design/simple-mode-v2.md`, section 4: moved, not deleted).

use leptos::prelude::*;

use crate::i18n::use_tr;
use crate::icons::{Icon, icon};

const STEPS: [(Icon, &str, &str); 4] = [
    (Icon::Shield, "walkthrough-1-title", "walkthrough-1-body"),
    (Icon::Form, "walkthrough-2-title", "walkthrough-2-body"),
    (Icon::Lock, "walkthrough-3-title", "walkthrough-3-body"),
    (Icon::Gauge, "walkthrough-4-title", "walkthrough-4-body"),
];

#[component]
pub(crate) fn HowItWorks() -> impl IntoView {
    let tr = use_tr();
    view! {
        <details class="card how-it-works">
            <summary>
                <h2>{move || tr.t("how-it-works-title")}</h2>
            </summary>
            <ol class="how-steps">
                {STEPS
                    .into_iter()
                    .map(|(glyph, title, body)| {
                        view! {
                            <li>
                                <span class="how-icon" aria-hidden="true">{icon(glyph)}</span>
                                <div>
                                    <h3>{move || tr.t(title)}</h3>
                                    <p>{move || tr.t(body)}</p>
                                </div>
                            </li>
                        }
                    })
                    .collect_view()}
            </ol>
        </details>
    }
}
