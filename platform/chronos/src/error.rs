//! File: platform/chronos/src/error.rs
//!
//! Error types for the Chronos Engine. Every fallible Chronos operation
//! returns Result<_, ChronosError> — never panics on bad input, per the
//! same validation discipline used throughout the FEE.

use thiserror::Error;

#[derive(Debug, Error, PartialEq, Eq, Clone)]
pub enum ChronosError {
    #[error("invalid IANA timezone identifier: {0}")]
    InvalidTimezone(String),

    #[error("unknown market identifier: {0}")]
    UnknownMarket(String),

    #[error("invalid date range: start {0} is after end {1}")]
    InvalidRange(String, String),

    #[error("invalid country code: {0} (expected ISO 3166-1 alpha-2)")]
    InvalidCountryCode(String),

    #[error("calendar error: {0}")]
    CalendarError(String),
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn error_messages_are_human_readable() {
        let err = ChronosError::InvalidTimezone("Not/A/Zone".to_string());
        assert_eq!(
            err.to_string(),
            "invalid IANA timezone identifier: Not/A/Zone"
        );
    }
}
