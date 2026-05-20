//! Error types for stealth-fetch

use thiserror::Error;

#[derive(Error, Debug)]
pub enum StealthError {
    #[error("reqwest error: {0}")]
    Request(#[from] reqwest::Error),

    #[error("URL parse error: {0}")]
    Url(#[from] url::ParseError),

    #[error("build error: {0}")]
    Build(String),

    #[error("robots.txt parse error: {0}")]
    RobotsTxt(String),

    #[error("rate limited after {0} retries")]
    RateLimited(usize),

    #[error("blocked by robots.txt")]
    BlockedByRobots,
}