use std::collections::HashMap;
use std::time::{SystemTime, UNIX_EPOCH};

struct Entry {
    observed: String,
    confirmed: bool,
    expires_ms: u64,
}

/// O(1) expected insert/lookup per key.
pub struct IdempotencyStore {
    results: HashMap<String, Entry>,
}

impl IdempotencyStore {
    pub fn new() -> Self {
        Self {
            results: HashMap::new(),
        }
    }

    fn now_ms() -> u64 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis() as u64
    }

    pub fn get_confirmed(&self, key: &str) -> Option<&str> {
        let now = Self::now_ms();
        match self.results.get(key) {
            Some(e) if e.confirmed && e.expires_ms > now => Some(e.observed.as_str()),
            _ => None,
        }
    }

    pub fn put_pending(&mut self, key: String, observed: String, ttl_ms: u64) {
        self.results.insert(
            key,
            Entry {
                observed,
                confirmed: false,
                expires_ms: Self::now_ms() + ttl_ms,
            },
        );
    }

    pub fn confirm(&mut self, key: &str, observed: String, ttl_ms: u64) {
        self.results.insert(
            key.to_string(),
            Entry {
                observed,
                confirmed: true,
                expires_ms: Self::now_ms() + ttl_ms,
            },
        );
    }

    pub fn invalidate(&mut self, key: &str) {
        self.results.remove(key);
    }
}
