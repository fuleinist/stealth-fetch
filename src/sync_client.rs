//! Synchronous client wrapper
//! 
//! Provides a synchronous API using ureq when the `sync` feature is enabled.

use crate::fingerprint::Fingerprint;
use crate::headers::build_headers;
use crate::user_agent::UserAgentPool;
use std::sync::{Arc, RwLock};

#[cfg(feature = "sync")]
use ureq;

/// Synchronous stealth HTTP client
#[cfg(feature = "sync")]
#[derive(Clone)]
pub struct SyncStealthClient {
    ua_pool: Arc<UserAgentPool>,
    fingerprint: Arc<RwLock<Fingerprint>>,
    pub user_agent: String,
}

impl std::fmt::Debug for SyncStealthClient {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SyncStealthClient")
            .field("user_agent", &self.user_agent)
            .finish()
    }
}

/// Synchronous GET request error
#[cfg(feature = "sync")]
#[derive(Debug)]
pub enum SyncError {
    Request(String),
    Url(String),
}

#[cfg(feature = "sync")]
impl std::fmt::Display for SyncError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SyncError::Request(s) => write!(f, "Request error: {}", s),
            SyncError::Url(s) => write!(f, "URL error: {}", s),
        }
    }
}

#[cfg(feature = "sync")]
impl std::error::Error for SyncError {}

/// Synchronous stealth HTTP client
#[cfg(feature = "sync")]
impl SyncStealthClient {
    pub fn new(user_agent: Option<&str>) -> Self {
        let ua_pool = UserAgentPool::default();
        let user_agent = user_agent
            .map(|s| s.to_string())
            .unwrap_or_else(|| ua_pool.random());
        
        Self {
            ua_pool: Arc::new(ua_pool),
            fingerprint: Arc::new(RwLock::new(Fingerprint::random())),
            user_agent,
        }
    }

    /// Perform GET request
    pub fn get(&self, url: &str) -> Result<String, SyncError> {
        let fp = self.fingerprint.read().unwrap().clone();
        let headers = build_headers(&self.user_agent, &fp);
        
        let mut request = ureq::get(url);
        for (key, value) in headers {
            request = request.set(&key, &value);
        }
        
        let response = request
            .call()
            .map_err(|e| SyncError::Request(e.to_string()))?;
        
        response
            .into_string()
            .map_err(|e| SyncError::Request(e.to_string()))
    }

    /// Rotate fingerprint
    pub fn rotate(&self) {
        let mut fp = self.fingerprint.write().unwrap();
        *fp = Fingerprint::random();
    }

    /// Get next user agent
    pub fn next_ua(&mut self) {
        self.user_agent = self.ua_pool.next_round_robin();
    }
}

#[cfg(not(feature = "sync"))]
pub struct SyncStealthClient;

#[cfg(not(feature = "sync"))]
impl SyncStealthClient {
    pub fn new(_user_agent: Option<&str>) -> Self {
        Self
    }
}

#[cfg(test)]
#[cfg(feature = "sync")]
mod tests {
    use super::*;

    #[test]
    fn test_sync_client_creation() {
        let client = SyncStealthClient::new(None);
        assert!(!client.user_agent.is_empty());
    }
}