//! Scan runner: live results, cache fallback when the provider is down or rate limited, offline
//! mode, password outcomes. In-process fake providers, fake data only.

#![allow(clippy::unwrap_used, clippy::expect_used)]

mod common;

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime};

use async_trait::async_trait;
use secrecy::SecretString;
use vestige_core::scan::{LookupProblem, PasswordOutcome, ScanResult};
use vestige_core::scoring::ScoringWeights;
use vestige_core::{
    Breach, BreachDate, CalendarDate, DataClass, EmailAddress, PasswordExposure, PasswordRisk,
    ProviderId,
};
use vestige_providers::ProviderError;
use vestige_providers::cache::{CacheKeyer, MemoryCache};
use vestige_providers::http::OfflineSwitch;
use vestige_providers::scan::{ScanRequest, run_breach_check};
use vestige_providers::service::EmailBreachService;
use vestige_providers::traits::{EmailBreachProvider, PasswordProvider, ProviderInfo};
use zeroize::Zeroizing;

const AS_OF: CalendarDate = CalendarDate {
    year: 2026,
    month: 11,
    day: 15,
};

#[derive(Debug)]
struct FakeBreaches {
    info: ProviderInfo,
    result: Mutex<Result<Vec<Breach>, ProviderError>>,
    calls: AtomicUsize,
}

#[async_trait]
impl EmailBreachProvider for FakeBreaches {
    fn info(&self) -> &ProviderInfo {
        &self.info
    }
    async fn breaches_for_email(&self, _: &EmailAddress) -> Result<Vec<Breach>, ProviderError> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        self.result.lock().unwrap().clone()
    }
}

#[derive(Debug)]
struct FakePasswords {
    info: ProviderInfo,
    result: Mutex<Result<PasswordExposure, ProviderError>>,
    calls: AtomicUsize,
}

#[async_trait]
impl PasswordProvider for FakePasswords {
    fn info(&self) -> &ProviderInfo {
        &self.info
    }
    async fn check_password(&self, _: &SecretString) -> Result<PasswordExposure, ProviderError> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        self.result.lock().unwrap().clone()
    }
}

fn info(id: &'static str) -> ProviderInfo {
    ProviderInfo {
        id: ProviderId::from_static(id),
        name: id,
        homepage: "https://provider.example.test",
        requires_api_key: false,
    }
}

fn fake_breach() -> Breach {
    Breach {
        id: "FakeShop".into(),
        title: "FakeShop".into(),
        domain: Some("fakeshop.test".into()),
        date: BreachDate::parse("2026-05"),
        records: Some(1_000),
        data_classes: vec![
            DataClass::EmailAddresses,
            DataClass::Passwords,
            DataClass::PhoneNumbers,
        ],
        description: None,
        password_risk: PasswordRisk::Unknown,
        verified: true,
        sensitive: false,
        industry: None,
        source: ProviderId::from_static("fake"),
    }
}

struct Rig {
    breaches: Arc<FakeBreaches>,
    passwords: FakePasswords,
    service: EmailBreachService,
    offline: OfflineSwitch,
}

fn rig() -> Rig {
    let breaches = Arc::new(FakeBreaches {
        info: info("fake"),
        result: Mutex::new(Ok(vec![fake_breach()])),
        calls: AtomicUsize::new(0),
    });
    let offline = OfflineSwitch::new(false);
    let service = EmailBreachService::new(
        vec![breaches.clone()],
        Arc::new(MemoryCache::new()),
        Arc::new(CacheKeyer::new(Zeroizing::new([3; 32]))),
        offline.clone(),
    );
    Rig {
        breaches,
        passwords: FakePasswords {
            info: info("fake-passwords"),
            result: Mutex::new(Ok(PasswordExposure { times_seen: 42 })),
            calls: AtomicUsize::new(0),
        },
        service,
        offline,
    }
}

fn emails() -> Vec<EmailAddress> {
    vec![EmailAddress::parse(common::EMAIL).unwrap()]
}

async fn scan(rig: &Rig, password: Option<&str>) -> ScanResult {
    let secret = password.map(|p| SecretString::from(p.to_owned()));
    let emails = emails();
    let check = run_breach_check(
        &rig.service,
        &rig.passwords,
        &rig.offline,
        ScanRequest {
            emails: &emails,
            password: secret.as_ref(),
            now: SystemTime::now(),
        },
    )
    .await;
    ScanResult::build(
        check.checked_at,
        AS_OF,
        Some(check),
        None,
        &ScoringWeights::DEFAULT,
    )
}

#[tokio::test]
async fn live_scan_scores_and_masks() {
    let rig = rig();
    let result = scan(&rig, Some("a-fake-password")).await;

    let outcome = &result.emails[0];
    assert_eq!(outcome.provider, Some(ProviderId::from_static("fake")));
    assert!(!outcome.from_cache);
    assert_eq!(outcome.problem, None);
    assert_eq!(outcome.breach_count, 1);
    assert_eq!(outcome.masked, "j•••@e•••.com");
    assert_eq!(
        outcome.email_ref.len(),
        32,
        "opaque reference, not the address"
    );
    assert!(!outcome.email_ref.contains("jane"));
    assert_eq!(
        result.password,
        Some(PasswordOutcome::Checked { times_seen: 42 })
    );
    assert!(result.report.score > 0);
    assert!(!result.degraded());

    let json = serde_json::to_string(&result).unwrap();
    assert!(
        !json.contains("jane.doe"),
        "raw email leaked into the scan result"
    );
}

#[tokio::test]
async fn provider_down_falls_back_to_the_saved_result() {
    let rig = rig();
    let first = scan(&rig, None).await;
    *rig.breaches.result.lock().unwrap() = Err(ProviderError::Http { status: 503 });

    let second = scan(&rig, None).await;
    let outcome = &second.emails[0];
    assert!(outcome.from_cache);
    assert_eq!(outcome.problem, Some(LookupProblem::Unavailable));
    assert_eq!(outcome.breach_count, 1);
    assert_eq!(outcome.fetched_at, first.emails[0].fetched_at);
    assert_eq!(
        second.report.score, first.report.score,
        "same data, same score"
    );
    assert_eq!(
        rig.breaches.calls.load(Ordering::SeqCst),
        2,
        "the live lookup was tried"
    );
}

#[tokio::test]
async fn rate_limit_uses_the_cache_and_says_when_to_retry() {
    let rig = rig();
    scan(&rig, None).await;
    *rig.breaches.result.lock().unwrap() = Err(ProviderError::RateLimited {
        retry_after: Some(Duration::from_secs(1_800)),
    });
    let result = scan(&rig, None).await;
    assert!(result.emails[0].from_cache);
    assert_eq!(
        result.emails[0].problem,
        Some(LookupProblem::RateLimited {
            retry_after_secs: Some(1_800)
        })
    );

    // Our own hourly budget counts as a rate limit too.
    *rig.breaches.result.lock().unwrap() = Err(ProviderError::BudgetExhausted {
        retry_after: Duration::from_secs(600),
    });
    let result = scan(&rig, None).await;
    assert_eq!(
        result.emails[0].problem,
        Some(LookupProblem::RateLimited {
            retry_after_secs: Some(600)
        })
    );
}

#[tokio::test]
async fn rate_limit_without_a_saved_result() {
    let rig = rig();
    *rig.breaches.result.lock().unwrap() = Err(ProviderError::RateLimited { retry_after: None });
    let result = scan(&rig, None).await;
    let outcome = &result.emails[0];
    assert_eq!(outcome.provider, None);
    assert!(!outcome.has_result());
    assert_eq!(
        outcome.problem,
        Some(LookupProblem::RateLimited {
            retry_after_secs: None
        })
    );
    assert_eq!(result.report.score, 0);
    assert_eq!(
        result.summary.unchecked_emails, 1,
        "the summary must not call this address clean"
    );
}

#[tokio::test]
async fn offline_mode_sends_nothing() {
    let rig = rig();
    scan(&rig, None).await;
    rig.offline.set(true);

    let result = scan(&rig, Some("a-fake-password")).await;
    assert!(result.emails[0].from_cache);
    assert_eq!(result.emails[0].problem, Some(LookupProblem::Offline));
    assert_eq!(
        result.password,
        Some(PasswordOutcome::NotChecked {
            problem: LookupProblem::Offline
        })
    );
    assert_eq!(
        rig.breaches.calls.load(Ordering::SeqCst),
        1,
        "no lookup while offline"
    );
    assert_eq!(
        rig.passwords.calls.load(Ordering::SeqCst),
        0,
        "no password check while offline"
    );
}

#[tokio::test]
async fn password_outcomes() {
    let rig = rig();
    assert_eq!(
        scan(&rig, Some("")).await.password,
        None,
        "empty means not provided"
    );
    assert_eq!(scan(&rig, None).await.password, None);

    *rig.passwords.result.lock().unwrap() = Err(ProviderError::Timeout);
    assert_eq!(
        scan(&rig, Some("x")).await.password,
        Some(PasswordOutcome::NotChecked {
            problem: LookupProblem::Unavailable
        })
    );
    *rig.passwords.result.lock().unwrap() = Err(ProviderError::RateLimited {
        retry_after: Some(Duration::from_secs(30)),
    });
    assert_eq!(
        scan(&rig, Some("x")).await.password,
        Some(PasswordOutcome::NotChecked {
            problem: LookupProblem::RateLimited {
                retry_after_secs: Some(30)
            }
        })
    );
}

/// One breach per address, named after the address's local part.
#[derive(Debug)]
struct PerEmail(ProviderInfo);

#[async_trait]
impl EmailBreachProvider for PerEmail {
    fn info(&self) -> &ProviderInfo {
        &self.0
    }
    async fn breaches_for_email(&self, email: &EmailAddress) -> Result<Vec<Breach>, ProviderError> {
        let name = email.expose().split('@').next().unwrap().to_owned();
        Ok(vec![Breach {
            id: name.clone(),
            title: name,
            ..fake_breach()
        }])
    }
}

#[tokio::test]
async fn removing_an_email_drops_its_results_score_and_saved_lookup() {
    use vestige_providers::scan::breach_check_without_removed;

    let offline = OfflineSwitch::new(false);
    let service = EmailBreachService::new(
        vec![Arc::new(PerEmail(info("fake")))],
        Arc::new(MemoryCache::new()),
        Arc::new(CacheKeyer::new(Zeroizing::new([3; 32]))),
        offline.clone(),
    );
    let passwords = FakePasswords {
        info: info("fake-passwords"),
        result: Mutex::new(Ok(PasswordExposure { times_seen: 42 })),
        calls: AtomicUsize::new(0),
    };
    let keep = EmailAddress::parse("keep@example.com").unwrap();
    let gone = EmailAddress::parse("gone@example.com").unwrap();
    let secret = SecretString::from("fake-password".to_owned());
    let check = run_breach_check(
        &service,
        &passwords,
        &offline,
        ScanRequest {
            emails: &[keep.clone(), gone.clone()],
            password: Some(&secret),
            now: SystemTime::now(),
        },
    )
    .await;
    assert_eq!(check.breaches.len(), 2);
    let before = ScanResult::build(
        check.checked_at,
        AS_OF,
        Some(check.clone()),
        None,
        &ScoringWeights::DEFAULT,
    );

    // The user removes one address.
    service.forget(&gone).await;
    assert!(
        service.saved_breaches(&gone).await.is_none(),
        "its saved lookup is deleted"
    );
    assert!(service.saved_breaches(&keep).await.is_some());
    // No network from here on.
    offline.set(true);
    let after =
        breach_check_without_removed(&service, check.clone(), std::slice::from_ref(&keep)).await;

    assert_eq!(after.emails.len(), 1);
    assert_eq!(after.emails[0].masked, keep.masked());
    let ids: Vec<&str> = after.breaches.iter().map(|b| b.id.as_str()).collect();
    assert_eq!(ids, ["keep"], "only the remaining address's breaches stay");
    assert_eq!(
        after.password, check.password,
        "the password result is kept"
    );
    assert_eq!(
        after.checked_at, check.checked_at,
        "not presented as a new check"
    );

    let result = ScanResult::build(
        after.checked_at,
        AS_OF,
        Some(after),
        None,
        &ScoringWeights::DEFAULT,
    );
    assert!(
        result.report.total < before.report.total,
        "its points are gone at once"
    );
    assert!(
        !format!("{result:?}").contains("gone"),
        "nothing about the removed address is left"
    );

    // Removing the last address leaves no breach results at all.
    service.forget(&keep).await;
    let empty = breach_check_without_removed(&service, check, &[]).await;
    assert!(empty.emails.is_empty() && empty.breaches.is_empty());
}
