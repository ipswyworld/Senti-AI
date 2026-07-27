// core/src/resilience.rs
//
// Shared outbound-call resilience helpers for payment-rail integrations (M-Pesa, MTN MoMo,
// Airtel Money). Real gap this closes: audited these three clients directly - the OAuth
// token fetch in each already had a 15s timeout, but every actual payment-action call (STK
// push, B2C, status checks, collections, transfers) used a bare `reqwest::Client::new()` with
// no timeout at all, and there was no retry or circuit-breaker mechanism anywhere in the
// workspace for any outbound integration. A hung connection on a payment call could block a
// request thread indefinitely with real customer funds involved.
//
// Deliberately dependency-free: no retry/circuit-breaker crate exists in this workspace, and
// this project's standing constraint is to verify Rust changes by direct read rather than
// `cargo build`/`cargo check`, so this stays to plain std/tokio/reqwest primitives rather than
// pulling in an unverified new dependency.

use std::sync::atomic::{AtomicI64, AtomicU32, Ordering};
use std::time::Duration;

/// Default timeout for outbound payment-rail HTTP calls. Matches the timeout already used on
/// the OAuth-token-fetch call in payments.rs/momo.rs/airtel_money.rs, rather than inventing a
/// new number.
pub const DEFAULT_TIMEOUT: Duration = Duration::from_secs(15);

/// Builds a `reqwest::Client` with the standard outbound timeout applied. Replaces the several
/// `reqwest::Client::new()` call sites that had no timeout configured at all.
pub fn resilient_client() -> Result<reqwest::Client, String> {
    reqwest::Client::builder()
        .timeout(DEFAULT_TIMEOUT)
        .build()
        .map_err(|e| e.to_string())
}

/// Minimal circuit breaker: opens after `failure_threshold` consecutive failures, stays open
/// for `open_duration`, then allows calls again (a success closes it; a failure re-opens it for
/// the same duration). Deliberately process-local (not shared across horizontally-scaled
/// instances) and dependency-free - sufficient for what this closes: stop hammering a
/// known-down payment provider with full request volume on every incoming user request, not a
/// distributed rate-limiting guarantee.
pub struct CircuitBreaker {
    consecutive_failures: AtomicU32,
    opened_until_millis: AtomicI64,
    failure_threshold: u32,
    open_duration_millis: i64,
}

impl CircuitBreaker {
    pub const fn new(failure_threshold: u32, open_duration: Duration) -> Self {
        CircuitBreaker {
            consecutive_failures: AtomicU32::new(0),
            opened_until_millis: AtomicI64::new(0),
            failure_threshold,
            open_duration_millis: open_duration.as_millis() as i64,
        }
    }

    fn now_millis() -> i64 {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_millis() as i64)
            .unwrap_or(0)
    }

    /// True if the breaker is currently open (calls should be short-circuited rather than
    /// attempted against a provider already known to be failing).
    pub fn is_open(&self) -> bool {
        self.opened_until_millis.load(Ordering::Relaxed) > Self::now_millis()
    }

    pub fn record_success(&self) {
        self.consecutive_failures.store(0, Ordering::Relaxed);
        self.opened_until_millis.store(0, Ordering::Relaxed);
    }

    pub fn record_failure(&self) {
        let failures = self.consecutive_failures.fetch_add(1, Ordering::Relaxed) + 1;
        if failures >= self.failure_threshold {
            self.opened_until_millis
                .store(Self::now_millis() + self.open_duration_millis, Ordering::Relaxed);
        }
    }
}
