//! Robots.txt parser and checker
//! 
//! Lightweight robots.txt parser for respecting crawler directives.

use std::time::{Duration, Instant};

const DEFAULT_REQUEST_DELAY: Duration = Duration::from_millis(500);

/// A single robots.txt rule
#[derive(Clone, Debug)]
struct Rule {
    pattern: String,
    disallowed: bool,
}

/// Parsed robots.txt content
#[derive(Clone, Debug, Default)]
pub struct RobotsTxt {
    rules: Vec<Rule>,
    crawl_delay: Option<Duration>,
    sitemap: Vec<String>,
}

impl RobotsTxt {
    /// Parse robots.txt content from string
    pub fn parse(content: &str) -> Self {
        let mut rules = Vec::new();
        let mut crawl_delay = None;
        let mut sitemap = Vec::new();
        let mut current_user_agent: Option<String> = None;

        for line in content.lines() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }

            if let Some((key, value)) = line.split_once(':') {
                let key = key.trim().to_lowercase();
                let value = value.trim();

                match key.as_str() {
                    "user-agent" => {
                        current_user_agent = Some(value.to_lowercase());
                    }
                    "disallow" => {
                        if let Some(_ua) = current_user_agent.take() {
                            rules.push(Rule {
                                pattern: value.to_string(),
                                disallowed: true,
                            });
                        }
                    }
                    "allow" => {
                        if let Some(_ua) = current_user_agent.take() {
                            rules.push(Rule {
                                pattern: value.to_string(),
                                disallowed: false,
                            });
                        }
                    }
                    "crawl-delay" => {
                        if let Ok(delay) = value.parse::<f64>() {
                            crawl_delay = Some(Duration::from_secs_f64(delay));
                        }
                    }
                    "sitemap" => {
                        sitemap.push(value.to_string());
                    }
                    _ => {}
                }
            }
        }

        Self {
            rules,
            crawl_delay,
            sitemap,
        }
    }

    /// Check if a URL path is allowed
    pub fn is_allowed(&self, url_path: &str) -> bool {
        for rule in &self.rules {
            if pattern_matches(&rule.pattern, url_path) {
                return !rule.disallowed;
            }
        }
        true // default allow
    }

    /// Get recommended crawl delay
    pub fn crawl_delay(&self) -> Option<Duration> {
        self.crawl_delay.or(Some(DEFAULT_REQUEST_DELAY))
    }
}

/// Simple pattern matching for robots.txt rules
fn pattern_matches(pattern: &str, path: &str) -> bool {
    if pattern.is_empty() {
        return false;
    }
    
    // Handle wildcards
    if pattern == "/" {
        return true;
    }
    
    if pattern.ends_with('$') {
        let pattern = &pattern[..pattern.len() - 1];
        return path == pattern;
    }
    
    if pattern.contains('*') {
        let regex_pattern = pattern.replace("*", ".*");
        return path.starts_with(&regex_pattern.replace(".*", ""));
    }
    
    path.starts_with(pattern)
}

/// Simple in-memory rate limiter using tokio async mutex for interior mutability
#[derive(Clone, Debug)]
pub struct RateLimiter {
    last_request: std::sync::Arc<std::sync::atomic::AtomicU64>,
    delay: Duration,
}

impl RateLimiter {
    pub fn new(delay: Duration) -> Self {
        Self {
            last_request: std::sync::Arc::new(
                std::sync::atomic::AtomicU64::new(0)
            ),
            delay,
        }
    }

    /// Wait if necessary before making another request
    pub async fn wait_before_request(&self) {
        let now = Instant::now();
        let now_nanos = now.elapsed().as_nanos() as u64;
        
        let last = self.last_request.load(std::sync::atomic::Ordering::Relaxed);
        let elapsed = if last == 0 {
            Duration::ZERO
        } else {
            let elapsed_nanos = now_nanos.saturating_sub(last);
            Duration::from_nanos(elapsed_nanos as u64)
        };
        
        if elapsed < self.delay {
            tokio::time::sleep(self.delay - elapsed).await;
        }
        
        let new_time = Instant::now().elapsed().as_nanos() as u64;
        self.last_request.store(new_time, std::sync::atomic::Ordering::Relaxed);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_robots_txt() {
        let content = r#"
User-agent: *
Disallow: /private/
Allow: /public/
Crawl-delay: 1

Sitemap: https://example.com/sitemap.xml
"#;
        let robots = RobotsTxt::parse(content);
        assert!(!robots.is_allowed("/private/"));
        assert!(robots.is_allowed("/public/"));
        assert_eq!(robots.crawl_delay(), Some(Duration::from_secs(1)));
    }

    #[test]
    fn test_pattern_matching() {
        let content = "User-agent: *\nDisallow: /api/*\n";
        let robots = RobotsTxt::parse(content);
        assert!(!robots.is_allowed("/api/users"));
        assert!(robots.is_allowed("/web/users"));
    }
}