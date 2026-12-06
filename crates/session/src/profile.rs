//! The user's own profile (email addresses and usernames, capped), consent and settings. Errors
//! are codes ([`IpcError`]) that the app and the CLI translate; nothing personal is logged.

use vestige_core::EmailAddress;
use vestige_core::scan::EmailKey;
use vestige_ipc::{
    CONSENT_VERSION, IpcError, MAX_PROFILE_EMAILS, MAX_PROFILE_PHONES, MAX_PROFILE_USERNAMES,
    PhoneResult, Profile, ProfileEmail, ProfilePhone, USERNAME_NOTICE_VERSION, normalize_username,
};
use vestige_providers::cache::{CacheKeyer, RefKind};
use vestige_storage::{Database, SettingKey};

use crate::clock::{now_unix, today_utc};

/// Logs a storage error (no personal data in it) and maps it to a code.
pub fn storage_err(err: vestige_storage::StorageError) -> IpcError {
    tracing::error!(error = %err, "storage operation failed");
    IpcError::Storage
}

pub fn save(db: &Database, key: SettingKey, value: &str) -> Result<(), IpcError> {
    db.set_setting(key, value).map_err(storage_err)
}

/// A setting, or `None` if it is not set or cannot be read.
pub fn read(db: &Database, key: SettingKey) -> Option<String> {
    db.setting(key).unwrap_or_else(|err| {
        tracing::error!(error = %err, setting = key.as_str(), "could not read setting");
        None
    })
}

pub fn flag(db: &Database, key: SettingKey) -> bool {
    read(db, key).as_deref() == Some("true")
}

fn version_at_least(db: &Database, key: SettingKey, version: u32) -> bool {
    read(db, key)
        .and_then(|v| v.parse::<u32>().ok())
        .is_some_and(|v| v >= version)
}

/// The current version of the ethical-use disclaimer was accepted (same check everywhere).
pub fn consent_current(db: &Database) -> bool {
    version_at_least(db, SettingKey::ConsentVersion, CONSENT_VERSION)
}

/// Records that the user accepted the current disclaimer ("this is my own data").
pub fn accept_consent(db: &Database) -> Result<(), IpcError> {
    save(db, SettingKey::ConsentVersion, &CONSENT_VERSION.to_string())?;
    save(db, SettingKey::ConsentDate, &today_utc())
}

/// The username-check notice ("each site will see a request") was confirmed.
pub fn notice_accepted(db: &Database) -> bool {
    version_at_least(db, SettingKey::UsernameNotice, USERNAME_NOTICE_VERSION)
}

pub fn accept_notice(db: &Database) -> Result<(), IpcError> {
    save(
        db,
        SettingKey::UsernameNotice,
        &USERNAME_NOTICE_VERSION.to_string(),
    )
}

/// Valid addresses among the stored ones.
pub fn parse_emails(stored: &[String]) -> Vec<EmailAddress> {
    stored
        .iter()
        .filter_map(|e| EmailAddress::parse(e).ok())
        .collect()
}

/// Opaque references of the profile's current emails, to match saved results.
pub fn email_keys(keyer: &CacheKeyer, emails: &[EmailAddress]) -> Vec<EmailKey> {
    emails
        .iter()
        .map(|e| EmailKey {
            masked: e.masked(),
            email_ref: keyer.subject_ref(RefKind::Email, e.expose()),
        })
        .collect()
}

/// Opaque references of the profile's current usernames.
pub fn user_refs(keyer: &CacheKeyer, usernames: &[String]) -> Vec<String> {
    usernames
        .iter()
        .map(|u| keyer.subject_ref(RefKind::Username, u))
        .collect()
}

/// The profile's full addresses by result reference, for an export with full details only.
pub fn full_emails(db: &Database, keyer: &CacheKeyer) -> Result<Vec<(String, String)>, IpcError> {
    Ok(parse_emails(&db.emails().map_err(storage_err)?)
        .iter()
        .map(|e| {
            (
                keyer.subject_ref(RefKind::Email, e.expose()),
                e.expose().to_owned(),
            )
        })
        .collect())
}

/// The profile as a window or a terminal may see it: email addresses masked, named by row id.
pub fn profile(db: &Database) -> Result<Profile, IpcError> {
    let emails = db
        .email_entries()
        .map_err(storage_err)?
        .into_iter()
        .filter_map(|(id, email)| {
            let masked = EmailAddress::parse(&email).ok()?.masked();
            Some(ProfileEmail { id, masked })
        })
        .collect();
    let phones = db
        .phone_entries()
        .map_err(storage_err)?
        .into_iter()
        .filter_map(|(id, e164, _)| {
            Some(ProfilePhone {
                id,
                masked: vestige_phone::masked(&e164)?,
            })
        })
        .collect();
    Ok(Profile {
        emails,
        usernames: db.usernames().map_err(storage_err)?,
        phones,
    })
}

/// Adds a phone number to the profile (at most [`MAX_PROFILE_PHONES`]). Stored as E.164 only.
pub fn add_phone(db: &Database, raw: &str) -> Result<Profile, IpcError> {
    let parsed = vestige_phone::parse(raw).map_err(|_| IpcError::InvalidPhone)?;
    tracing::debug!("add_phone");
    let stored = db.phone_entries().map_err(storage_err)?;
    if stored.iter().any(|(_, p, _)| *p == parsed.e164) {
        return Err(IpcError::AlreadyAdded);
    }
    if stored.len() >= MAX_PROFILE_PHONES {
        return Err(IpcError::ProfileFull);
    }
    if !db
        .add_phone(&parsed.e164, parsed.read_as_plus_one, now_unix())
        .map_err(storage_err)?
    {
        return Err(IpcError::AlreadyAdded);
    }
    profile(db)
}

pub fn remove_phone(db: &Database, id: i64) -> Result<Profile, IpcError> {
    tracing::debug!("remove_phone");
    db.remove_phone_by_id(id).map_err(storage_err)?;
    // With no number left, the phone steps of the plan have nothing to protect.
    if db.phone_entries().map_err(storage_err)?.is_empty() {
        save(db, SettingKey::PlanPhoneSteps, "")?;
    }
    profile(db)
}

/// The facts of every saved number, worked out offline (nothing is sent or saved).
pub fn phone_results(db: &Database) -> Result<Vec<PhoneResult>, IpcError> {
    Ok(db
        .phone_entries()
        .map_err(storage_err)?
        .into_iter()
        .filter_map(|(id, e164, plus_one)| {
            Some(PhoneResult {
                id,
                facts: vestige_phone::facts(&e164, plus_one)?,
            })
        })
        .collect())
}

/// The full formats of one saved number (only after "Show the full number").
pub fn phone_formats(
    db: &Database,
    id: i64,
) -> Result<vestige_core::phone::PhoneFormats, IpcError> {
    db.phone_entries()
        .map_err(storage_err)?
        .into_iter()
        .find(|(i, _, _)| *i == id)
        .and_then(|(_, e164, _)| vestige_phone::formats(&e164))
        .ok_or(IpcError::Internal)
}

/// Adds an address to the profile (at most [`MAX_PROFILE_EMAILS`]).
pub fn add_email(db: &Database, raw: &str) -> Result<Profile, IpcError> {
    let email = EmailAddress::parse(raw).map_err(|_| IpcError::InvalidEmail)?;
    tracing::debug!(email = %email, "add_email");
    let stored = db.emails().map_err(storage_err)?;
    if stored.iter().any(|e| e == email.expose()) {
        return Err(IpcError::AlreadyAdded);
    }
    if stored.len() >= MAX_PROFILE_EMAILS {
        return Err(IpcError::ProfileFull);
    }
    if !db
        .add_email(email.expose(), now_unix())
        .map_err(storage_err)?
    {
        return Err(IpcError::AlreadyAdded);
    }
    profile(db)
}

/// Adds a username to the profile (at most [`MAX_PROFILE_USERNAMES`]).
pub fn add_username(db: &Database, raw: &str) -> Result<Profile, IpcError> {
    let username = normalize_username(raw).ok_or(IpcError::InvalidUsername)?;
    tracing::debug!("add_username");
    let stored = db.usernames().map_err(storage_err)?;
    if stored.contains(&username) {
        return Err(IpcError::AlreadyAdded);
    }
    if stored.len() >= MAX_PROFILE_USERNAMES {
        return Err(IpcError::ProfileFull);
    }
    if !db
        .add_username(&username, now_unix())
        .map_err(storage_err)?
    {
        return Err(IpcError::AlreadyAdded);
    }
    profile(db)
}

pub fn remove_username(db: &Database, raw: &str) -> Result<Profile, IpcError> {
    let username = normalize_username(raw).ok_or(IpcError::InvalidUsername)?;
    tracing::debug!("remove_username");
    db.remove_username(&username).map_err(storage_err)?;
    profile(db)
}
