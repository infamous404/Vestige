//! Vestige data providers.
//!
//! Everything that talks to the network lives here, behind small traits so sources can be
//! swapped, stacked with fallback, and tested against mock servers.
//!
//! - [`http::PoliteClient`]: the only HTTP client. Per-host rate limits, timeouts, bounded
//!   retries, response size cap, HTTPS-only, offline switch, and no URLs in error messages
//!   (URLs can contain the user's email).
//! - [`ledger`]: every request the client sends is recorded (host, time, purpose, sizes; no
//!   personal data), for the Network ledger page.
//! - [`cache`]: results cached under keyed hashes, so cache keys never contain raw emails.
//! - [`traits`]: one trait per capability ([`traits::EmailBreachProvider`],
//!   [`traits::PasswordProvider`]).
//! - [`service::EmailBreachService`]: cache + ordered fallback across email breach providers.
//! - [`sources`]: concrete providers (XposedOrNot, Pwned Passwords, Have I Been Pwned).
//!
//! Adding a provider: see `docs/providers.md`.

pub mod cache;
mod de;
pub mod error;
pub mod http;
pub mod ledger;
pub mod profiles;
pub mod rate_limit;
pub mod scan;
pub mod service;
pub mod sources;
pub mod traits;

pub use error::ProviderError;
