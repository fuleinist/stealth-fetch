# stealth-fetch

Rust library for anti-detection HTTP fetching — rotates user agents, manages session fingerprints, and bypasses common bot checks.

## What this does

Provides a composable Rust HTTP client middleware that makes requests appear human-like by managing browser fingerprints, user agent rotation, and anti-bot evasion patterns.

## Core features

### 1. User Agent Rotation
- Pool of real browser UA strings (Chrome, Firefox, Safari, Edge)
- Random selection per request or round-robin
- Mobile UA variants included
- Custom UA support

### 2. Session Fingerprint Management
- Generates realistic browser fingerprint profiles
- Canvas fingerprint seeding
- WebGL renderer spoofing
- Accept-Language header pools
- Varies all headers consistently per session

### 3. Anti-Bot Bypass Patterns
- Automatic retry with new fingerprint on 403/429
- Respects robots.txt when possible
- Configurable delay between requests
- Request ordering randomization
- TLS fingerprint normalization

### 4. Client Builder
```rust
let client = StealthClient::builder()
    .user_agent_pool(true)        // use built-in pool
    .fingerprint_session(true)   // persistent fingerprint
    .delay(Duration::from_millis(500))
    .respect_robots_txt(true)
    .build();
```

### 5. Integration with reqwest
- Works as a reqwest middleware/wrapper
- Minimal API: `client.get(url).send()`
- Full reqwest Request builder support

## Public API

```rust
// Main entry point
pub struct StealthClient { ... }

impl StealthClient {
    pub fn builder() -> StealthClientBuilder
    pub fn get(&self, url: &str) -> RequestBuilder
    pub fn post(&self, url: &str) -> RequestBuilder
    pub fn request(&self, method: Method, url: &str) -> RequestBuilder
}

// Builder
pub struct StealthClientBuilder {
    pub fn user_agents(mut self, ua: Vec<String>) -> Self
    pub fn user_agent_pool(mut self, enable: bool) -> Self
    pub fn fingerprint_session(mut self, enable: bool) -> Self
    pub fn delay(mut self, d: Duration) -> Self
    pub fn respect_robots_txt(mut self, enable: bool) -> Self
    pub fn max_retries(mut self, n: usize) -> Self
    pub fn build(self) -> Result<StealthClient, StealthError>
}

// Types
pub struct Fingerprint { ... }
pub struct Session { ... }

impl Session {
    pub fn new() -> Self
    pub fn fingerprint(&self) -> &Fingerprint
    pub fn apply_to_request(&self, req: &mut Request)
}
```

## Tech Stack

- Rust (2021 edition)
- reqwest (async HTTP)
- tokio (async runtime)
- ureq (optional sync support)
- serde, serde_json (config)
- rand (randomization)
- url (URL parsing)
- webbrowser (fingerprint generation helpers)
- Servo canvas for canvas fingerprinting

## Project structure

```
src/
  lib.rs          — public API
  client.rs       — StealthClient implementation
  builder.rs      — builder pattern
  fingerprint.rs — browser fingerprint generation
  user_agent.rs  — UA pool management
  headers.rs     — header manipulation
  delay.rs       — rate limiting
  robots.rs      — robots.txt parser
  error.rs       — error types
  sync_client.rs — synchronous wrapper
Cargo.toml
LICENSE
README.md
```

## Build success criteria

1. `cargo build --release` completes without errors
2. `cargo test` passes
3. `cargo clippy` has no warnings
4. Public API matches spec above
5. Demo binary at `examples/demo.rs` shows usage

## Status

Cycle 1 — Initial implementation