//! Email breach lookups with caching and ordered fallback across providers.

use std::sync::Arc;
use std::time::{Duration, SystemTime};

use vestige_core::scan::LookupProblem;
use vestige_core::{Breach, EmailAddress, ProviderId};

use crate::ProviderError;
use crate::cache::{Cache, CacheKeyer, CachedValue};
use crate::http::OfflineSwitch;
use crate::traits::EmailBreachProvider;

/// A result plus where it came from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Lookup<T> {
    pub value: T,
    /// Provider that produced the result (for attribution).
    pub provider: ProviderId,
    pub from_cache: bool,
    pub fetched_at: SystemTime,
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum LookupError {
    #[error("offline mode is on and there is no saved result for this lookup")]
    OfflineNoCache,
    #[error("no provider is configured")]
    NoProviders,
    #[error("every provider failed")]
    AllFailed(Vec<(ProviderId, ProviderError)>),
    #[error(transparent)]
    Provider(ProviderError),
}

/// Looks up an email across providers in order: first success wins, failures fall through.
#[derive(Debug)]
pub struct EmailBreachService {
    providers: Vec<Arc<dyn EmailBreachProvider>>,
    cache: Arc<dyn Cache>,
    keyer: Arc<CacheKeyer>,
    offline: OfflineSwitch,
    ttl: Duration,
}

impl EmailBreachService {
    /// Bump the version if the cached JSON shape of `Vec<Breach>` changes.
    pub const CACHE_NAMESPACE: &'static str = "email-breaches/v1";
    pub const DEFAULT_TTL: Duration = Duration::from_secs(24 * 3600);

    #[must_use]
    pub fn new(
        providers: Vec<Arc<dyn EmailBreachProvider>>,
        cache: Arc<dyn Cache>,
        keyer: Arc<CacheKeyer>,
        offline: OfflineSwitch,
    ) -> Self {
        Self {
            providers,
            cache,
            keyer,
            offline,
            ttl: Self::DEFAULT_TTL,
        }
    }

    #[must_use]
    pub fn with_ttl(mut self, ttl: Duration) -> Self {
        self.ttl = ttl;
        self
    }

    /// Looks up `email`. A cached result is used unless `refresh` is set; in offline mode the
    /// cache is always used and the network never is.
    pub async fn lookup(
        &self,
        email: &EmailAddress,
        refresh: bool,
    ) -> Result<Lookup<Vec<Breach>>, LookupError> {
        let key = self.keyer.key(Self::CACHE_NAMESPACE, email.expose());
        let offline = self.offline.is_offline();

        if (!refresh || offline)
            && let Some(cached) = self.cache.get(&key).await
        {
            match serde_json::from_str::<Vec<Breach>>(&cached.json) {
                Ok(value) => {
                    return Ok(Lookup {
                        value,
                        provider: cached.provider,
                        from_cache: true,
                        fetched_at: cached.stored_at,
                    });
                }
                // Unreadable entry (e.g. older format): drop it and fetch fresh.
                Err(_) => self.cache.remove(&key).await,
            }
        }
        if offline {
            return Err(LookupError::OfflineNoCache);
        }
        if self.providers.is_empty() {
            return Err(LookupError::NoProviders);
        }

        let mut failures = Vec::new();
        for provider in &self.providers {
            let id = provider.info().id.clone();
            match provider.breaches_for_email(email).await {
                Ok(value) => {
                    let fetched_at = SystemTime::now();
                    if let Ok(json) = serde_json::to_string(&value) {
                        let cached = CachedValue {
                            json,
                            provider: id.clone(),
                            stored_at: fetched_at,
                        };
                        self.cache.put(key, cached, self.ttl).await;
                    }
                    return Ok(Lookup {
                        value,
                        provider: id,
                        from_cache: false,
                        fetched_at,
                    });
                }
                Err(ProviderError::Offline) => return Err(LookupError::OfflineNoCache),
                Err(err) if err.allows_fallback() => {
                    tracing::warn!(provider = %id, error = %err, "provider failed, trying next");
                    failures.push((id, err));
                }
                Err(err) => return Err(LookupError::Provider(err)),
            }
        }
        Err(LookupError::AllFailed(failures))
    }
}

/// Result of a lookup made during a scan. Provider trouble is not an error: the saved result
/// (of any age) is used instead, and `problem` says why.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScanLookup {
    /// `None` when there is neither a live answer nor a saved result.
    pub breaches: Option<Vec<Breach>>,
    pub provider: Option<ProviderId>,
    pub fetched_at: Option<SystemTime>,
    pub from_cache: bool,
    pub problem: Option<LookupProblem>,
}

impl EmailBreachService {
    /// Opaque reference to an address, stored with scan results (see [`CacheKeyer::subject_ref`]).
    #[must_use]
    pub fn email_ref(&self, email: &EmailAddress) -> String {
        self.keyer
            .subject_ref(crate::cache::RefKind::Email, email.expose())
    }

    /// Deletes the saved lookup of an address (when the user removes it from their profile).
    pub async fn forget(&self, email: &EmailAddress) {
        let key = self.keyer.key(Self::CACHE_NAMESPACE, email.expose());
        self.cache.remove(&key).await;
    }

    /// The saved breach list of an address, of any age. Never touches the network.
    pub async fn saved_breaches(&self, email: &EmailAddress) -> Option<Vec<Breach>> {
        let key = self.keyer.key(Self::CACHE_NAMESPACE, email.expose());
        let cached = self.cache.get_any(&key).await?;
        serde_json::from_str(&cached.json).ok()
    }

    /// Lookup for a scan: always asks the providers (unless offline mode is on). If none can
    /// answer, falls back to the saved result of any age and reports why. Only invalid input
    /// is returned as an error.
    pub async fn scan_lookup(&self, email: &EmailAddress) -> Result<ScanLookup, ProviderError> {
        let key = self.keyer.key(Self::CACHE_NAMESPACE, email.expose());
        if self.offline.is_offline() {
            return Ok(self.saved(&key, LookupProblem::Offline).await);
        }

        let mut failures: Vec<ProviderError> = Vec::new();
        for provider in &self.providers {
            let id = provider.info().id.clone();
            match provider.breaches_for_email(email).await {
                Ok(value) => {
                    let fetched_at = SystemTime::now();
                    if let Ok(json) = serde_json::to_string(&value) {
                        let cached = CachedValue {
                            json,
                            provider: id.clone(),
                            stored_at: fetched_at,
                        };
                        self.cache.put(key, cached, self.ttl).await;
                    }
                    return Ok(ScanLookup {
                        breaches: Some(value),
                        provider: Some(id),
                        fetched_at: Some(fetched_at),
                        from_cache: false,
                        problem: None,
                    });
                }
                Err(ProviderError::Offline) => {
                    return Ok(self.saved(&key, LookupProblem::Offline).await);
                }
                Err(err @ ProviderError::InvalidInput(_)) => return Err(err),
                Err(err) => {
                    tracing::warn!(provider = %id, error = %err, "provider failed during scan");
                    failures.push(err);
                }
            }
        }
        Ok(self.saved(&key, classify(&failures)).await)
    }

    /// The saved result of any age, labelled with why it is used.
    async fn saved(&self, key: &crate::cache::CacheKey, problem: LookupProblem) -> ScanLookup {
        let cached = self.cache.get_any(key).await.and_then(|c| {
            serde_json::from_str::<Vec<Breach>>(&c.json)
                .ok()
                .map(|breaches| (breaches, c))
        });
        match cached {
            Some((breaches, c)) => ScanLookup {
                breaches: Some(breaches),
                provider: Some(c.provider),
                fetched_at: Some(c.stored_at),
                from_cache: true,
                problem: Some(problem),
            },
            None => ScanLookup {
                breaches: None,
                provider: None,
                fetched_at: None,
                from_cache: false,
                problem: Some(problem),
            },
        }
    }
}

/// Rate limits win over other failures: they come with a time to retry.
fn classify(failures: &[ProviderError]) -> LookupProblem {
    let mut limited = false;
    let mut retry: Option<Duration> = None;
    for failure in failures {
        let wait = match failure {
            ProviderError::RateLimited { retry_after } => *retry_after,
            ProviderError::BudgetExhausted { retry_after } => Some(*retry_after),
            _ => continue,
        };
        limited = true;
        retry = retry.max(wait);
    }
    if limited {
        LookupProblem::RateLimited {
            retry_after_secs: retry.map(|d| d.as_secs()),
        }
    } else {
        LookupProblem::Unavailable
    }
}
