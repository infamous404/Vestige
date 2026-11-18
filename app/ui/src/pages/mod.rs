//! Screens.

mod connections;
mod consent;
mod dashboard;
#[cfg(debug_assertions)]
mod design_preview;
mod display_choice;
mod generator;
mod history;
mod ledger;
pub(crate) mod plan;
mod practices;
mod profiles;
mod settings;
mod shell;
mod storage_error;
mod walkthrough;

pub(crate) use consent::ConsentScreen;
pub(crate) use display_choice::DisplayChoice;
pub(crate) use shell::MainShell;
pub(crate) use storage_error::StorageErrorScreen;
pub(crate) use walkthrough::Walkthrough;
