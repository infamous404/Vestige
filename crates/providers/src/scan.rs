//! One scan: every email address through the breach service, the optional password check, then
//! scoring and the summary rules. Shared by the app and (later) the CLI.
//!
//! The scan result only ever contains masked email addresses.

use std::time::{SystemTime, UNIX_EPOCH};

use secrecy::{ExposeSecret, SecretString};
use vestige_core::scan::{BreachCheck, EmailOutcome, LookupProblem, PasswordOutcome};
use vestige_core::{Breach, EmailAddress};

use crate::ProviderError;
use crate::http::OfflineSwitch;
use crate::service::EmailBreachService;
use crate::traits::PasswordProvider;

/// Seconds since the Unix epoch (0 if the clock is before 1970).
#[must_use]
pub fn unix_seconds(time: SystemTime) -> u64 {
    time.duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

/// Everything a breach check needs.
#[derive(Debug, Clone, Copy)]
pub struct ScanRequest<'a> {
    pub emails: &'a [EmailAddress],
    /// Optional password to check with k-anonymity. Never stored, never logged.
    pub password: Option<&'a SecretString>,
    pub now: SystemTime,
}

/// Runs the breach check ("Check my exposure"). Provider trouble never fails it: each outcome says what
/// happened. Combine the result with the latest username check using
/// [`vestige_core::scan::ScanResult::build`].
pub async fn run_breach_check(
    breaches: &EmailBreachService,
    passwords: &dyn PasswordProvider,
    offline: &OfflineSwitch,
    request: ScanRequest<'_>,
) -> BreachCheck {
    let mut outcomes = Vec::with_capacity(request.emails.len());
    let mut found: Vec<Breach> = Vec::new();

    for email in request.emails {
        let lookup = match breaches.scan_lookup(email).await {
            Ok(lookup) => lookup,
            Err(err) => {
                tracing::warn!(email = %email, error = %err, "lookup refused");
                crate::service::ScanLookup {
                    breaches: None,
                    provider: None,
                    fetched_at: None,
                    from_cache: false,
                    problem: Some(LookupProblem::Unavailable),
                }
            }
        };
        let count = lookup.breaches.as_ref().map_or(0, Vec::len);
        outcomes.push(EmailOutcome {
            masked: email.masked(),
            email_ref: breaches.email_ref(email),
            provider: lookup.provider,
            breach_count: u32::try_from(count).unwrap_or(u32::MAX),
            fetched_at: lookup.fetched_at.map(unix_seconds),
            from_cache: lookup.from_cache,
            problem: lookup.problem,
        });
        found.extend(lookup.breaches.unwrap_or_default());
    }

    let password = match request.password {
        Some(secret) if !secret.expose_secret().is_empty() => {
            Some(check_password(passwords, offline, secret).await)
        }
        _ => None,
    };

    tracing::info!(
        emails = outcomes.len(),
        breaches = found.len(),
        password_checked = password.is_some(),
        degraded = outcomes.iter().any(|o| o.problem.is_some()),
        "breach check finished"
    );
    BreachCheck {
        checked_at: unix_seconds(request.now),
        emails: outcomes,
        password,
        breaches: found,
    }
}

/// The breach check without the addresses the user removed since: their outcomes go, and the
/// breach list is rebuilt from the saved lookups of the addresses that remain (breaches are
/// merged across addresses, so they cannot simply be filtered). No network call. The check date
/// and the password result are kept. Call [`EmailBreachService::forget`] for the removed
/// addresses first.
pub async fn breach_check_without_removed(
    breaches: &EmailBreachService,
    previous: BreachCheck,
    remaining: &[EmailAddress],
) -> BreachCheck {
    let mut outcomes = Vec::new();
    let mut found: Vec<Breach> = Vec::new();
    for email in remaining {
        let email_ref = breaches.email_ref(email);
        let Some(outcome) = previous.emails.iter().find(|o| {
            o.email_ref == email_ref || (o.email_ref.is_empty() && o.masked == email.masked())
        }) else {
            continue; // added after the check: not checked yet
        };
        if outcome.has_result() {
            found.extend(breaches.saved_breaches(email).await.unwrap_or_default());
        }
        outcomes.push(outcome.clone());
    }
    BreachCheck {
        checked_at: previous.checked_at,
        emails: outcomes,
        password: previous.password,
        breaches: found,
    }
}

/// One password through Pwned Passwords (k-anonymity: only the first 5 characters of its SHA-1
/// leave the computer). Used by the full check and by the Password maker's own check.
pub async fn check_password(
    provider: &dyn PasswordProvider,
    offline: &OfflineSwitch,
    password: &SecretString,
) -> PasswordOutcome {
    if offline.is_offline() {
        return PasswordOutcome::NotChecked {
            problem: LookupProblem::Offline,
        };
    }
    let problem = match provider.check_password(password).await {
        Ok(exposure) => {
            return PasswordOutcome::Checked {
                times_seen: exposure.times_seen,
            };
        }
        Err(ProviderError::Offline) => LookupProblem::Offline,
        Err(ProviderError::RateLimited { retry_after }) => LookupProblem::RateLimited {
            retry_after_secs: retry_after.map(|d| d.as_secs()),
        },
        Err(ProviderError::BudgetExhausted { retry_after }) => LookupProblem::RateLimited {
            retry_after_secs: Some(retry_after.as_secs()),
        },
        Err(err) => {
            tracing::warn!(error = %err, "password check failed");
            LookupProblem::Unavailable
        }
    };
    PasswordOutcome::NotChecked { problem }
}
