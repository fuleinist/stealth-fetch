//! Rate limiting and delay management

use rand::Rng;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

/// Delay strategy for requests
#[derive(Clone, Debug)]
pub enum DelayStrategy {
    /// Fixed delay between requests
    Fixed(Duration),
    /// Random delay in range [min, max]
    Random { min: Duration, max: Duration },
    /// Exponential backoff on retries
    Exponential { base: Duration, max: Duration },
}

impl Default for DelayStrategy {
    fn default() -> Self {
        DelayStrategy::Random {
            min: Duration::from_millis(300),
            max: Duration::from_millis(1500),
        }
    }
}

impl DelayStrategy {
    /// Get the delay for the next request
    pub fn next_delay(&self, retry_count: usize) -> Duration {
        match self {
            DelayStrategy::Fixed(d) => *d,
            DelayStrategy::Random { min, max } => {
                let mut rng = rand::thread_rng();
                let range_ms = max.as_millis() as u64 - min.as_millis() as u64;
                *min + Duration::from_millis(rng.gen_range(0..=range_ms))
            }
            DelayStrategy::Exponential { base, max } => {
                let base_ms = base.as_millis() as u64;
                let delay_ms = base_ms * 2_u64.pow(retry_count as u32);
                if delay_ms > max.as_millis() as u64 {
                    *max
                } else {
                    Duration::from_millis(delay_ms)
                }
            }
        }
    }
}

/// Simple semaphore for concurrency limiting
#[derive(Debug)]
pub struct ConcurrencyLimiter {
    current: AtomicUsize,
    max: usize,
}

impl ConcurrencyLimiter {
    pub fn new(max: usize) -> Self {
        Self {
            current: AtomicUsize::new(0),
            max,
        }
    }

    pub fn acquire(&self) -> ConcurrencyGuard {
        while self.current.load(Ordering::Acquire) >= self.max {
            std::hint::spin_loop();
        }
        self.current.fetch_add(1, Ordering::AcqRel);
        ConcurrencyGuard { limiter: self }
    }
}

impl Clone for ConcurrencyLimiter {
    fn clone(&self) -> Self {
        Self {
            current: AtomicUsize::new(self.current.load(Ordering::Relaxed)),
            max: self.max,
        }
    }
}

pub struct ConcurrencyGuard<'a> {
    limiter: &'a ConcurrencyLimiter,
}

impl<'a> Drop for ConcurrencyGuard<'a> {
    fn drop(&mut self) {
        self.limiter.current.fetch_sub(1, Ordering::AcqRel);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_fixed_delay() {
        let strategy = DelayStrategy::Fixed(Duration::from_secs(1));
        assert_eq!(strategy.next_delay(0), Duration::from_secs(1));
    }

    #[test]
    fn test_random_delay_range() {
        let strategy = DelayStrategy::Random {
            min: Duration::from_millis(100),
            max: Duration::from_millis(200),
        };
        for _ in 0..100 {
            let d = strategy.next_delay(0);
            assert!(d >= Duration::from_millis(100));
            assert!(d <= Duration::from_millis(200));
        }
    }

    #[test]
    fn test_exponential_backoff() {
        let strategy = DelayStrategy::Exponential {
            base: Duration::from_secs(1),
            max: Duration::from_secs(10),
        };
        assert_eq!(strategy.next_delay(0), Duration::from_secs(1));
        assert_eq!(strategy.next_delay(1), Duration::from_secs(2));
        assert_eq!(strategy.next_delay(2), Duration::from_secs(4));
        // Capped at max
        assert_eq!(strategy.next_delay(10), Duration::from_secs(10));
    }
}