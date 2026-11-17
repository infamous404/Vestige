//! Provider traits, one per capability.

use std::fmt;

use async_trait::async_trait;
use secrecy::SecretString;
use vestige_core::{Breach, EmailAddress, PasswordExposure, ProviderId};

use crate::ProviderError;

/// Static description of a provider, shown in Settings and used for attribution.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProviderInfo {
    pub id: ProviderId,
    /// Display name, e.g. "XposedOrNot". Shown as attribution next to its results.
    pub name: &'static str,
    pub homepage: &'static str,
    /// The user must supply their own API key for this provider.
    pub requires_api_key: bool,
}

/// Finds the breaches an email address appears in.
#[async_trait]
pub trait EmailBreachProvider: Send + Sync + fmt::Debug {
    fn info(&self) -> &ProviderInfo;

    /// Returns every known breach for `email`; an empty list means "not found".
    async fn breaches_for_email(&self, email: &EmailAddress) -> Result<Vec<Breach>, ProviderError>;
}

/// Checks whether a password appears in breach corpora, using k-anonymity.
///
/// Implementations must never send the password, or a full hash of it, over the network.
#[async_trait]
pub trait PasswordProvider: Send + Sync + fmt::Debug {
    fn info(&self) -> &ProviderInfo;

    async fn check_password(
        &self,
        password: &SecretString,
    ) -> Result<PasswordExposure, ProviderError>;
}
