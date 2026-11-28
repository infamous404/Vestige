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
