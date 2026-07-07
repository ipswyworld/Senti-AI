//! File: platform/chronos/src/clock.rs
//!
//! The canonical UTC clock. Per the Chronos design principle:
//! - Store: UTC, always.
//! - Display: localized time, always.
//!
//! Every service in Senti that needs "now" calls through Chronos rather
//! than calling `chrono::Utc::now()` or any system clock directly. This
//! keeps time handling centralized, consistent across regions, and
//! mockable in tests (see Chronos::with_fixed_clock in lib.rs for the
//! test-time-injection pattern used by formulas and missions that need
//! deterministic, reproducible test runs).

use chrono::{DateTime, Utc};

/// Returns the current instant in UTC. This is the ONLY function in the
/// entire Senti codebase that should call the underlying system clock
/// directly — every other piece of code should go through
/// `Chronos::utc_now()` (see lib.rs) so the clock source can be swapped
/// for a fixed/mocked clock during testing or replay.
pub fn system_utc_now() -> DateTime<Utc> {
    Utc::now()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn system_clock_returns_a_utc_timestamp() {
        let now = system_utc_now();
        // Sanity check only — we cannot assert an exact value for "now",
        // but we can assert it is not the Unix epoch (i.e. the clock is
        // actually reading real time, not returning a default/zero value).
        assert!(now.timestamp() > 0);
    }
}
