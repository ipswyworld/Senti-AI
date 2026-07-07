//! File: platform/chronos/src/day_counts.rs
//!
//! Day count conventions for financial calculations (accrued interest, pricing).
//! Implementations for Thirty360 (US/ISDA & European), ActualActual, Actual360, Actual365.

use chrono::{NaiveDate, Datelike};
use serde::{Serialize, Deserialize};
use crate::error::ChronosError;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum DayCount {
    Thirty360,          // 30/360 US / ISDA
    Thirty360European,  // 30E/360
    ActualActual,       // Act/Act ISDA
    Actual360,          // Act/360
    Actual365,          // Act/365 Fixed
}

impl DayCount {
    /// Calculate the number of days between two dates under the specified convention.
    pub fn days_between(&self, from: NaiveDate, to: NaiveDate) -> i32 {
        match self {
            DayCount::Thirty360 => {
                let mut d1 = from.day() as i32;
                let m1 = from.month() as i32;
                let y1 = from.year() as i32;
                let mut d2 = to.day() as i32;
                let m2 = to.month() as i32;
                let y2 = to.year() as i32;

                if d1 == 31 {
                    d1 = 30;
                }
                if d2 == 31 && d1 >= 30 {
                    d2 = 30;
                }
                360 * (y2 - y1) + 30 * (m2 - m1) + (d2 - d1)
            }
            DayCount::Thirty360European => {
                let mut d1 = from.day() as i32;
                let m1 = from.month() as i32;
                let y1 = from.year() as i32;
                let mut d2 = to.day() as i32;
                let m2 = to.month() as i32;
                let y2 = to.year() as i32;

                if d1 == 31 {
                    d1 = 30;
                }
                if d2 == 31 {
                    d2 = 30;
                }
                360 * (y2 - y1) + 30 * (m2 - m1) + (d2 - d1)
            }
            DayCount::ActualActual | DayCount::Actual360 | DayCount::Actual365 => {
                (to - from).num_days() as i32
            }
        }
    }

    /// Calculate the year fraction between two dates under the specified convention.
    pub fn year_fraction(&self, from: NaiveDate, to: NaiveDate) -> Result<f64, ChronosError> {
        if from > to {
            // Symmetrical handling for negative ranges
            return Ok(-self.year_fraction(to, from)?);
        }

        match self {
            DayCount::Thirty360 | DayCount::Thirty360European => {
                let days = self.days_between(from, to);
                Ok(days as f64 / 360.0)
            }
            DayCount::Actual360 => {
                let days = self.days_between(from, to);
                Ok(days as f64 / 360.0)
            }
            DayCount::Actual365 => {
                let days = self.days_between(from, to);
                Ok(days as f64 / 365.0)
            }
            DayCount::ActualActual => {
                if from == to {
                    return Ok(0.0);
                }
                let y1 = from.year();
                let y2 = to.year();

                if y1 == y2 {
                    let days_in_y1 = if is_leap_year(y1) { 366.0 } else { 365.0 };
                    let days = (to - from).num_days() as f64;
                    Ok(days / days_in_y1)
                } else {
                    let days_in_y1 = if is_leap_year(y1) { 366.0 } else { 365.0 };
                    let days_in_y2 = if is_leap_year(y2) { 366.0 } else { 365.0 };

                    let start_of_next_year = NaiveDate::from_ymd_opt(y1 + 1, 1, 1).unwrap();
                    let start_of_last_year = NaiveDate::from_ymd_opt(y2, 1, 1).unwrap();

                    let y1_days = (start_of_next_year - from).num_days() as f64;
                    let y2_days = (to - start_of_last_year).num_days() as f64;

                    let y1_fraction = y1_days / days_in_y1;
                    let y2_fraction = y2_days / days_in_y2;
                    let full_years = (y2 - y1 - 1) as f64;

                    Ok(y1_fraction + full_years + y2_fraction)
                }
            }
        }
    }
}

fn is_leap_year(year: i32) -> bool {
    (year % 4 == 0 && year % 100 != 0) || (year % 400 == 0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_thirty360_us() {
        let from = NaiveDate::from_ymd_opt(2020, 1, 15).unwrap();
        let to = NaiveDate::from_ymd_opt(2020, 2, 15).unwrap();
        assert_eq!(DayCount::Thirty360.days_between(from, to), 30);
        assert_eq!(DayCount::Thirty360.year_fraction(from, to).unwrap(), 30.0 / 360.0);

        let from2 = NaiveDate::from_ymd_opt(2020, 1, 31).unwrap();
        let to2 = NaiveDate::from_ymd_opt(2020, 2, 28).unwrap();
        // under Thirty360 (US), from2 (31st) becomes 30th. to2 is 28th.
        // days = 360*(0) + 30*(1) + (28 - 30) = 28.
        assert_eq!(DayCount::Thirty360.days_between(from2, to2), 28);
    }

    #[test]
    fn test_actual_actual() {
        let from = NaiveDate::from_ymd_opt(2019, 12, 15).unwrap();
        let to = NaiveDate::from_ymd_opt(2020, 1, 15).unwrap();
        // spans 2019 (not leap) and 2020 (leap).
        // 2019 part: 15-Dec to 31-Dec = 17 days. fraction = 17 / 365.
        // 2020 part: 01-Jan to 15-Jan = 14 days. fraction = 14 / 366.
        let expected = (17.0 / 365.0) + (14.0 / 366.0);
        let actual = DayCount::ActualActual.year_fraction(from, to).unwrap();
        assert!((actual - expected).abs() < 1e-9);
    }

    #[test]
    fn test_actual_360_365() {
        let from = NaiveDate::from_ymd_opt(2020, 1, 1).unwrap();
        let to = NaiveDate::from_ymd_opt(2020, 2, 1).unwrap();
        let diff = (to - from).num_days();
        assert_eq!(DayCount::Actual360.days_between(from, to), diff as i32);
        assert_eq!(DayCount::Actual365.days_between(from, to), diff as i32);
        assert_eq!(DayCount::Actual360.year_fraction(from, to).unwrap(), diff as f64 / 360.0);
        assert_eq!(DayCount::Actual365.year_fraction(from, to).unwrap(), diff as f64 / 365.0);
    }
}
