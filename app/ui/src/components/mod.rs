//! Reusable UI pieces.
//!
//! Some are used only by the development design preview until their real pages land (action
//! plan in step 5), hence the release-only allowance below.
#![cfg_attr(not(debug_assertions), allow(dead_code, unused_imports))]

mod action_card;
mod gauge;

pub(crate) use action_card::ActionCard;
pub(crate) use gauge::ScoreGauge;
