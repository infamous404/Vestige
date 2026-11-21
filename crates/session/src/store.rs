//! Opening the encrypted database and the cache key, the same way for the app and the CLI.
//! Never panics: problems are reported as a [`StorageProblem`].

use std::path::Path;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use vestige_ipc::StorageProblem;
use vestige_providers::cache::CacheKeyer;
use vestige_storage::secrets::{SecretName, SecretStore, load_or_create_key32};
use vestige_storage::{Database, StorageError};

/// The open database, or why it is unavailable.
#[derive(Debug)]
pub struct Storage {
    pub db: Option<Database>,
    pub problem: Option<StorageProblem>,
    pub cipher_version: Option<String>,
}

pub type SharedStorage = Arc<Mutex<Storage>>;

pub fn lock(storage: &SharedStorage) -> MutexGuard<'_, Storage> {
    storage.lock().unwrap_or_else(PoisonError::into_inner)
}

#[must_use]
pub fn problem_of(err: &StorageError) -> StorageProblem {
    match err {
        StorageError::KeyMissing => StorageProblem::KeyMissing,
        StorageError::WrongKey => StorageProblem::WrongKey,
        StorageError::Secret(_) => StorageProblem::Keychain,
        StorageError::TooNew => StorageProblem::TooNew,
        StorageError::InUse => StorageProblem::InUse,
        StorageError::Sql(_) | StorageError::Io(_) => StorageProblem::Other,
    }
}

/// Opens the encrypted database in `dir`, converts results saved by earlier versions and
/// applies the retention rules.
pub fn open_storage(dir: &Path, secrets: Option<&dyn SecretStore>) -> Storage {
    let opened = secrets
        .ok_or_else(|| {
            StorageError::Secret(vestige_storage::secrets::SecretError::Keychain(
                "unavailable".into(),
            ))
        })
        .and_then(|keychain| Database::open_in_dir(dir, keychain))
        .and_then(|db| db.cipher_version().map(|version| (db, version)));
    match opened {
        Ok((db, version)) => {
            tracing::info!(cipher = %version, "encrypted database ready");
            // Results saved by earlier versions become history entries; then retention.
            crate::results::convert_legacy(&db);
            crate::results::apply_retention(
                &db,
                u64::try_from(crate::clock::now_unix()).unwrap_or(0),
            );
            Storage {
                db: Some(db),
                problem: None,
                cipher_version: Some(version),
            }
        }
        Err(err) => {
            tracing::error!(error = %err, "local storage unavailable");
            Storage {
                db: None,
                problem: Some(problem_of(&err)),
                cipher_version: None,
            }
        }
    }
}

/// The cache key secret from the keychain, so cached results survive restarts.
pub fn cache_keyer(secrets: Option<&dyn SecretStore>) -> Option<CacheKeyer> {
    let persisted = secrets
        .ok_or_else(|| vestige_storage::secrets::SecretError::Keychain("unavailable".into()))
        .and_then(|keychain| load_or_create_key32(keychain, SecretName::CacheHmacKey));
    match persisted {
        Ok(secret) => Some(CacheKeyer::new(secret)),
        Err(err) => {
            tracing::warn!(error = %err, "cache key not persisted; cache lasts this session only");
            // Never a fixed key: without a random one, lookups are refused.
            CacheKeyer::random()
                .inspect_err(|err| tracing::error!(error = %err, "no cache key: lookups disabled"))
                .ok()
        }
    }
}
