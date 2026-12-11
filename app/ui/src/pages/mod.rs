//! Screens.

mod clean;
mod connections;
mod consent;
mod dashboard;
#[cfg(debug_assertions)]
mod design_preview;
mod firewall;
mod generator;
mod history;
mod ledger;
pub(crate) mod plan;
mod practices;
mod settings;
mod shell;
mod storage_error;
pub(crate) mod traffic;
mod traffic_dash;
mod walkthrough;

pub(crate) use consent::ConsentScreen;
pub(crate) use shell::MainShell;
pub(crate) use storage_error::StorageErrorScreen;
