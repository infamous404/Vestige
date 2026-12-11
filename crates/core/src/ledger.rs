//! The network ledger: one entry per request Vestige itself sent. Shared by the backend (which
//! records) and the window (which shows).
//!
//! An entry never holds personal data: no address, no username, no password, no path, no
//! query. The host is written as the allowlist names it, so a site that puts the username in
//! its host name appears as `*.example.com`.

use serde::{Deserialize, Serialize};

/// Why a request was made. Each purpose sends exactly one kind of personal data.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Purpose {
    /// Home's "Check": is this email address in known breaches?
    BreachLookup,
    /// "Is my password safe?" (Password maker) or the command line
    /// (`vestige check --password-stdin`), optional: is this password in breach lists?
    PasswordCheck,
    /// Home's "Check" or "Check a name once": is there a public profile under this username?
    UsernameCheck,
}

/// The kind of personal data a request carried (the kind, never the value).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DataSent {
    /// One full email address.
    EmailAddress,
    /// The first 5 characters of the password's SHA-1 fingerprint. Never the password.
    PasswordHashPrefix,
    /// One username.
    Username,
}

impl Purpose {
    pub const ALL: [Self; 3] = [Self::BreachLookup, Self::PasswordCheck, Self::UsernameCheck];

    /// What a request made for this purpose carries.
    #[must_use]
    pub fn data_sent(self) -> DataSent {
        match self {
            Self::BreachLookup => DataSent::EmailAddress,
            Self::PasswordCheck => DataSent::PasswordHashPrefix,
            Self::UsernameCheck => DataSent::Username,
        }
    }

    /// Fluent message id of the purpose's name.
    #[must_use]
    pub fn message_id(self) -> &'static str {
        match self {
            Self::BreachLookup => "ledger-purpose-breach",
            Self::PasswordCheck => "ledger-purpose-password",
            Self::UsernameCheck => "ledger-purpose-username",
        }
    }
}

impl DataSent {
    /// Fluent message id of the data kind's name.
    #[must_use]
    pub fn message_id(self) -> &'static str {
        match self {
            Self::EmailAddress => "ledger-data-email",
            Self::PasswordHashPrefix => "ledger-data-prefix",
            Self::Username => "ledger-data-username",
        }
    }
}

/// One request that left the computer (each retry is its own entry).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LedgerEntry {
    /// When it was sent (Unix seconds).
    pub at: u64,
    /// The host as the allowlist names it (`api.example.com`, or `*.example.com` for a site
    /// that puts the username in its host name). Never a path or a query.
    pub host: String,
    pub purpose: Purpose,
    /// Approximate size of the request (address and headers), before encryption.
    pub bytes_sent: u32,
    /// Size of the answer's body as received; 0 if there was none.
    pub bytes_received: u32,
    /// The HTTP status of the answer, or `None` if no answer came (network error, timeout,
    /// answer too large).
    pub status: Option<u16>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_purpose_sends_one_kind_of_data() {
        let kinds: Vec<DataSent> = Purpose::ALL.iter().map(|p| p.data_sent()).collect();
        assert_eq!(
            kinds,
            [
                DataSent::EmailAddress,
                DataSent::PasswordHashPrefix,
                DataSent::Username
            ]
        );
    }
}
