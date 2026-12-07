//! Reusable UI pieces.
//!
//! Used by the pages and by the development design preview.

mod action_card;
mod gauge;
mod page;
mod status;
mod tabs;

pub(crate) use action_card::ActionCard;
pub(crate) use gauge::ScoreGauge;
pub(crate) use page::PageFrame;
pub(crate) use status::{LevelBadge, NotCheckedBadge};
pub(crate) use tabs::SectionTabs;

/// Moves keyboard focus to the element with this id, after the next frame (so a part that just
/// appeared is in the page). A heading needs `tabindex="-1"`.
pub(crate) fn focus_soon(id: &'static str) {
    leptos::prelude::request_animation_frame(move || {
        if let Some(el) = leptos::prelude::document().get_element_by_id(id) {
            let _ = wasm_bindgen::JsCast::unchecked_into::<web_sys::HtmlElement>(el).focus();
        }
    });
}
