//! The user's own email address, with redaction built in.

use std::fmt;

use serde::{Deserialize, Serialize};
use zeroize::{Zeroize, ZeroizeOnDrop};

/// Maximum total length allowed by RFC 5321.
const MAX_LEN: usize = 254;
const MAX_LOCAL_LEN: usize = 64;

/// An email address belonging to the user's profile.
///
/// - Normalised on parse (trimmed, lowercased) because breach databases match case-insensitively.
/// - `Debug` and `Display` never reveal the address. Use [`EmailAddress::expose`] where the raw
///   value is genuinely needed (a provider request, the encrypted database), and
///   [`EmailAddress::masked`] for anything shown in logs or exported in redacted form.
/// - Wiped from memory on drop.
#[derive(Clone, PartialEq, Eq, Hash, Serialize, Deserialize, Zeroize, ZeroizeOnDrop)]
#[serde(try_from = "String", into = "String")]
pub struct EmailAddress(String);

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum EmailError {
    #[error("the email address is empty")]
    Empty,
    #[error("the email address is too long")]
    TooLong,
    #[error("the email address must contain exactly one '@'")]
    MissingOrExtraAt,
    #[error("the part before '@' is empty or too long")]
    InvalidLocalPart,
    #[error("the domain after '@' is not valid")]
    InvalidDomain,
    #[error("the email address contains spaces or control characters")]
    InvalidCharacters,
}

impl EmailAddress {
    /// Parses and normalises an address. Deliberately pragmatic: it rejects obvious mistakes,
    /// it does not try to implement every corner of RFC 5322.
    pub fn parse(input: &str) -> Result<Self, EmailError> {
        let normalised = input.trim().to_lowercase();
        if normalised.is_empty() {
            return Err(EmailError::Empty);
        }
        if normalised.len() > MAX_LEN {
            return Err(EmailError::TooLong);
        }
        if normalised
            .chars()
            .any(|c| c.is_whitespace() || c.is_control())
        {
            return Err(EmailError::InvalidCharacters);
        }
        let mut parts = normalised.split('@');
        let (Some(local), Some(domain), None) = (parts.next(), parts.next(), parts.next()) else {
            return Err(EmailError::MissingOrExtraAt);
        };
        if local.is_empty() || local.len() > MAX_LOCAL_LEN {
            return Err(EmailError::InvalidLocalPart);
        }
        if !is_valid_domain(domain) {
            return Err(EmailError::InvalidDomain);
        }
        Ok(Self(normalised))
    }

    /// The raw, normalised address. Every call site is a place where personal data leaves
    /// this type: keep them few and deliberate.
    #[must_use]
    pub fn expose(&self) -> &str {
        &self.0
    }

    /// A redacted form safe for logs and redacted exports, e.g. `j•••@e•••.com`.
    #[must_use]
    pub fn masked(&self) -> String {
        let (local, domain) = self.0.split_once('@').unwrap_or((&self.0, ""));
        let (domain_name, tld) = domain.rsplit_once('.').unwrap_or((domain, ""));
        format!(
            "{}•••@{}•••.{}",
            first_char(local),
            first_char(domain_name),
            tld
        )
    }
}

fn first_char(s: &str) -> String {
    s.chars().next().map(String::from).unwrap_or_default()
}

fn is_valid_domain(domain: &str) -> bool {
    if domain.is_empty() || domain.len() > 253 || !domain.contains('.') {
        return false;
    }
    domain.split('.').all(|label| {
        !label.is_empty()
            && label.len() <= 63
            && !label.starts_with('-')
            && !label.ends_with('-')
            && label.chars().all(|c| c.is_alphanumeric() || c == '-')
    })
}

impl TryFrom<String> for EmailAddress {
    type Error = EmailError;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        Self::parse(&value)
    }
}

impl From<EmailAddress> for String {
    fn from(value: EmailAddress) -> Self {
        value.0.clone()
    }
}

impl fmt::Debug for EmailAddress {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("EmailAddress(<redacted>)")
    }
}

impl fmt::Display for EmailAddress {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.masked())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_and_normalises() {
        let e = EmailAddress::parse("  Jane.Doe+news@Example.COM ").unwrap();
        assert_eq!(e.expose(), "jane.doe+news@example.com");
    }

    #[test]
    fn accepts_internationalised_domains() {
        assert!(EmailAddress::parse("alex@exemple-québec.test").is_ok());
    }

    #[test]
    fn rejects_bad_input() {
        assert_eq!(EmailAddress::parse("   "), Err(EmailError::Empty));
        assert_eq!(
            EmailAddress::parse("no-at.example.com"),
            Err(EmailError::MissingOrExtraAt)
        );
        assert_eq!(
            EmailAddress::parse("a@b@example.com"),
            Err(EmailError::MissingOrExtraAt)
        );
        assert_eq!(
            EmailAddress::parse("@example.com"),
            Err(EmailError::InvalidLocalPart)
        );
        assert_eq!(
            EmailAddress::parse("user@localhost"),
            Err(EmailError::InvalidDomain)
        );
        assert_eq!(
            EmailAddress::parse("user@-bad.example"),
            Err(EmailError::InvalidDomain)
        );
        assert_eq!(
            EmailAddress::parse("user@exa mple.com"),
            Err(EmailError::InvalidCharacters)
        );
        let long = format!("{}@example.com", "a".repeat(250));
        assert_eq!(EmailAddress::parse(&long), Err(EmailError::TooLong));
    }

    #[test]
    fn never_prints_raw_address() {
        let e = EmailAddress::parse("jane@example.com").unwrap();
        assert_eq!(format!("{e:?}"), "EmailAddress(<redacted>)");
        assert_eq!(format!("{e}"), "j•••@e•••.com");
        assert!(!format!("{e} {e:?}").contains("jane"));
    }

    #[test]
    fn serde_round_trip_validates() {
        let e = EmailAddress::parse("jane@example.com").unwrap();
        let json = serde_json::to_string(&e).unwrap();
        assert_eq!(json, "\"jane@example.com\"");
        assert_eq!(serde_json::from_str::<EmailAddress>(&json).unwrap(), e);
        assert!(serde_json::from_str::<EmailAddress>("\"not-an-email\"").is_err());
    }
}
