//! File: platform/chronos/src/timezone.rs
//!
//! Timezone conversion and database engine for Chronos.
//! Uses the complete IANA database via `chrono-tz`.

use chrono::{DateTime, Utc, FixedOffset, NaiveDateTime, TimeZone, Offset};
use chrono_tz::{Tz, TZ_VARIANTS, OffsetComponents};
use std::str::FromStr;
use crate::error::ChronosError;

/// Convert a UTC DateTime to a named IANA timezone.
pub fn to_timezone(utc: DateTime<Utc>, tz: &str) -> Result<DateTime<FixedOffset>, ChronosError> {
    let parsed_tz = Tz::from_str(tz).map_err(|_| ChronosError::InvalidTimezone(tz.to_string()))?;
    let offset = parsed_tz.offset_from_utc_datetime(&utc.naive_utc());
    let fixed_offset = offset.fix();
    Ok(utc.with_timezone(&fixed_offset))
}

/// Convert a local DateTime in a named IANA timezone back to UTC.
pub fn to_utc(local: NaiveDateTime, tz: &str) -> Result<DateTime<Utc>, ChronosError> {
    let parsed_tz = Tz::from_str(tz).map_err(|_| ChronosError::InvalidTimezone(tz.to_string()))?;
    match parsed_tz.from_local_datetime(&local) {
        chrono::LocalResult::Single(dt) => Ok(dt.with_timezone(&Utc)),
        chrono::LocalResult::Ambiguous(dt1, _) => {
            // Default to the first (earlier) option on fold-back
            Ok(dt1.with_timezone(&Utc))
        }
        chrono::LocalResult::None => {
            // During transition gap, return error
            Err(ChronosError::InvalidRange(
                local.to_string(),
                format!("Non-existent local time in timezone {}", tz)
            ))
        }
    }
}

/// Get the UTC offset for a named timezone at a specific UTC instant (DST-aware).
pub fn utc_offset_at(tz: &str, utc: DateTime<Utc>) -> Result<FixedOffset, ChronosError> {
    let parsed_tz = Tz::from_str(tz).map_err(|_| ChronosError::InvalidTimezone(tz.to_string()))?;
    let offset = parsed_tz.offset_from_utc_datetime(&utc.naive_utc());
    Ok(offset.fix())
}

/// Returns true if DST is currently active for the given timezone.
pub fn is_dst(tz: &str, utc: DateTime<Utc>) -> Result<bool, ChronosError> {
    let parsed_tz = Tz::from_str(tz).map_err(|_| ChronosError::InvalidTimezone(tz.to_string()))?;
    let offset = parsed_tz.offset_from_utc_datetime(&utc.naive_utc());
    Ok(offset.dst_offset().num_seconds() != 0)
}

/// Returns true if the IANA timezone identifier is valid.
pub fn timezone_exists(tz: &str) -> bool {
    Tz::from_str(tz).is_ok()
}

/// Returns a canonical list of all supported IANA timezone identifiers.
pub fn list_timezones() -> Vec<&'static str> {
    TZ_VARIANTS.iter().map(|tz| tz.name()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;

    #[test]
    fn test_to_timezone_nairobi() {
        let utc = Utc.with_ymd_and_hms(2026, 7, 1, 12, 0, 0).unwrap();
        let localized = to_timezone(utc, "Africa/Nairobi").unwrap();
        assert_eq!(localized.offset().local_minus_utc(), 3 * 3600); // Nairobi is UTC+3
    }

    #[test]
    fn test_to_timezone_new_york_dst() {
        // July 1 (EDT: UTC-4)
        let utc_summer = Utc.with_ymd_and_hms(2026, 7, 1, 12, 0, 0).unwrap();
        let localized_summer = to_timezone(utc_summer, "America/New_York").unwrap();
        assert_eq!(localized_summer.offset().local_minus_utc(), -4 * 3600);
        assert!(is_dst("America/New_York", utc_summer).unwrap());

        // Jan 1 (EST: UTC-5)
        let utc_winter = Utc.with_ymd_and_hms(2026, 1, 1, 12, 0, 0).unwrap();
        let localized_winter = to_timezone(utc_winter, "America/New_York").unwrap();
        assert_eq!(localized_winter.offset().local_minus_utc(), -5 * 3600);
        assert!(!is_dst("America/New_York", utc_winter).unwrap());
    }

    #[test]
    fn test_to_utc() {
        let local = NaiveDateTime::parse_from_str("2026-07-01 15:00:00", "%Y-%m-%d %H:%M:%S").unwrap();
        let utc = to_utc(local, "Africa/Nairobi").unwrap();
        assert_eq!(utc.timestamp(), Utc.with_ymd_and_hms(2026, 7, 1, 12, 0, 0).unwrap().timestamp());
    }

    #[test]
    fn test_invalid_timezone() {
        let utc = Utc::now();
        assert!(to_timezone(utc, "Not/A/Zone").is_err());
        assert!(!timezone_exists("Not/A/Zone"));
    }

    #[test]
    fn test_list_timezones() {
        let tzs = list_timezones();
        assert!(tzs.contains(&"Africa/Nairobi"));
        assert!(tzs.contains(&"America/New_York"));
    }
}
