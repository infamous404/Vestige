//! Provider cache stored in the encrypted database, so saved results survive restarts and can
//! stand in when a provider is down, rate limited, or offline mode is on.
//!
//! Keys are opaque HMAC digests (never raw emails); values are breach lists.

use std::time::{Duration, SystemTime, UNIX_EPOCH};

use async_trait::async_trait;
use vestige_core::ProviderId;
use vestige_providers::cache::{Cache, CacheKey, CachedValue};
use vestige_storage::CacheRecord;

use crate::state::{SharedStorage, lock};

#[derive(Clone)]
pub(crate) struct DbCache {
    storage: SharedStorage,
}

impl DbCache {
    pub(crate) fn new(storage: SharedStorage) -> Self {
        Self { storage }
    }

    fn read(&self, key: &CacheKey, include_expired: bool) -> Option<CachedValue> {
        let storage = lock(&self.storage);
        let record = storage
            .db
            .as_ref()?
            .cache_get(key.as_str())
            .ok()
            .flatten()?;
        let now = unix(SystemTime::now());
        // Retention: a lookup fetched more than 30 days ago is never used, even as a fallback.
        let cutoff = vestige_core::history::lookup_cutoff(u64::try_from(now).unwrap_or(0));
        if record.stored_at < i64::try_from(cutoff).unwrap_or(i64::MAX) {
            return None;
        }
        if !include_expired && record.expires_at <= now {
            return None;
        }
        Some(CachedValue {
            json: record.value_json,
            provider: ProviderId::from_string(record.provider),
            stored_at: UNIX_EPOCH
                + Duration::from_secs(u64::try_from(record.stored_at).unwrap_or(0)),
        })
    }
}

impl std::fmt::Debug for DbCache {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("DbCache")
    }
}

fn unix(time: SystemTime) -> i64 {
    time.duration_since(UNIX_EPOCH)
        .map(|d| i64::try_from(d.as_secs()).unwrap_or(i64::MAX))
        .unwrap_or(0)
}

#[async_trait]
impl Cache for DbCache {
    async fn get(&self, key: &CacheKey) -> Option<CachedValue> {
        self.read(key, false)
    }

    async fn get_any(&self, key: &CacheKey) -> Option<CachedValue> {
        self.read(key, true)
    }

    async fn put(&self, key: CacheKey, value: CachedValue, ttl: Duration) {
        let stored_at = unix(value.stored_at);
        let record = CacheRecord {
            key: key.as_str().to_owned(),
            provider: value.provider.as_str().to_owned(),
            value_json: value.json,
            stored_at,
            expires_at: stored_at.saturating_add(i64::try_from(ttl.as_secs()).unwrap_or(i64::MAX)),
        };
        let storage = lock(&self.storage);
        if let Some(db) = storage.db.as_ref()
            && let Err(err) = db.cache_put(&record)
        {
            tracing::warn!(error = %err, "could not save a provider result");
        }
    }

    async fn remove(&self, key: &CacheKey) {
        let storage = lock(&self.storage);
        if let Some(db) = storage.db.as_ref() {
            let _ = db.cache_remove(key.as_str());
        }
    }

    async fn clear(&self) {
        let storage = lock(&self.storage);
        if let Some(db) = storage.db.as_ref() {
            let _ = db.cache_clear();
        }
    }
}
