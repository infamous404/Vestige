//! The network ledger: every request [`crate::http::PoliteClient`] sends is recorded here, so
//! the user can see what left the computer. Kept in memory only (this session): closing
//! Vestige forgets it.
//!
//! Entries hold no personal data (see [`vestige_core::ledger`]).

use std::collections::VecDeque;
use std::sync::{Mutex, PoisonError};

use vestige_core::ledger::{LedgerEntry, Purpose};

/// The lookup services and what each is for. Must list exactly
/// [`crate::http::LOOKUP_HOSTS`] (checked by a test).
pub const LOOKUP_ENDPOINTS: [(&str, Purpose); 2] = [
    ("api.xposedornot.com", Purpose::BreachLookup),
    ("api.pwnedpasswords.com", Purpose::PasswordCheck),
];

/// Entries kept. A username check of 10 usernames on every site is about 6,500 requests.
pub const DEFAULT_CAPACITY: usize = 10_000;

#[derive(Debug)]
struct Inner {
    entries: VecDeque<LedgerEntry>,
    /// Entries dropped because the ledger was full (the oldest go first).
    dropped: u64,
}

/// A bounded, in-memory list of the requests sent this session.
#[derive(Debug)]
pub struct Ledger {
    inner: Mutex<Inner>,
    capacity: usize,
}

impl Default for Ledger {
    fn default() -> Self {
        Self::with_capacity(DEFAULT_CAPACITY)
    }
}

impl Ledger {
    #[must_use]
    pub fn with_capacity(capacity: usize) -> Self {
        Self {
            inner: Mutex::new(Inner {
                entries: VecDeque::new(),
                dropped: 0,
            }),
            capacity: capacity.max(1),
        }
    }

    pub fn record(&self, entry: LedgerEntry) {
        let mut inner = self.inner.lock().unwrap_or_else(PoisonError::into_inner);
        if inner.entries.len() >= self.capacity {
            inner.entries.pop_front();
            inner.dropped += 1;
        }
        inner.entries.push_back(entry);
    }

    /// Every entry kept, oldest first, and how many older ones were dropped.
    #[must_use]
    pub fn snapshot(&self) -> (Vec<LedgerEntry>, u64) {
        let inner = self.inner.lock().unwrap_or_else(PoisonError::into_inner);
        (inner.entries.iter().cloned().collect(), inner.dropped)
    }

    /// How many requests were recorded this session (kept and dropped), counts only.
    #[must_use]
    pub fn count(&self) -> u64 {
        let inner = self.inner.lock().unwrap_or_else(PoisonError::into_inner);
        inner.entries.len() as u64 + inner.dropped
    }

    pub fn clear(&self) {
        let mut inner = self.inner.lock().unwrap_or_else(PoisonError::into_inner);
        inner.entries.clear();
        inner.dropped = 0;
    }

    #[must_use]
    pub fn capacity(&self) -> usize {
        self.capacity
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(at: u64) -> LedgerEntry {
        LedgerEntry {
            at,
            host: "api.example.com".into(),
            purpose: Purpose::BreachLookup,
            bytes_sent: 100,
            bytes_received: 200,
            status: Some(200),
        }
    }

    #[test]
    fn the_ledger_is_bounded_and_says_what_it_dropped() {
        let ledger = Ledger::with_capacity(3);
        for at in 1..=5 {
            ledger.record(entry(at));
        }
        let (entries, dropped) = ledger.snapshot();
        assert_eq!(entries.iter().map(|e| e.at).collect::<Vec<_>>(), [3, 4, 5]);
        assert_eq!(dropped, 2);
        ledger.clear();
        assert_eq!(ledger.snapshot(), (Vec::new(), 0));
    }

    #[test]
    fn lookup_endpoints_are_exactly_the_lookup_allowlist() {
        let hosts: Vec<&str> = LOOKUP_ENDPOINTS.iter().map(|(host, _)| *host).collect();
        assert_eq!(hosts, crate::http::LOOKUP_HOSTS);
    }
}
