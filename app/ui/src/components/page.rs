//! The page template (`docs/design/ui-v3.md`, section 5): every page, in both views, starts with
//! its one name as the only `h1` and a one-line purpose, then its body (notices, the main action,
//! the result, folded details). A guard test checks that every page uses it.

use leptos::prelude::*;

use crate::i18n::use_tr;

#[component]
pub(crate) fn PageFrame(
    /// The page's name: the same message as its sidebar entry, in both views.
    title: &'static str,
    /// One line: what this page is for.
    purpose: &'static str,
    children: Children,
) -> impl IntoView {
    let tr = use_tr();
    view! {
        <header class="page-head">
            <h1>{move || tr.t(title)}</h1>
            <p class="page-purpose">{move || tr.t(purpose)}</p>
        </header>
        <div class="stack">{children()}</div>
    }
}
