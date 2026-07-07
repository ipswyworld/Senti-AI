//! File: platform/chronos/src/holidays/common.rs
//!
//! Common calculations and utilities for calendars, such as Gregorian Easter.

use chrono::{NaiveDate, Datelike};

/// Calculates the date of Easter Sunday for the given year using the Meeus/Jones/Butcher algorithm.
pub fn easter_sunday(year: i32) -> NaiveDate {
    let a = year % 19;
    let b = year / 100;
    let c = year % 100;
    let d = b / 4;
    let e = b % 4;
    let f = (b + 8) / 25;
    let g = (b - f + 1) / 3;
    let h = (19 * a + b - d - g + 15) % 30;
    let i = c / 4;
    let k = c % 4;
    let l = (32 + 2 * e + 2 * i - h - k) % 7;
    let m = (a + 11 * h + 22 * l) / 451;
    let month = (h + l - 7 * m + 114) / 31;
    let day = ((h + l - 7 * m + 114) % 31) + 1;
    NaiveDate::from_ymd_opt(year, month as u32, day as u32).expect("Invalid Gregorian date computed for Easter")
}

/// Helper to check if a date falls on a weekend (Saturday or Sunday).
pub fn is_weekend(date: NaiveDate) -> bool {
    matches!(date.weekday(), chrono::Weekday::Sat | chrono::Weekday::Sun)
}

/// If a holiday falls on a Sunday, it is observed on the following Monday.
pub fn observe_sunday_holiday_on_monday(date: NaiveDate) -> NaiveDate {
    if date.weekday() == chrono::Weekday::Sun {
        date + chrono::Duration::days(1)
    } else {
        date
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_easter_dates() {
        // Easter Sunday 2026: April 5
        assert_eq!(easter_sunday(2026), NaiveDate::from_ymd_opt(2026, 4, 5).unwrap());
        // Easter Sunday 2025: April 20
        assert_eq!(easter_sunday(2025), NaiveDate::from_ymd_opt(2025, 4, 20).unwrap());
    }
}
