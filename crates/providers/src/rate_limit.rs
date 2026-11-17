//! Per-host rate limiting: a minimum spacing between requests plus an optional hourly budget.
//!
//! In-memory only. The cache keeps repeat lookups off the network, so a restart resetting the
//! budget is acceptable.

use std::collections::{HashMap, VecDeque};
use std::sync::{Mutex, PoisonError};
use std::time::Duration;

use tokio::time::Instant;

use crate::ProviderError;

const HOUR: Duration = Duration::from_secs(3600);

/// Politeness rule for one host.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RateRule {
    /// Minimum time between two requests to the host.
    pub min_interval: Duration,
    /// Maximum requests in any rolling hour. Further requests fail fast with
    /// [`ProviderError::BudgetExhausted`] instead of waiting.
    pub max_per_hour: Option<u32>,
}

impl RateRule {
    /// Used for hosts without a specific rule.
    pub const DEFAULT: Self = Self {
        min_interval: Duration::from_secs(1),
        max_per_hour: None,
    };

    /// No limits. For tests against local mock servers only.
    pub const UNLIMITED: Self = Self {
        min_interval: Duration::ZERO,
        max_per_hour: None,
    };
}

#[derive(Debug)]
struct HostState {
    next_slot: Instant,
    recent: VecDeque<Instant>,
}

#[derive(Debug)]
pub(crate) struct RateLimiter {
    default_rule: RateRule,
    rules: Mutex<HashMap<String, RateRule>>,
    hosts: Mutex<HashMap<String, HostState>>,
}

impl RateLimiter {
    pub(crate) fn new(default_rule: RateRule) -> Self {
        Self {
            default_rule,
            rules: Mutex::default(),
            hosts: Mutex::default(),
        }
    }

    pub(crate) fn set_rule(&self, host: &str, rule: RateRule) {
        self.rules
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .insert(host.to_ascii_lowercase(), rule);
    }

    fn rule_for(&self, host: &str) -> RateRule {
        self.rules
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .get(host)
            .copied()
            .unwrap_or(self.default_rule)
    }

    /// Reserves the next slot for `host` and waits until it arrives.
    pub(crate) async fn acquire(&self, host: &str) -> Result<(), ProviderError> {
        let host = host.to_ascii_lowercase();
        let rule = self.rule_for(&host);
        let wait = {
            let mut hosts = self.hosts.lock().unwrap_or_else(PoisonError::into_inner);
            let now = Instant::now();
            let state = hosts.entry(host).or_insert_with(|| HostState {
                next_slot: now,
                recent: VecDeque::new(),
            });

            while state
                .recent
                .front()
                .is_some_and(|t| now.saturating_duration_since(*t) >= HOUR)
            {
                state.recent.pop_front();
            }
            if let Some(max) = rule.max_per_hour
                && state.recent.len() >= max as usize
            {
                let oldest = state.recent.front().copied().unwrap_or(now);
                let retry_after = HOUR.saturating_sub(now.saturating_duration_since(oldest));
                return Err(ProviderError::BudgetExhausted { retry_after });
            }

            let slot = state.next_slot.max(now);
            state.next_slot = slot + rule.min_interval;
            state.recent.push_back(slot);
            slot - now
        };
        if !wait.is_zero() {
            tokio::time::sleep(wait).await;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test(start_paused = true)]
    async fn spaces_requests_by_min_interval() {
        let limiter = RateLimiter::new(RateRule {
            min_interval: Duration::from_millis(500),
            max_per_hour: None,
        });
        let start = Instant::now();
        for _ in 0..3 {
            limiter.acquire("api.example.com").await.unwrap();
        }
        // Slots at 0 ms, 500 ms, 1000 ms.
        assert_eq!(start.elapsed(), Duration::from_millis(1000));
    }

    #[tokio::test(start_paused = true)]
    async fn hosts_are_independent() {
        let limiter = RateLimiter::new(RateRule {
            min_interval: Duration::from_secs(10),
            max_per_hour: None,
        });
        let start = Instant::now();
        limiter.acquire("a.example.com").await.unwrap();
        limiter.acquire("b.example.com").await.unwrap();
        assert_eq!(start.elapsed(), Duration::ZERO);
    }

    #[tokio::test(start_paused = true)]
    async fn hourly_budget_fails_fast_then_recovers() {
        let limiter = RateLimiter::new(RateRule::UNLIMITED);
        limiter.set_rule(
            "API.Example.com",
            RateRule {
                min_interval: Duration::ZERO,
                max_per_hour: Some(2),
            },
        );
        limiter.acquire("api.example.com").await.unwrap();
        limiter.acquire("api.example.com").await.unwrap();
        let err = limiter.acquire("api.example.com").await.unwrap_err();
        assert_eq!(err, ProviderError::BudgetExhausted { retry_after: HOUR });

        tokio::time::advance(HOUR).await;
        limiter.acquire("api.example.com").await.unwrap();
    }
}
