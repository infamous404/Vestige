//! Secrets kept in the OS keychain, never on disk in plain text.
//!
//! On Windows this is the Credential Manager (entries named `<secret>.Vestige`, visible under
//! "Windows Credentials"). On Linux it is the desktop's Secret Service (GNOME Keyring, KWallet),
//! reached over D-Bus through an encrypted session; if no keyring service is running, opening
//! the keychain fails and Vestige refuses to open its data (never a plain-text key file, never a
//! fallback). Other platforms return [`SecretError::Unsupported`] until their store is added.

use std::collections::HashMap;
use std::fmt;
use std::sync::{Arc, Mutex, PoisonError};

use zeroize::Zeroizing;

/// Keychain "service" name for production entries.
pub const SERVICE: &str = "Vestige";

/// Every secret Vestige stores. "Delete all my data" removes all of them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SecretName {
    /// HMAC-SHA256 key for provider cache keys. Losing it only invalidates the cache.
    CacheHmacKey,
    /// SQLCipher key for the local database. Losing it makes the database unreadable, so it is
    /// never replaced silently.
    DatabaseKey,
}

impl SecretName {
    pub const ALL: [Self; 2] = [Self::CacheHmacKey, Self::DatabaseKey];

    /// Stable keychain entry name. Never change an existing value.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::CacheHmacKey => "cache-hmac-key",
            Self::DatabaseKey => "database-key",
        }
    }

    /// Whether a missing or malformed value may be silently replaced with a fresh one.
    /// True only for secrets whose loss is harmless (e.g. a cache key).
    #[must_use]
    fn replaceable(self) -> bool {
        match self {
            Self::CacheHmacKey => true,
            Self::DatabaseKey => false,
        }
    }
}

#[derive(Debug, thiserror::Error)]
pub enum SecretError {
    #[error("the OS keychain is not supported on this platform yet")]
    Unsupported,
    #[error("the OS keychain could not be used: {0}")]
    Keychain(String),
    #[error("the stored secret has an unexpected format")]
    Corrupt,
    #[error("the OS random number generator is unavailable")]
    Random,
}

/// Minimal secret storage interface, so tests never touch the real keychain.
pub trait SecretStore: Send + Sync + fmt::Debug {
    fn get(&self, name: SecretName) -> Result<Option<Zeroizing<Vec<u8>>>, SecretError>;
    fn set(&self, name: SecretName, value: &[u8]) -> Result<(), SecretError>;
    /// Deleting a secret that does not exist is not an error.
    fn delete(&self, name: SecretName) -> Result<(), SecretError>;
}

/// Loads a 32-byte key, creating and storing a random one if absent.
///
/// A malformed value is replaced only for [replaceable](SecretName) secrets; otherwise
/// [`SecretError::Corrupt`] is returned so no data is silently orphaned.
pub fn load_or_create_key32(
    store: &dyn SecretStore,
    name: SecretName,
) -> Result<Zeroizing<[u8; 32]>, SecretError> {
    match store.get(name)? {
        Some(bytes) if bytes.len() == 32 => {
            let mut key = Zeroizing::new([0u8; 32]);
            key.copy_from_slice(&bytes);
            Ok(key)
        }
        Some(_) if !name.replaceable() => Err(SecretError::Corrupt),
        _ => {
            let mut key = Zeroizing::new([0u8; 32]);
            getrandom::fill(key.as_mut()).map_err(|_| SecretError::Random)?;
            store.set(name, key.as_ref())?;
            Ok(key)
        }
    }
}

/// Removes every Vestige secret from `store`.
pub fn delete_all(store: &dyn SecretStore) -> Result<(), SecretError> {
    for name in SecretName::ALL {
        store.delete(name)?;
    }
    Ok(())
}

/// The platform keychain.
pub struct OsKeychain {
    store: Arc<keyring_core::CredentialStore>,
    service: String,
}

impl OsKeychain {
    /// Production keychain (service [`SERVICE`]).
    pub fn new() -> Result<Self, SecretError> {
        Self::with_service(SERVICE)
    }

    /// Keychain under a custom service name, so tests never touch production entries.
    pub fn with_service(service: &str) -> Result<Self, SecretError> {
        Ok(Self {
            store: platform_store()?,
            service: service.to_owned(),
        })
    }

    fn entry(&self, name: SecretName) -> Result<keyring_core::Entry, SecretError> {
        self.store
            .build(&self.service, name.as_str(), None)
            .map_err(keychain_error)
    }
}

#[cfg(windows)]
fn platform_store() -> Result<Arc<keyring_core::CredentialStore>, SecretError> {
    let store: Arc<keyring_core::CredentialStore> =
        windows_native_keyring_store::Store::new().map_err(keychain_error)?;
    Ok(store)
}

/// Connects to the Secret Service (encrypted session). Fails, with no fallback, when no keyring
/// service is running in the user's session.
#[cfg(target_os = "linux")]
fn platform_store() -> Result<Arc<keyring_core::CredentialStore>, SecretError> {
    let store: Arc<keyring_core::CredentialStore> =
        dbus_secret_service_keyring_store::Store::new().map_err(keychain_error)?;
    Ok(store)
}

#[cfg(not(any(windows, target_os = "linux")))]
fn platform_store() -> Result<Arc<keyring_core::CredentialStore>, SecretError> {
    Err(SecretError::Unsupported)
}

/// Keychain errors never include secret bytes (some variants carry them; we drop those).
fn keychain_error(err: keyring_core::Error) -> SecretError {
    use keyring_core::Error as E;
    match err {
        E::BadEncoding(_) | E::BadDataFormat(..) => SecretError::Corrupt,
        E::PlatformFailure(e) | E::NoStorageAccess(e) => SecretError::Keychain(e.to_string()),
        other => SecretError::Keychain(format!("{other:?}").chars().take(200).collect()),
    }
}

impl SecretStore for OsKeychain {
    fn get(&self, name: SecretName) -> Result<Option<Zeroizing<Vec<u8>>>, SecretError> {
        match self.entry(name)?.get_secret() {
            Ok(bytes) => Ok(Some(Zeroizing::new(bytes))),
            Err(keyring_core::Error::NoEntry) => Ok(None),
            Err(e) => Err(keychain_error(e)),
        }
    }

    fn set(&self, name: SecretName, value: &[u8]) -> Result<(), SecretError> {
        self.entry(name)?.set_secret(value).map_err(keychain_error)
    }

    fn delete(&self, name: SecretName) -> Result<(), SecretError> {
        match self.entry(name)?.delete_credential() {
            Ok(()) | Err(keyring_core::Error::NoEntry) => Ok(()),
            Err(e) => Err(keychain_error(e)),
        }
    }
}

impl fmt::Debug for OsKeychain {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("OsKeychain")
            .field("service", &self.service)
            .finish_non_exhaustive()
    }
}

/// In-memory store for tests and demo mode.
#[derive(Default)]
pub struct MemorySecretStore {
    values: Mutex<HashMap<SecretName, Zeroizing<Vec<u8>>>>,
}

impl MemorySecretStore {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }
}

impl SecretStore for MemorySecretStore {
    fn get(&self, name: SecretName) -> Result<Option<Zeroizing<Vec<u8>>>, SecretError> {
        Ok(self
            .values
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .get(&name)
            .cloned())
    }

    fn set(&self, name: SecretName, value: &[u8]) -> Result<(), SecretError> {
        self.values
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .insert(name, Zeroizing::new(value.to_vec()));
        Ok(())
    }

    fn delete(&self, name: SecretName) -> Result<(), SecretError> {
        self.values
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .remove(&name);
        Ok(())
    }
}

impl fmt::Debug for MemorySecretStore {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("MemorySecretStore(<secrets>)")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn creates_once_then_reuses() {
        let store = MemorySecretStore::new();
        let first = load_or_create_key32(&store, SecretName::CacheHmacKey).unwrap();
        let second = load_or_create_key32(&store, SecretName::CacheHmacKey).unwrap();
        assert_eq!(*first, *second);
        assert_ne!(*first, [0u8; 32]);
    }

    #[test]
    fn replaces_malformed_replaceable_secret() {
        let store = MemorySecretStore::new();
        store.set(SecretName::CacheHmacKey, b"too short").unwrap();
        let key = load_or_create_key32(&store, SecretName::CacheHmacKey).unwrap();
        assert_eq!(
            store
                .get(SecretName::CacheHmacKey)
                .unwrap()
                .unwrap()
                .as_slice(),
            key.as_ref()
        );
    }

    #[test]
    fn delete_all_removes_everything() {
        let store = MemorySecretStore::new();
        load_or_create_key32(&store, SecretName::CacheHmacKey).unwrap();
        delete_all(&store).unwrap();
        assert!(store.get(SecretName::CacheHmacKey).unwrap().is_none());
        delete_all(&store).unwrap(); // idempotent
    }

    #[test]
    fn debug_never_shows_secrets() {
        let store = MemorySecretStore::new();
        store
            .set(SecretName::CacheHmacKey, b"super-secret-bytes")
            .unwrap();
        assert!(!format!("{store:?}").contains("super"));
    }

    /// Writes, reads and deletes a test entry in the real OS keychain (Windows Credential
    /// Manager, or the Secret Service on Linux) under the `Vestige-test` service. Ignored by
    /// default so CI never touches a keychain: `cargo test -p vestige-storage -- --ignored`.
    #[test]
    #[ignore = "touches the real OS keychain"]
    fn os_keychain_round_trip() {
        let keychain = OsKeychain::with_service("Vestige-test").unwrap();
        keychain.delete(SecretName::CacheHmacKey).unwrap();
        let key = load_or_create_key32(&keychain, SecretName::CacheHmacKey).unwrap();
        let again = load_or_create_key32(&keychain, SecretName::CacheHmacKey).unwrap();
        assert_eq!(*key, *again, "key persisted in the keychain");
        delete_all(&keychain).unwrap();
        assert!(keychain.get(SecretName::CacheHmacKey).unwrap().is_none());
    }
}
