//! StealthClient builder pattern

use crate::client::StealthClient;
use crate::delay::DelayStrategy;
use crate::error::StealthError;
use crate::fingerprint::Fingerprint;
use crate::robots::RateLimiter;
use crate::user_agent::UserAgentPool;
use reqwest::Client;
use std::sync::Arc;
use std::time::Duration;

/// Builder for StealthClient
#[derive(Clone, Debug)]
pub struct StealthClientBuilder {
    user_agent_pool: bool,
    custom_uas: Vec<String>,
    fingerprint_session: bool,
    delay_strategy: DelayStrategy,
    respect_robots_txt: bool,
    max_retries: usize,
    timeout: Duration,
}

impl StealthClientBuilder {
    pub fn new() -> Self {
        Self {
            user_agent_pool: true,
            custom_uas: Vec::new(),
            fingerprint_session: true,
            delay_strategy: DelayStrategy::default(),
            respect_robots_txt: false,
            max_retries: 3,
            timeout: Duration::from_secs(30),
        }
    }

    /// Enable built-in user agent pool
    pub fn user_agent_pool(mut self, enable: bool) -> Self {
        self.user_agent_pool = enable;
        self
    }

    /// Set custom user agents (overrides pool if set)
    pub fn user_agents(mut self, uas: Vec<String>) -> Self {
        self.custom_uas = uas;
        self.user_agent_pool = false;
        self
    }

    /// Enable persistent fingerprint session
    pub fn fingerprint_session(mut self, enable: bool) -> Self {
        self.fingerprint_session = enable;
        self
    }

    /// Set delay strategy
    pub fn delay(mut self, strategy: DelayStrategy) -> Self {
        self.delay_strategy = strategy;
        self
    }

    /// Set fixed delay
    pub fn delay_fixed(mut self, duration: Duration) -> Self {
        self.delay_strategy = DelayStrategy::Fixed(duration);
        self
    }

    /// Set random delay range
    pub fn delay_random(mut self, min: Duration, max: Duration) -> Self {
        self.delay_strategy = DelayStrategy::Random { min, max };
        self
    }

    /// Respect robots.txt
    pub fn respect_robots_txt(mut self, enable: bool) -> Self {
        self.respect_robots_txt = enable;
        self
    }

    /// Set max retries
    pub fn max_retries(mut self, n: usize) -> Self {
        self.max_retries = n;
        self
    }

    /// Set request timeout
    pub fn timeout(mut self, duration: Duration) -> Self {
        self.timeout = duration;
        self
    }

    /// Build the client
    pub fn build(self) -> Result<StealthClient, StealthError> {
        let ua_pool = if self.custom_uas.is_empty() && self.user_agent_pool {
            UserAgentPool::default()
        } else if self.custom_uas.is_empty() {
            UserAgentPool::new(vec!["Mozilla/5.0".into()])
        } else {
            UserAgentPool::new(self.custom_uas.clone())
        };

        let fingerprint = if self.fingerprint_session {
            Fingerprint::random()
        } else {
            Fingerprint::default()
        };

        let http_client = Client::builder()
            .timeout(self.timeout)
            .build()
            .map_err(|e| StealthError::Build(e.to_string()))?;

        let delay = self.delay_strategy.next_delay(0);
        let rate_limiter = Arc::new(RateLimiter::new(delay));

        Ok(StealthClient {
            ua_pool: Arc::new(ua_pool),
            fingerprint: Arc::new(std::sync::RwLock::new(fingerprint)),
            http_client,
            rate_limiter,
            max_retries: self.max_retries,
        })
    }
}

impl Default for StealthClientBuilder {
    fn default() -> Self {
        Self::new()
    }
}