//! User agent pool management

use rand::seq::SliceRandom;
use std::sync::atomic::{AtomicUsize, Ordering};

/// User agent string pool
#[derive(Debug)]
pub struct UserAgentPool {
    pool: Vec<String>,
    last: AtomicUsize,
}

impl UserAgentPool {
    pub fn new(pool: Vec<String>) -> Self {
        Self {
            pool,
            last: AtomicUsize::new(0),
        }
    }

    /// Get next UA in round-robin fashion
    pub fn next_round_robin(&self) -> String {
        let last = self.last.fetch_add(1, Ordering::Relaxed) % self.pool.len();
        self.pool[last].clone()
    }

    /// Get random UA
    pub fn random(&self) -> String {
        self.pool
            .choose(&mut rand::thread_rng())
            .unwrap()
            .clone()
    }

    pub fn len(&self) -> usize {
        self.pool.len()
    }

    pub fn is_empty(&self) -> bool {
        self.pool.is_empty()
    }
}

impl Clone for UserAgentPool {
    fn clone(&self) -> Self {
        Self {
            pool: self.pool.clone(),
            last: AtomicUsize::new(self.last.load(Ordering::Relaxed)),
        }
    }
}

impl Default for UserAgentPool {
    fn default() -> Self {
        Self::new(BROWSER_UA_POOL.iter().map(|s| s.to_string()).collect())
    }
}

/// Pool of real browser user agent strings
pub const BROWSER_UA_POOL: &[&str] = &[
    // Chrome on Windows
    "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/124.0.0.0 Safari/537.36",
    "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/123.0.0.0 Safari/537.36",
    "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/122.0.0.0 Safari/537.36",
    // Chrome on macOS
    "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/124.0.0.0 Safari/537.36",
    "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/123.0.0.0 Safari/537.36",
    // Firefox on Windows
    "Mozilla/5.0 (Windows NT 10.0; Win64; x64; rv:125.0) Gecko/20100101 Firefox/125.0",
    "Mozilla/5.0 (Windows NT 10.0; Win64; x64; rv:124.0) Gecko/20100101 Firefox/124.0",
    // Firefox on macOS
    "Mozilla/5.0 (Macintosh; Intel Mac OS X 10.15; rv:125.0) Gecko/20100101 Firefox/125.0",
    // Safari on macOS
    "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/17.4 Safari/605.1.15",
    "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/17.3 Safari/605.1.15",
    // Edge on Windows
    "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/124.0.0.0 Safari/537.36 Edg/124.0.0.0",
    "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/123.0.0.0 Safari/537.36 Edg/123.0.0.0",
    // Chrome on Linux
    "Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/124.0.0.0 Safari/537.36",
    // Firefox on Linux
    "Mozilla/5.0 (X11; Linux x86_64; rv:125.0) Gecko/20100101 Firefox/125.0",
    // Chrome on Android
    "Mozilla/5.0 (Linux; Android 14) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/124.0.0.0 Mobile Safari/537.36",
    // Safari on iOS
    "Mozilla/5.0 (iPhone; CPU iPhone OS 17_4 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/17.4 Mobile/15E148 Safari/604.1",
    "Mozilla/5.0 (iPhone; CPU iPhone OS 17_3 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/17.3 Mobile/15E148 Safari/604.1",
    // Edge on macOS
    "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/124.0.0.0 Safari/537.36 Edg/124.0.0.0",
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_pool_has_ues() {
        let pool = UserAgentPool::default();
        assert!(!pool.is_empty());
        assert!(pool.len() > 10);
    }

    #[test]
    fn test_round_robin() {
        let pool = UserAgentPool::new(vec!["ua1".into(), "ua2".into(), "ua3".into()]);
        assert_eq!(pool.next_round_robin(), "ua1");
        assert_eq!(pool.next_round_robin(), "ua2");
        assert_eq!(pool.next_round_robin(), "ua3");
        assert_eq!(pool.next_round_robin(), "ua1");
    }

    #[test]
    fn test_random_ua() {
        let pool = UserAgentPool::default();
        let ua = pool.random();
        assert!(!ua.is_empty());
        assert!(ua.starts_with("Mozilla/"));
    }
}

#[cfg(test)]
mod builder_tests {
    use crate::StealthClient;
    use std::time::Duration;

    #[test]
    fn test_delay_random_method() {
        // Test the delay_random builder method exists and works
        let client = StealthClient::builder()
            .user_agent_pool(true)
            .fingerprint_session(true)
            .delay_random(Duration::from_millis(100), Duration::from_millis(500))
            .max_retries(3)
            .build();
        assert!(client.is_ok());
    }

    #[test]
    fn test_max_retries_setter() {
        let client = StealthClient::builder()
            .user_agent_pool(true)
            .max_retries(5)
            .build();
        assert!(client.is_ok());
    }

    #[test]
    fn test_custom_agents() {
        let custom_uas = vec![
            "CustomAgent/1.0".into(),
            "CustomAgent/2.0".into(),
        ];
        let client = StealthClient::builder()
            .user_agents(custom_uas)
            .fingerprint_session(true)
            .delay_fixed(Duration::from_millis(100))
            .build();
        assert!(client.is_ok());
    }
}