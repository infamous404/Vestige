//! Vestige's session logic, shared by the desktop app and the CLI (no Tauri, no UI): where the
//! data lives and the guard that keeps tests away from real data, opening the encrypted
//! storage, the user's own profile, the exposure and username checks, and saved results.
//!
//! The app and the CLI stay thin shells over this crate: one implementation, one set of rules.

pub mod cache;
pub mod checks;
pub mod clock;
pub mod datadir;
pub mod profile;
pub mod results;
pub mod store;
pub mod traffic;
