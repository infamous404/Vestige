//! The exposure check and the username check of the user's own profile, and how their results
//! are combined and saved. The same code runs for the app's buttons and the CLI's commands.

use std::sync::Arc;
use std::time::SystemTime;

use secrecy::SecretString;
use vestige_core::profile::ProfileScan;
use vestige_core::scan::{BreachCheck, EmailKey, ScanResult};
use vestige_core::scoring::ScoringWeights;
use vestige_ipc::{IpcError, Profile};
use vestige_providers::cache::CacheKeyer;
use vestige_providers::http::OfflineSwitch;
use vestige_providers::scan::{
    ScanRequest, breach_check_without_removed, run_breach_check as run_check,
};
use vestige_providers::service::EmailBreachService;
use vestige_providers::traits::{EmailBreachProvider, PasswordProvider};
use vestige_storage::Database;

use crate::cache::DbCache;
use crate::clock::{now_unix, today};
use crate::profile::{parse_emails, profile, storage_err, user_refs};
use crate::results;
use crate::store::{SharedStorage, lock};

/// Runs `f` with the open database, or fails if storage is unavailable.
pub fn with_db<R>(
    storage: &SharedStorage,
    f: impl FnOnce(&Database) -> Result<R, IpcError>,
) -> Result<R, IpcError> {
    let guard = lock(storage);
    let db = guard.db.as_ref().ok_or(IpcError::Storage)?;
    f(db)
}

fn now_u64() -> u64 {
    u64::try_from(now_unix()).unwrap_or(0)
}

/// What an exposure check needs besides the profile.
pub struct BreachCheckInput<'a> {
    /// The breach lookup services, in order (XposedOrNot in v1.0).
    pub providers: Vec<Arc<dyn EmailBreachProvider>>,
    pub passwords: &'a dyn PasswordProvider,
    pub keyer: Arc<CacheKeyer>,
    pub offline: OfflineSwitch,
    /// Checked only if given; only its 5-character SHA-1 prefix leaves the computer.
    pub password: Option<&'a SecretString>,
}

impl std::fmt::Debug for BreachCheckInput<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // Never the password.
        f.debug_struct("BreachCheckInput")
            .field("providers", &self.providers.len())
            .field("password", &self.password.is_some())
            .finish_non_exhaustive()
    }
}

/// "Check my exposure": every email of the profile through the breach services (with the saved
/// lookups as fallback), the optional password through Pwned Passwords (k-anonymity), then
/// scoring and the summary, combined with the latest username check. Saved as the latest
/// result, with one history entry. Requires consent and at least one email.
pub async fn exposure_check(
    storage: &SharedStorage,
    input: BreachCheckInput<'_>,
) -> Result<ScanResult, IpcError> {
    let (stored, usernames, previous) = with_db(storage, |db| {
        if !crate::profile::consent_current(db) {
            return Err(IpcError::ConsentRequired);
        }
        Ok((
            db.emails().map_err(storage_err)?,
            db.usernames().map_err(storage_err)?,
            results::load_latest(db)?,
        ))
    })?;
    let emails = parse_emails(&stored);
    if emails.is_empty() {
        return Err(IpcError::NoEmails);
    }
    tracing::info!(
        emails = emails.len(),
        offline = input.offline.is_offline(),
        "scan started"
    );
    let service = EmailBreachService::new(
        input.providers,
        Arc::new(DbCache::new(storage.clone())),
        input.keyer.clone(),
        input.offline.clone(),
    );
    let check = run_check(
        &service,
        input.passwords,
        &input.offline,
        ScanRequest {
            emails: &emails,
            password: input.password,
            now: SystemTime::now(),
        },
    )
    .await;

    // Keep the latest username check, minus usernames removed since.
    let profiles = previous.and_then(|p| p.profiles_for(&user_refs(&input.keyer, &usernames)));
    let result = ScanResult::build(
        check.checked_at,
        today(),
        Some(check),
        profiles,
        &ScoringWeights::DEFAULT,
    );
    with_db(storage, |db| results::save_new(db, &result, now_u64()))?;
    Ok(result)
}

/// Saves a finished username check, keeping the latest breach check if the profile's email
/// addresses are unchanged (`keys`).
pub fn save_username_check(
    storage: &SharedStorage,
    keys: &[EmailKey],
    scan: ProfileScan,
) -> Result<ScanResult, IpcError> {
    with_db(storage, |db| {
        let breach = results::load_latest(db)?.and_then(|p| p.breach_check_for(keys));
        let result = ScanResult::build(
            scan.checked_at,
            today(),
            breach,
            Some(scan),
            &ScoringWeights::DEFAULT,
        );
        results::save_new(db, &result, now_u64())?;
        Ok(result)
    })
}

/// Drops the username results of usernames that are no longer in the profile, rescoring only
/// when something was dropped.
#[must_use]
pub fn without_removed_usernames(result: ScanResult, current_refs: &[String]) -> ScanResult {
    let profiles = result.profiles_for(current_refs);
    if profiles == result.profiles {
        return result;
    }
    let breach = result.breach_checked_at().map(|checked_at| BreachCheck {
        checked_at,
        emails: result.emails.clone(),
        password: result.password,
        breaches: result.breaches.clone(),
    });
    ScanResult::build(
        result.scanned_at,
        result.as_of,
        breach,
        profiles,
        &ScoringWeights::DEFAULT,
    )
}

/// Puts the profile's own usernames back in full in a result for the window (owner,
/// 2026-12-05: usernames are shown in full, like in the profile). `names` pairs each
/// username's opaque reference with the username. Saved results, exports and the CLI keep
/// the masked form.
#[must_use]
pub fn with_full_usernames(mut result: ScanResult, names: &[(String, String)]) -> ScanResult {
    let full = |r: &str| names.iter().find(|(x, _)| x == r).map(|(_, n)| n.clone());
    if let Some(p) = result.profiles.as_mut() {
        for h in &mut p.hits {
            if let Some(n) = full(&h.user_ref) {
                h.username = n;
            }
        }
        for t in &mut p.usernames {
            if let Some(n) = full(&t.user_ref) {
                t.username = n;
            }
        }
    }
    result
}

/// The latest saved result for the current profile (results of removed usernames left out).
pub fn latest_for_profile(
    db: &Database,
    keyer: Option<&CacheKeyer>,
) -> Result<Option<ScanResult>, IpcError> {
    let Some(result) = results::load_latest(db)? else {
        return Ok(None);
    };
    Ok(Some(match keyer {
        Some(keyer) => {
            let usernames = db.usernames().map_err(storage_err)?;
            without_removed_usernames(result, &user_refs(keyer, &usernames))
        }
        None => result,
    }))
}

/// Removes an address from the profile by its row id, and with it everything Vestige kept about
/// it: its saved lookup is deleted, and the latest result is rebuilt without it (from the saved
/// lookups of the addresses that remain, no network), so its breaches stop showing and scoring.
pub async fn remove_email(
    storage: &SharedStorage,
    keyer: Option<Arc<CacheKeyer>>,
    offline: &OfflineSwitch,
    id: i64,
) -> Result<Profile, IpcError> {
    let found = with_db(storage, |db| db.email_by_id(id).map_err(storage_err))?;
    let Some(email) = found.and_then(|e| vestige_core::EmailAddress::parse(&e).ok()) else {
        // Already gone: nothing to do.
        return with_db(storage, profile);
    };
    tracing::debug!(email = %email, "remove_email");
    let (updated, stored, previous) = with_db(storage, |db| {
        db.remove_email(email.expose()).map_err(storage_err)?;
        Ok((
            profile(db)?,
            db.emails().map_err(storage_err)?,
            results::load_latest(db)?,
        ))
    })?;
    let Some(keyer) = keyer else {
        // No key means nothing was ever cached or scanned in this state.
        return Ok(updated);
    };
    let service = EmailBreachService::new(
        Vec::new(),
        Arc::new(DbCache::new(storage.clone())),
        keyer,
        offline.clone(),
    );
    service.forget(&email).await;

    let Some(previous) = previous else {
        return Ok(updated);
    };
    if let Some(checked_at) = previous.breach_checked_at() {
        let before = BreachCheck {
            checked_at,
            emails: previous.emails.clone(),
            password: previous.password,
            breaches: previous.breaches.clone(),
        };
        let check = breach_check_without_removed(&service, before, &parse_emails(&stored)).await;
        let result = ScanResult::build(
            previous.scanned_at,
            previous.as_of,
            Some(check),
            previous.profiles.clone(),
            &ScoringWeights::DEFAULT,
        );
        with_db(storage, |db| results::replace(db, &result))?;
    }
    Ok(updated)
}

#[cfg(test)]
mod tests {
    use vestige_core::scan::demo_result;

    use super::*;

    #[test]
    fn the_window_gets_the_profile_usernames_in_full() {
        let demo = demo_result();
        let full = with_full_usernames(demo.clone(), &[("demo-user".into(), "sample_user".into())]);
        let p = full.profiles.unwrap();
        assert!(p.hits.iter().all(|h| h.username == "sample_user"));
        assert_eq!(p.usernames[0].username, "sample_user");
        let other = with_full_usernames(demo.clone(), &[("someone-else".into(), "x".into())]);
        assert_eq!(other, demo, "unknown references stay masked");
    }

    #[test]
    fn removed_usernames_stop_showing_and_scoring() {
        let demo = demo_result();
        let same = without_removed_usernames(demo.clone(), &["demo-user".to_owned()]);
        assert_eq!(same, demo, "nothing removed: unchanged");

        let removed = without_removed_usernames(demo.clone(), &["someone-else".to_owned()]);
        assert_eq!(removed.profiles, None);
        assert!(
            removed.report.total < demo.report.total,
            "their points are gone"
        );
        assert_eq!(removed.breaches, demo.breaches, "the breach part stays");
        assert_eq!(removed.as_of, demo.as_of);
    }
}
