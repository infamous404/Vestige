//! Simple / Advanced view (`docs/design/simple-advanced.md`). Display only: it never changes
//! what Vestige checks, sends, stores, scores or exports.
//!
//! The mode is read in this module only. Pages use [`AdvancedOnly`] around everything Advanced
//! adds, [`SimpleOnly`] around secondary text that Advanced replaces, and [`use_advanced`] where
//! Advanced opens rows, cards and panels (My connections, action plan, "Why this score"). A guard test
//! (`xtask/tests/workspace_guard.rs`) checks both rules, and that warnings, notices,
//! attributions, "approximate", "unverified", errors and score points are never inside an
//! `AdvancedOnly` block.

use leptos::prelude::*;
use leptos::task::spawn_local;
use vestige_ipc::DisplayMode;

use crate::app::{Errors, StatusCtx};
use crate::i18n::use_tr;
use crate::ipc;

/// The current view, provided as context by the root component.
#[derive(Clone, Copy)]
pub(crate) struct DisplayCtx(pub(crate) RwSignal<DisplayMode>);

/// Shows its children in the Advanced view only. In Simple they are not in the page at all
/// (not merely hidden).
#[component]
pub(crate) fn AdvancedOnly(children: ChildrenFn) -> impl IntoView {
    let DisplayCtx(mode) = expect_context::<DisplayCtx>();
    view! { <Show when=move || mode.get().is_advanced()>{children()}</Show> }
}

/// Shown in the Advanced view, and also in Simple while `on` is true. For a setting that is
/// Advanced but, once turned on, changes what leaves the computer: in Simple it stays visible
/// (and can be turned off) for as long as it is on.
#[component]
pub(crate) fn AdvancedOrWhileOn(on: Signal<bool>, children: ChildrenFn) -> impl IntoView {
    let DisplayCtx(mode) = expect_context::<DisplayCtx>();
    view! { <Show when=move || mode.get().is_advanced() || on.get()>{children()}</Show> }
}

/// Shown in the Simple view only: secondary text that Advanced replaces with its fuller
/// version. Never for warnings, points or attributions (guard test).
#[component]
pub(crate) fn SimpleOnly(children: ChildrenFn) -> impl IntoView {
    let DisplayCtx(mode) = expect_context::<DisplayCtx>();
    view! { <Show when=move || !mode.get().is_advanced()>{children()}</Show> }
}

/// The view as a reactive value, for what a wrapper cannot express: Advanced opens the rows,
/// cards and panels it details (My connections rows, action cards, "Why this score").
pub(crate) fn use_advanced() -> Signal<bool> {
    let DisplayCtx(mode) = expect_context::<DisplayCtx>();
    Signal::derive(move || mode.get().is_advanced())
}

/// Saves a new choice and updates the window at once. A failed save shows the error banner.
pub(crate) fn choose(mode: DisplayMode) {
    let DisplayCtx(current) = expect_context::<DisplayCtx>();
    let StatusCtx(status) = expect_context::<StatusCtx>();
    let errors = Errors::get();
    current.set(mode);
    spawn_local(async move {
        match ipc::set_display_mode(mode).await {
            Ok(updated) => status.set(Some(updated)),
            Err(_) => errors.save_failed(),
        }
    });
}

/// "Simple | Advanced": a two-button group with `aria-pressed`, in the top bar and in Settings.
#[component]
pub(crate) fn DisplaySwitch() -> impl IntoView {
    let tr = use_tr();
    let DisplayCtx(current) = expect_context::<DisplayCtx>();
    let button = move |mode: DisplayMode, key: &'static str| {
        view! {
            <button
                type="button"
                class="seg-btn"
                class:active=move || current.get() == mode
                aria-pressed=move || (current.get() == mode).to_string()
                on:click=move |_| choose(mode)
            >
                {move || tr.t(key)}
            </button>
        }
    };
    view! {
        <div class="segmented" role="group" aria-label=move || tr.t("display-label")>
            {button(DisplayMode::Simple, "display-simple")}
            {button(DisplayMode::Advanced, "display-advanced")}
        </div>
    }
}
