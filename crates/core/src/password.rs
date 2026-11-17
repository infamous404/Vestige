//! Result of a k-anonymity password check. The password itself never appears in this crate.

use serde::{Deserialize, Serialize};

/// How many times a password appeared in known breach corpora.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct PasswordExposure {
    pub times_seen: u64,
}

impl PasswordExposure {
    #[must_use]
    pub fn is_exposed(&self) -> bool {
        self.times_seen > 0
    }
}
