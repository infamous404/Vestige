//! EmailBreachService: cache, fallback order, offline behaviour. Uses in-process fake providers.

#![allow(clippy::unwrap_used, clippy::expect_used)] // Test code: panics are failures.

mod common;

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use vestige_core::{Breach, EmailAddress, PasswordRisk, ProviderId};
use vestige_providers::ProviderError;
use vestige_providers::cache::{Cache, CacheKeyer, MemoryCache};
use vestige_providers::http::OfflineSwitch;
use vestige_providers::service::{EmailBreachService, LookupError};
use vestige_providers::traits::{EmailBreachProvider, ProviderInfo};
use zeroize::Zeroizing;

#[derive(Debug)]
struct FakeProvider {
    info: ProviderInfo,
    result: Mutex<Result<Vec<Breach>, ProviderError>>,
    calls: AtomicUsize,
}

impl FakeProvider {
    fn new(id: &'static str, result: Result<Vec<Breach>, ProviderError>) -> Arc<Self> {
        Arc::new(Self {
            info: ProviderInfo {
                id: ProviderId::from_static(id),
                name: id,
                homepage: "https://provider.example.test",
                requires_api_key: false,
            },
            result: Mutex::new(result),
            calls: AtomicUsize::new(0),
        })
    }

    fn calls(&self) -> usize {
        self.calls.load(Ordering::SeqCst)
    }
}

#[async_trait]
impl EmailBreachProvider for FakeProvider {
    fn info(&self) -> &ProviderInfo {
        &self.info
    }

    async fn breaches_for_email(&self, _: &EmailAddress) -> Result<Vec<Breach>, ProviderError> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        self.result.lock().unwrap().clone()
    }
}

fn breach(id: &str, source: &'static str) -> Breach {
    Breach {
        id: id.into(),
        title: id.into(),
        domain: Some(format!("{}.test", id.to_lowercase())),
        date: None,
        records: Some(10),
        data_classes: vec![],
        description: None,
        password_risk: PasswordRisk::Unknown,
        verified: true,
        sensitive: false,
        industry: None,
        source: ProviderId::from_static(source),
    }
}

struct Setup {
    service: EmailBreachService,
    offline: OfflineSwitch,
    cache: Arc<MemoryCache>,
}

fn setup(providers: Vec<Arc<dyn EmailBreachProvider>>) -> Setup {
    let offline = OfflineSwitch::new(false);
    let cache = Arc::new(MemoryCache::new());
    let service = EmailBreachService::new(
        providers,
        cache.clone(),
        Arc::new(CacheKeyer::new(Zeroizing::new([9; 32]))),
        offline.clone(),
    );
    Setup {
        service,
        offline,
        cache,
    }
}

fn email() -> EmailAddress {
    EmailAddress::parse(common::EMAIL).unwrap()
}

#[tokio::test]
async fn first_success_wins() {
    let a = FakeProvider::new("a", Ok(vec![breach("Shop", "a")]));
    let b = FakeProvider::new("b", Ok(vec![]));
    let s = setup(vec![a.clone(), b.clone()]);

    let found = s.service.lookup(&email(), false).await.unwrap();
    assert_eq!(found.provider, ProviderId::from_static("a"));
    assert_eq!(found.value.len(), 1);
    assert!(!found.from_cache);
    assert_eq!((a.calls(), b.calls()), (1, 0));
}

#[tokio::test]
async fn falls_back_when_a_provider_is_down() {
    let a = FakeProvider::new("a", Err(ProviderError::Http { status: 503 }));
    let b = FakeProvider::new("b", Ok(vec![breach("Forum", "b")]));
    let s = setup(vec![a.clone(), b.clone()]);

    let found = s.service.lookup(&email(), false).await.unwrap();
    assert_eq!(found.provider, ProviderId::from_static("b"));
    assert_eq!((a.calls(), b.calls()), (1, 1));
}

#[tokio::test]
async fn reports_every_failure_when_all_are_down() {
    let a = FakeProvider::new("a", Err(ProviderError::Timeout));
    let b = FakeProvider::new("b", Err(ProviderError::RateLimited { retry_after: None }));
    let s = setup(vec![a, b]);

    let err = s.service.lookup(&email(), false).await.unwrap_err();
    assert_eq!(
        err,
        LookupError::AllFailed(vec![
            (ProviderId::from_static("a"), ProviderError::Timeout),
            (
                ProviderId::from_static("b"),
                ProviderError::RateLimited { retry_after: None }
            ),
        ])
    );
}

#[tokio::test]
async fn invalid_input_does_not_fall_back() {
    let a = FakeProvider::new("a", Err(ProviderError::InvalidInput("nope")));
    let b = FakeProvider::new("b", Ok(vec![]));
    let s = setup(vec![a, b.clone()]);

    let err = s.service.lookup(&email(), false).await.unwrap_err();
    assert_eq!(
        err,
        LookupError::Provider(ProviderError::InvalidInput("nope"))
    );
    assert_eq!(b.calls(), 0);
}

#[tokio::test]
async fn second_lookup_is_served_from_cache() {
    let a = FakeProvider::new("a", Ok(vec![breach("Shop", "a")]));
    let s = setup(vec![a.clone()]);

    let first = s.service.lookup(&email(), false).await.unwrap();
    let second = s.service.lookup(&email(), false).await.unwrap();
    assert!(second.from_cache);
    assert_eq!(second.value, first.value);
    assert_eq!(second.provider, ProviderId::from_static("a"));
    assert_eq!(a.calls(), 1);
}

#[tokio::test]
async fn refresh_bypasses_cache() {
    let a = FakeProvider::new("a", Ok(vec![]));
    let s = setup(vec![a.clone()]);

    s.service.lookup(&email(), false).await.unwrap();
    let again = s.service.lookup(&email(), true).await.unwrap();
    assert!(!again.from_cache);
    assert_eq!(a.calls(), 2);
}

#[tokio::test]
async fn offline_uses_cache_and_never_the_network() {
    let a = FakeProvider::new("a", Ok(vec![breach("Shop", "a")]));
    let s = setup(vec![a.clone()]);
    s.service.lookup(&email(), false).await.unwrap();

    s.offline.set(true);
    let cached = s.service.lookup(&email(), true).await.unwrap();
    assert!(
        cached.from_cache,
        "offline mode ignores refresh and uses the cache"
    );

    s.cache.clear().await;
    assert_eq!(
        s.service.lookup(&email(), false).await.unwrap_err(),
        LookupError::OfflineNoCache
    );
    assert_eq!(a.calls(), 1);
}

#[tokio::test]
async fn no_providers_is_an_error() {
    let s = setup(vec![]);
    assert_eq!(
        s.service.lookup(&email(), false).await.unwrap_err(),
        LookupError::NoProviders
    );
}
