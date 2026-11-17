//! Concrete providers. Each file is one source; see `docs/providers.md` to add another.

pub mod hibp;
pub mod pwned_passwords;
pub mod xposedornot;

pub use hibp::Hibp;
pub use pwned_passwords::PwnedPasswords;
pub use xposedornot::XposedOrNot;

/// Parses a provider base URL known at compile time.
#[allow(clippy::expect_used)] // Literal constants, each covered by a unit test.
pub(crate) fn const_url(raw: &'static str) -> url::Url {
    url::Url::parse(raw).expect("built-in provider URL is valid")
}
