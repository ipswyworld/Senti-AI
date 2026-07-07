//! File: platform/chronos/src/business_day.rs
//!
//! Business day calendar logic for Chronos.
//! Accounts for weekends and country-specific statutory public holidays.

use chrono::NaiveDate;
use crate::error::ChronosError;
use crate::custom_calendars::CalendarStore;

/// Returns true if the given date is a business day in the specified country or calendar (not a weekend, not a public holiday).
pub fn is_business_day(date: NaiveDate, country: &str) -> Result<bool, ChronosError> {
    crate::global_calendar_store().is_business_day(country, date)
}

/// Returns the next business day strictly after `from`.
pub fn next_business_day(from: NaiveDate, country: &str) -> Result<NaiveDate, ChronosError> {
    let mut current = from + chrono::Duration::days(1);
    loop {
        if is_business_day(current, country)? {
            return Ok(current);
        }
        current += chrono::Duration::days(1);
    }
}

/// Returns the previous business day strictly before `from`.
pub fn prev_business_day(from: NaiveDate, country: &str) -> Result<NaiveDate, ChronosError> {
    let mut current = from - chrono::Duration::days(1);
    loop {
        if is_business_day(current, country)? {
            return Ok(current);
        }
        current -= chrono::Duration::days(1);
    }
}

/// Adds `n` business days to `from` (n may be negative).
pub fn add_business_days(from: NaiveDate, n: i32, country: &str) -> Result<NaiveDate, ChronosError> {
    let mut current = from;
    let mut steps = n.abs();
    let step_dir = if n >= 0 { 1 } else { -1 };
    
    while steps > 0 {
        current = current + chrono::Duration::days(step_dir);
        if is_business_day(current, country)? {
            steps -= 1;
        }
    }
    Ok(current)
}

/// Counts business days between `from` (inclusive) and `to` (exclusive).
pub fn business_days_between(from: NaiveDate, to: NaiveDate, country: &str) -> Result<i64, ChronosError> {
    if from == to {
        return Ok(0);
    }
    
    if from > to {
        // Swap to calculate positive, then return negative
        let count = business_days_between(to, from, country)?;
        return Ok(-count);
    }
    
    let mut count = 0;
    let mut current = from;
    while current < to {
        if is_business_day(current, country)? {
            count += 1;
        }
        current += chrono::Duration::days(1);
    }
    Ok(count)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_is_business_day_kenya() {
        // Madaraka Day: June 1, 2026 (Monday) is a public holiday in KE
        let holiday = NaiveDate::from_ymd_opt(2026, 6, 1).unwrap();
        assert!(!is_business_day(holiday, "KE").unwrap());

        // June 2, 2026 (Tuesday) is a regular business day
        let business_day = NaiveDate::from_ymd_opt(2026, 6, 2).unwrap();
        assert!(is_business_day(business_day, "KE").unwrap());
        
        // Sunday is not a business day
        let sunday = NaiveDate::from_ymd_opt(2026, 5, 31).unwrap();
        assert!(!is_business_day(sunday, "KE").unwrap());
    }

    #[test]
    fn test_next_business_day_over_weekend() {
        // May 29, 2026 is a Friday. Next business day must be Monday June 1, 2026 (but wait, June 1 is a holiday in KE!)
        // So in Kenya, next business day from Friday May 29 should be Tuesday June 2!
        let friday = NaiveDate::from_ymd_opt(2026, 5, 29).unwrap();
        let next_bd_ke = next_business_day(friday, "KE").unwrap();
        assert_eq!(next_bd_ke, NaiveDate::from_ymd_opt(2026, 6, 2).unwrap());

        // In US (where June 1 is not a holiday), next business day from May 29 should be Monday June 1
        let next_bd_us = next_business_day(friday, "US").unwrap();
        assert_eq!(next_bd_us, NaiveDate::from_ymd_opt(2026, 6, 1).unwrap());
    }

    #[test]
    fn test_add_business_days() {
        let start = NaiveDate::from_ymd_opt(2026, 5, 29).unwrap(); // Friday
        // Add 2 business days in US -> Tuesday June 2
        let end_us = add_business_days(start, 2, "US").unwrap();
        assert_eq!(end_us, NaiveDate::from_ymd_opt(2026, 6, 2).unwrap());

        // Subtract 2 business days in US -> Wednesday May 27
        let sub_us = add_business_days(start, -2, "US").unwrap();
        assert_eq!(sub_us, NaiveDate::from_ymd_opt(2026, 5, 27).unwrap());
    }

    #[test]
    fn test_business_days_between() {
        let start = NaiveDate::from_ymd_opt(2026, 5, 29).unwrap(); // Friday
        let end = NaiveDate::from_ymd_opt(2026, 6, 3).unwrap(); // Wednesday
        // US business days: May 29 (Fri, inclusive), June 1 (Mon), June 2 (Tue) -> 3 business days
        let count_us = business_days_between(start, end, "US").unwrap();
        assert_eq!(count_us, 3);
    }
}
