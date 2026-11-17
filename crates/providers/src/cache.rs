//! Result cache.
//!
//! Keys are HMAC-SHA256 digests of `(namespace, subject)` under a per-install secret, so a cache
//! (in memory now, in the encrypted database later) never holds a raw email as a key.
//! Values hold provider results only (breach lists), never the query itself.
//! Password checks are deliberately **not** cached.

use std::collections::HashMap;
use std::fmt;
use std::sync::{Mutex, PoisonError};
use std::time::{Duration, SystemTime};

use async_trait::async_trait;
use hmac::{Hmac, KeyInit, Mac};
use sha2::Sha256;
use vestige_core::ProviderId;
use zeroize::Zeroizing;

use crate::ProviderError;

/// Opaque cache key (hex digest). Safe to store and log.
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct CacheKey(String);

impl CacheKey {
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for CacheKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "CacheKey({}…)", &self.0[..12.min(self.0.len())])
    }
}

/// Derives cache keys from a per-install secret.
pub struct CacheKeyer {
    secret: Zeroizing<[u8; 32]>,
}

impl CacheKeyer {
    /// Uses a persisted secret: in the app, `vestige_storage::secrets::load_or_create_key32`
    /// with `SecretName::CacheHmacKey` (kept in the Windows Credential Manager).
    #[must_use]
    pub fn new(secret: Zeroizing<[u8; 32]>) -> Self {
        Self { secret }
    }

    /// Generates a fresh random secret from the OS.
    pub fn random() -> Result<Self, ProviderError> {
        let mut secret = Zeroizing::new([0u8; 32]);
        getrandom::fill(secret.as_mut())
            .map_err(|_| ProviderError::InvalidInput("OS random number generator unavailable"))?;
        Ok(Self { secret })
    }

    #[must_use]
    pub fn key(&self, namespace: &str, subject: &str) -> CacheKey {
        // HMAC accepts keys of any length, so this cannot fail for a 32-byte key.
        let mut mac = <Hmac<Sha256> as KeyInit>::new_from_slice(self.secret.as_ref())
            .unwrap_or_else(|_| unreachable!("HMAC accepts any key length"));
        mac.update(namespace.as_bytes());
        mac.update(&[0]);
        mac.update(subject.as_bytes());
        CacheKey(hex::encode(mac.finalize().into_bytes()))
    }

    /// Opaque, stable reference to an email address or username, stored with results so they
    /// can be matched to the current profile. Keyed, so it cannot be reversed or recomputed
    /// without the secret; 128 bits are plenty to tell the user's own entries apart.
    #[must_use]
    pub fn subject_ref(&self, kind: RefKind, subject: &str) -> String {
        let namespace = match kind {
            RefKind::Email => "ref:email",
            RefKind::Username => "ref:username",
        };
        let mut key = self.key(namespace, subject).0;
        key.truncate(32);
        key
    }
}

/// What a [`CacheKeyer::subject_ref`] refers to (separate namespaces).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RefKind {
    Email,
    Username,
}

impl fmt::Debug for CacheKeyer {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CacheKeyer(<secret>)")
    }
}

/// A cached provider result (serialized as JSON).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CachedValue {
    pub json: String,
    pub provider: ProviderId,
    pub stored_at: SystemTime,
}

#[async_trait]
pub trait Cache: Send + Sync + fmt::Debug {
    /// Returns the value if present and not expired.
    async fn get(&self, key: &CacheKey) -> Option<CachedValue>;
    /// Returns the value even if it has expired: the fallback when the provider is down, rate
    /// limited, or offline mode is on. Callers must show its age.
    async fn get_any(&self, key: &CacheKey) -> Option<CachedValue>;
    async fn put(&self, key: CacheKey, value: CachedValue, ttl: Duration);
    async fn remove(&self, key: &CacheKey);
    async fn clear(&self);
}

/// In-memory cache, lost on exit. The encrypted, persistent one comes with the storage crate.
#[derive(Debug, Default)]
pub struct MemoryCache {
    entries: Mutex<HashMap<CacheKey, (CachedValue, SystemTime)>>,
}

impl MemoryCache {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }
}

#[async_trait]
impl Cache for MemoryCache {
    async fn get(&self, key: &CacheKey) -> Option<CachedValue> {
        let entries = self.entries.lock().unwrap_or_else(PoisonError::into_inner);
        match entries.get(key) {
            Some((value, expires)) if SystemTime::now() < *expires => Some(value.clone()),
            _ => None,
        }
    }

    async fn get_any(&self, key: &CacheKey) -> Option<CachedValue> {
        self.entries
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .get(key)
            .map(|(value, _)| value.clone())
    }

    async fn put(&self, key: CacheKey, value: CachedValue, ttl: Duration) {
        let expires = SystemTime::now() + ttl;
        self.entries
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .insert(key, (value, expires));
    }

    async fn remove(&self, key: &CacheKey) {
        self.entries
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .remove(key);
    }

    async fn clear(&self) {
        self.entries
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_are_deterministic_and_secret_dependent() {
        let a = CacheKeyer::new(Zeroizing::new([1; 32]));
        let b = CacheKeyer::new(Zeroizing::new([2; 32]));
        assert_eq!(
            a.key("ns", "jane@example.com"),
            a.key("ns", "jane@example.com")
        );
        assert_ne!(
            a.key("ns", "jane@example.com"),
            b.key("ns", "jane@example.com")
        );
        assert_ne!(a.key("ns1", "x"), a.key("ns2", "x"));
        // Namespace/subject boundary is unambiguous.
        assert_ne!(a.key("ab", "c"), a.key("a", "bc"));
    }

    #[test]
    fn keys_do_not_contain_subject() {
        let k = CacheKeyer::random().unwrap().key("ns", "jane@example.com");
        assert_eq!(k.as_str().len(), 64);
        assert!(!k.as_str().contains("jane"));
        assert!(!format!("{k:?}").contains("jane"));
    }

    #[tokio::test]
    async fn memory_cache_expires_entries() {
        let cache = MemoryCache::new();
        let keyer = CacheKeyer::new(Zeroizing::new([7; 32]));
        let value = CachedValue {
            json: "[]".into(),
            provider: ProviderId::XPOSEDORNOT,
            stored_at: SystemTime::now(),
        };
        cache
            .put(
                keyer.key("ns", "live"),
                value.clone(),
                Duration::from_secs(60),
            )
            .await;
        cache
            .put(keyer.key("ns", "dead"), value.clone(), Duration::ZERO)
            .await;
        assert_eq!(cache.get(&keyer.key("ns", "live")).await, Some(value));
        assert_eq!(cache.get(&keyer.key("ns", "dead")).await, None);
        cache.clear().await;
        assert_eq!(cache.get(&keyer.key("ns", "live")).await, None);
    }
}
