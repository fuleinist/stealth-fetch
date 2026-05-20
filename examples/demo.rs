//! Demo: Basic usage of stealth-fetch
//! 
//! Run with: cargo run --example demo

use stealth_fetch::{StealthClient, StealthError};
use std::time::Duration;

#[tokio::main]
async fn main() -> Result<(), StealthError> {
    println!("=== stealth-fetch demo ===\n");

    // Build a stealth client with custom settings
    let client = StealthClient::builder()
        .user_agent_pool(true)
        .fingerprint_session(true)
        .delay_random(Duration::from_millis(500), Duration::from_millis(1500))
        .max_retries(3)
        .build()?;

    println!("Client configured with:");
    println!("  - User agent pool");
    println!("  - Fingerprint: {:?}", client.fingerprint());
    println!();

    // Example 1: Simple GET request
    println!("Making request to https://httpbin.org/get ...");
    match client.get("https://httpbin.org/get").await {
        Ok(response) => {
            println!("Response status: {}", response.status());
            if let Ok(body) = response.text().await {
                let preview = if body.len() > 200 {
                    format!("{}...", &body[..200])
                } else {
                    body
                };
                println!("Body preview: {}", preview);
            }
        }
        Err(e) => {
            println!("Request failed: {}", e);
        }
    }

    println!();

    // Example 2: GET with different endpoint
    println!("Making request to https://httpbin.org/headers ...");
    match client.get("https://httpbin.org/headers").await {
        Ok(response) => {
            println!("Response status: {}", response.status());
            if let Ok(body) = response.text().await {
                println!("Headers received: {}", body);
            }
        }
        Err(e) => {
            println!("Request failed: {}", e);
        }
    }

    println!();

    // Example 3: Rotate fingerprint and show new UA
    println!("Rotating fingerprint...");
    client.rotate_fingerprint();
    let new_fp = client.fingerprint();
    let new_ua = client.next_ua();
    println!("New fingerprint: {:?}", new_fp);
    println!("Next UA: {}", new_ua);

    println!("\n=== Demo complete ===");
    Ok(())
}