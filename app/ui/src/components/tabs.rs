//! Section tabs under the page header (`docs/design/ui-v3.md`, section 4): one row of buttons,
//! the current one marked with `aria-pressed` and a visible underline (never colour alone).
//! A page adds a module later by adding one tab.

use leptos::prelude::*;

use crate::i18n::use_tr;

#[component]
pub(crate) fn SectionTabs<T>(
    current: RwSignal<T>,
    /// (value, message id of its name)
    tabs: Vec<(T, &'static str)>,
    /// Message id naming the group, for screen readers.
    label: &'static str,
) -> impl IntoView
where
    T: Copy + PartialEq + Send + Sync + 'static,
{
    let tr = use_tr();
    view! {
        <div class="section-tabs" role="group" aria-label=move || tr.t(label)>
            {tabs
                .into_iter()
                .map(|(value, key)| {
                    view! {
                        <button
                            type="button"
                            class="section-tab"
                            class:active=move || current.get() == value
                            aria-pressed=move || (current.get() == value).to_string()
                            on:click=move |_| current.set(value)
                        >
                            {move || tr.t(key)}
                        </button>
                    }
                })
                .collect_view()}
        </div>
    }
}
