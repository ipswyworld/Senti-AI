//! File: platform/chronos/src/organization.rs
//!
//! Organization Clock & Temporal Policy.
//! Manages timezone-specific operational rules, business hours, and transaction cutoff policies.

use chrono::{DateTime, Utc, FixedOffset, NaiveTime, NaiveDate};
use serde::{Serialize, Deserialize};
use crate::error::ChronosError;
use crate::timezone;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OrganizationClock {
    pub timezone: String,
    pub business_hours_start: NaiveTime,
    pub business_hours_end: NaiveTime,
    pub cutoff_time: NaiveTime,
}

impl OrganizationClock {
    /// Creates a new OrganizationClock configuration, validating the timezone string.
    pub fn new(
        tz_str: &str,
        business_hours_start: NaiveTime,
        business_hours_end: NaiveTime,
        cutoff_time: NaiveTime,
    ) -> Result<Self, ChronosError> {
        // Validate timezone
        let _ = timezone::to_timezone(Utc::now(), tz_str)?;
        Ok(Self {
            timezone: tz_str.to_string(),
            business_hours_start,
            business_hours_end,
            cutoff_time,
        })
    }

    /// Converts a UTC time to the organization's local timezone.
    pub fn local_time(&self, utc: DateTime<Utc>) -> Result<DateTime<FixedOffset>, ChronosError> {
        timezone::to_timezone(utc, &self.timezone)
    }

    /// Checks if a UTC time is within organization business hours (and on a business day).
    pub fn is_business_hours(&self, utc: DateTime<Utc>, calendar_code: &str) -> Result<bool, ChronosError> {
        let local = self.local_time(utc)?;
        let local_date = local.date_naive();
        let local_time = local.time();

        // Check if today is a business day (using the global calendar registry via Chronos)
        let is_bd = crate::Chronos.is_business_day(local_date, calendar_code)?;
        if !is_bd {
            return Ok(false);
        }

        // Check if within business hours
        Ok(local_time >= self.business_hours_start && local_time < self.business_hours_end)
    }

    /// Returns the effective processing date (posting date) for a transaction initiated at a given UTC time.
    /// If the time is past the organization's cutoff time, or falls on a non-business day,
    /// the transaction rolls to the next business day.
    pub fn processing_date(&self, utc: DateTime<Utc>, calendar_code: &str) -> Result<NaiveDate, ChronosError> {
        let local = self.local_time(utc)?;
        let local_date = local.date_naive();
        let local_time = local.time();

        let mut candidate = local_date;
        if local_time >= self.cutoff_time {
            // Cut-off exceeded, must roll to next day first
            candidate = candidate + chrono::Duration::days(1);
        }

        // Now roll forward until we find a business day
        while !crate::Chronos.is_business_day(candidate, calendar_code)? {
            candidate = candidate + chrono::Duration::days(1);
        }

        Ok(candidate)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;

    #[test]
    fn test_organization_clock_business_hours() {
        let start = NaiveTime::from_hms_opt(8, 0, 0).unwrap();
        let end = NaiveTime::from_hms_opt(17, 0, 0).unwrap();
        let cutoff = NaiveTime::from_hms_opt(15, 30, 0).unwrap();

        // Nairobi timezone
        let clock = OrganizationClock::new("Africa/Nairobi", start, end, cutoff).unwrap();

        // July 2, 2026 is a Thursday.
        // 10:00 AM Nairobi time -> 7:00 AM UTC
        let utc_time = Utc.with_ymd_and_hms(2026, 7, 2, 7, 0, 0).unwrap();
        assert!(clock.is_business_hours(utc_time, "KE").unwrap());

        // 6:00 PM Nairobi time -> 3:00 PM UTC (after business hours)
        let utc_time_evening = Utc.with_ymd_and_hms(2026, 7, 2, 15, 0, 0).unwrap();
        assert!(!clock.is_business_hours(utc_time_evening, "KE").unwrap());

        // Nairobi weekend (July 4, 2026 is a Saturday)
        let utc_time_weekend = Utc.with_ymd_and_hms(2026, 7, 4, 10, 0, 0).unwrap();
        assert!(!clock.is_business_hours(utc_time_weekend, "KE").unwrap());
    }

    #[test]
    fn test_processing_date_cutoff() {
        let start = NaiveTime::from_hms_opt(8, 0, 0).unwrap();
        let end = NaiveTime::from_hms_opt(17, 0, 0).unwrap();
        let cutoff = NaiveTime::from_hms_opt(15, 30, 0).unwrap();

        let clock = OrganizationClock::new("Africa/Nairobi", start, end, cutoff).unwrap();

        // July 2, 2026 (Thursday)
        // 2:00 PM Nairobi time (11:00 AM UTC) -> before cutoff -> processing date is July 2
        let utc_before = Utc.with_ymd_and_hms(2026, 7, 2, 11, 0, 0).unwrap();
        assert_eq!(
            clock.processing_date(utc_before, "KE").unwrap(),
            NaiveDate::from_ymd_opt(2026, 7, 2).unwrap()
        );

        // 4:00 PM Nairobi time (1:00 PM UTC) -> after cutoff -> rolls to next day.
        // Next day is July 3, 2026 (Friday), which is a business day -> processing date is July 3
        let utc_after = Utc.with_ymd_and_hms(2026, 7, 2, 13, 0, 0).unwrap();
        assert_eq!(
            clock.processing_date(utc_after, "KE").unwrap(),
            NaiveDate::from_ymd_opt(2026, 7, 3).unwrap()
        );

        // July 3, 2026 (Friday) 4:00 PM Nairobi time -> after cutoff -> rolls to next day.
        // Next day is July 4 (Saturday - weekend) -> rolls to July 5 (Sunday - weekend) -> rolls to July 6 (Monday - business day)
        let utc_friday_after = Utc.with_ymd_and_hms(2026, 7, 3, 13, 0, 0).unwrap();
        assert_eq!(
            clock.processing_date(utc_friday_after, "KE").unwrap(),
            NaiveDate::from_ymd_opt(2026, 7, 6).unwrap()
        );
    }
}
