//! Stable identifiers for data providers.

use std::borrow::Cow;
use std::fmt;

use serde::{Deserialize, Serialize};

/// Stable, machine-readable identifier of a data provider (e.g. `"xposedornot"`).
///
/// Stored in the database and cache, so existing values must never change.
#[derive(Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(transparent)]
pub struct ProviderId(Cow<'static, str>);

impl ProviderId {
    pub const XPOSEDORNOT: Self = Self::from_static("xposedornot");
    pub const PWNED_PASSWORDS: Self = Self::from_static("pwnedpasswords");
    pub const HIBP: Self = Self::from_static("hibp");
    pub const WHATSMYNAME: Self = Self::from_static("whatsmyname");

    /// Creates an id from a static string. Use lowercase ASCII, no spaces.
    #[must_use]
    pub const fn from_static(id: &'static str) -> Self {
        Self(Cow::Borrowed(id))
    }

    /// Creates an id from an owned string (e.g. read back from the database).
    #[must_use]
    pub fn from_string(id: String) -> Self {
        Self(Cow::Owned(id))
    }

    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for ProviderId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "ProviderId({})", self.0)
    }
}

impl fmt::Display for ProviderId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn serializes_as_plain_string() {
        let json = serde_json::to_string(&ProviderId::XPOSEDORNOT).unwrap();
        assert_eq!(json, "\"xposedornot\"");
        let back: ProviderId = serde_json::from_str(&json).unwrap();
        assert_eq!(back, ProviderId::XPOSEDORNOT);
    }
}
