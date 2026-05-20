//! StealthClient implementation

use crate::error::StealthError;
use crate::fingerprint::Fingerprint;
use crate::headers::build_headers;
use crate::robots::RateLimiter;
use crate::user_agent::UserAgentPool;
use reqwest::{Client, Method, Request, Response};
use std::sync::Arc;

/// Stealth HTTP client for anti-detection fetching
#[derive(Clone)]
pub struct StealthClient {
    pub(crate) ua_pool: Arc<UserAgentPool>,
    pub(crate) fingerprint: Arc<std::sync::RwLock<Fingerprint>>,
    pub(crate) http_client: Client,
    pub(crate) rate_limiter: Arc<RateLimiter>,
    pub(crate) max_retries: usize,
}

impl std::fmt::Debug for StealthClient {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("StealthClient").finish()
    }
}

impl StealthClient {
    /// Create a new builder
    pub fn builder() -> crate::builder::StealthClientBuilder {
        crate::builder::StealthClientBuilder::new()
    }

    /// Create with default settings
    pub fn new() -> Result<Self, StealthError> {
        Self::builder().build()
    }

    fn build_request(&self, method: Method, url: &str) -> Result<Request, StealthError> {
        let ua = self.ua_pool.random();
        let fp = self.fingerprint.read().unwrap().clone();
        let headers = build_headers(&ua, &fp);

        let mut request = Request::new(method, url.parse()?);
        
        for (key, value) in headers {
            if let (Ok(name), Ok(val)) = (
                key.parse::<reqwest::header::HeaderName>(),
                value.parse::<reqwest::header::HeaderValue>()
            ) {
                request.headers_mut().insert(name, val);
            }
        }

        Ok(request)
    }

    /// Perform GET request
    pub async fn get(&self, url: &str) -> Result<Response, StealthError> {
        self.request(Method::GET, url).await
    }

    /// Perform POST request
    pub async fn post(&self, url: &str) -> Result<Response, StealthError> {
        self.request(Method::POST, url).await
    }

    /// Perform PUT request
    pub async fn put(&self, url: &str) -> Result<Response, StealthError> {
        self.request(Method::PUT, url).await
    }

    /// Perform DELETE request
    pub async fn delete(&self, url: &str) -> Result<Response, StealthError> {
        self.request(Method::DELETE, url).await
    }

    /// Perform request with retry logic
    pub async fn request(&self, method: Method, url: &str) -> Result<Response, StealthError> {
        let mut retries = 0;
        let max_retries = self.max_retries;
        
        loop {
            // Rate limiting
            self.rate_limiter.wait_before_request().await;

            // Build request
            let req = self.build_request(method.clone(), url)?;

            // Send request
            match self.http_client.execute(req).await {
                Ok(response) => {
                    let status = response.status();
                    
                    // Retry on rate limit or temporary failures
                    if status.as_u16() == 429 || status.as_u16() == 403 {
                        if retries < max_retries {
                            retries += 1;
                            // Rotate fingerprint for retry
                            let mut fp = self.fingerprint.write().unwrap();
                            *fp = Fingerprint::random();
                            continue;
                        }
                    }
                    
                    return Ok(response);
                }
                Err(e) => {
                    if retries < max_retries && e.is_timeout() {
                        retries += 1;
                        continue;
                    }
                    return Err(e.into());
                }
            }
        }
    }

    /// Get current fingerprint
    pub fn fingerprint(&self) -> Fingerprint {
        self.fingerprint.read().unwrap().clone()
    }

    /// Rotate to new fingerprint
    pub fn rotate_fingerprint(&self) {
        let mut fp = self.fingerprint.write().unwrap();
        *fp = Fingerprint::random();
    }

    /// Get next user agent
    pub fn next_ua(&self) -> String {
        self.ua_pool.next_round_robin()
    }

    /// Get random user agent
    pub fn random_ua(&self) -> String {
        self.ua_pool.random()
    }
}

impl Default for StealthClient {
    fn default() -> Self {
        Self::new().expect("failed to build default client")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn test_builder() {
        let client = StealthClient::builder()
            .user_agent_pool(true)
            .fingerprint_session(true)
            .delay_random(Duration::from_millis(100), Duration::from_millis(200))
            .build();
        assert!(client.is_ok());
    }
}