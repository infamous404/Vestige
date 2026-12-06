//! Vestige core: domain models, scoring and report rules.
//!
//! This crate is deliberately pure: no network, no filesystem, no clock, no randomness.
//! It must keep compiling for `wasm32-unknown-unknown` so the Leptos frontend can share its types.

pub mod breach;
pub mod clean;
pub mod connections;
pub mod date;
pub mod email;
pub mod explain;
pub mod findings;
pub mod firewall;
pub mod generator;
pub mod history;
pub mod ledger;
pub mod password;
pub mod phone;
pub mod plan;
pub mod practices;
pub mod profile;
pub mod provider;
pub mod remediation;
pub mod report;
pub mod scan;
pub mod scoring;
pub mod traffic;

pub use breach::{Breach, BreachDate, DataCategory, DataClass, PasswordRisk};
pub use date::CalendarDate;
pub use email::{EmailAddress, EmailError};
pub use password::PasswordExposure;
pub use profile::{
    CheckStop, ProfileExposure, ProfileGroup, ProfileHit, ProfileScan, SiteStatus, UncertainReason,
    UsernameTally,
};
pub use provider::ProviderId;
