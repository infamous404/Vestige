//! Status and risk level, always as a shape **and** a word (never colour alone):
//! ✓ Good / Low risk (green), ! Worth a look / Medium risk (amber), ✕ Act now / High risk (red),
//! ? Not checked (grey). `docs/design/simple-mode-v2.md`, section 2.

use leptos::prelude::*;
use vestige_core::scoring::Level;

use crate::i18n::use_tr;
use crate::icons::{Icon, icon_with_class};

/// The risk level: shape and word ("Medium risk").
#[component]
pub(crate) fn LevelBadge(level: Level) -> impl IntoView {
    let tr = use_tr();
    let (glyph, key, class) = match level {
        Level::Low => (Icon::StatusGood, "level-badge-low", "status status-good"),
        Level::Medium => (Icon::StatusLook, "level-badge-medium", "status status-look"),
        Level::High => (Icon::StatusAct, "level-badge-high", "status status-act"),
    };
    view! {
        <span class=class>
            {icon_with_class(glyph, "icon status-icon")}
            <span>{move || tr.t(key)}</span>
        </span>
    }
}

/// "Not checked": shape and word, for a check that could not run.
#[component]
pub(crate) fn NotCheckedBadge() -> impl IntoView {
    let tr = use_tr();
    view! {
        <span class="status status-unknown">
            {icon_with_class(Icon::StatusUnknown, "icon status-icon")}
            <span>{move || tr.t("simple-status-unknown")}</span>
        </span>
    }
}
