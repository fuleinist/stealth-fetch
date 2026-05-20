//! # stealth-fetch
//! 
//! Rust library for anti-detection HTTP fetching.
//! 
//! Provides a composable HTTP client that rotates user agents, manages browser
//! fingerprints, and bypasses common anti-bot measures.
//! 
//! ## Quick Start
//! 
//! ```rust,no_run
//! use stealth_fetch::StealthClient;
//! 
//! #[tokio::main]
//! async fn main() -> Result<(), stealth_fetch::StealthError> {
//!     let client = StealthClient::builder()
//!         .user_agent_pool(true)
//!         .fingerprint_session(true)
//!         .delay_random(std::time::Duration::from_millis(300), std::time::Duration::from_millis(1000))
//!         .build()?;
//! 
//!     let response = client.get("https://example.com").await?;
//!     println!("Status: {}", response.status());
//!     Ok(())
//! }
//! ```
//! 
//! ## Features
//! 
//! - **User Agent Rotation**: Pool of real browser UAs with round-robin or random selection
//! - **Fingerprint Management**: Generates realistic browser fingerprints (canvas, WebGL, screen, etc.)
//! - **Rate Limiting**: Configurable delays between requests
//! - **Retry Logic**: Automatic retry with new fingerprint on 403/429
//! - **robots.txt**: Optional respect for robots.txt directives

pub mod client;
pub mod builder;
pub mod error;
pub mod fingerprint;
pub mod user_agent;
pub mod headers;
pub mod delay;
pub mod robots;
pub mod sync_client;

// Re-export commonly used types
pub use client::StealthClient;
pub use builder::StealthClientBuilder;
pub use error::StealthError;
pub use fingerprint::Fingerprint;
pub use user_agent::UserAgentPool;
pub use delay::{DelayStrategy, ConcurrencyLimiter};
pub use robots::RateLimiter;