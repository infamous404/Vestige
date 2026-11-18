//! Action plan step: numbered square, title, collapsible details, optional "Resolved" tab.
//!
//! Disclosure pattern: the heading contains one button with `aria-expanded`.

use leptos::prelude::*;

use crate::i18n::use_tr;
use crate::icons::{Icon, icon_with_class};

#[component]
pub(crate) fn ActionCard(
    number: u32,
    title: String,
    subtitle: String,
    #[prop(into, default = Signal::stored(false))] resolved: Signal<bool>,
    #[prop(optional)] open: bool,
    /// Opens the card while true (the Advanced view opens every card); back to `open` after.
    #[prop(optional, into)]
    open_all: Option<Signal<bool>>,
    children: ChildrenFn,
) -> impl IntoView {
    let tr = use_tr();
    let expanded = RwSignal::new(open || open_all.is_some_and(|s| s.get_untracked()));
    if let Some(all) = open_all {
        Effect::new(move |previous: Option<bool>| {
            let now = all.get();
            if previous.is_some_and(|p| p != now) {
                expanded.set(now || open);
            }
            now
        });
    }
    let body_id = format!("action-body-{number}");
    let controls = body_id.clone();

    view! {
        <section class="card action-card" class:resolved=move || resolved.get()>
            <Show when=move || resolved.get()>
                <span class="resolved-tab">{move || tr.t("action-resolved")}</span>
            </Show>
            <h3 class="action-heading">
                <button
                    type="button"
                    class="action-head"
                    aria-expanded=move || expanded.get().to_string()
                    aria-controls=controls
                    on:click=move |_| expanded.update(|e| *e = !*e)
                >
                    <span class="num-square" aria-hidden="true">{number}</span>
                    <span class="action-title">{title}</span>
                    {icon_with_class(Icon::ChevronUp, "icon chevron")}
                </button>
            </h3>
            <p class="action-sub">{subtitle}</p>
            <Show when=move || expanded.get()>
                <div class="action-body" id=body_id.clone()>
                    {children()}
                </div>
            </Show>
        </section>
    }
}
