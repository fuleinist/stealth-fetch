//! Sync demo: Synchronous usage of stealth-fetch
//! 
//! Run with: cargo run --example sync_demo --features sync

use stealth_fetch::sync_client::SyncStealthClient;
use stealth_fetch::StealthError;

#[cfg(feature = "sync")]
fn main() {
    println!("=== stealth-fetch sync demo ===\n");

    let mut client = SyncStealthClient::new(None);
    println!("User agent: {}", client.user_agent);

    println!("\nMaking request to https://httpbin.org/get ...");
    match client.get("https://httpbin.org/get") {
        Ok(body) => {
            let preview = if body.len() > 200 {
                format!("{}...", &body[..200])
            } else {
                body
            };
            println!("Response: {}", preview);
        }
        Err(e) => {
            println!("Request failed: {}", e);
        }
    }

    println!("\nRotating...");
    client.rotate();
    client.next_ua();

    println!("\n=== Demo complete ===");
}

#[cfg(not(feature = "sync"))]
fn main() {
    println!("Sync feature not enabled. Run with --features sync");
}