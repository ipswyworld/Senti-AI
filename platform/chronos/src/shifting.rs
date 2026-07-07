//! File: platform/chronos/src/shifting.rs
//!
//! Business Day Shifting Conventions.
//! Supports Following, ModifiedFollowing, Preceding, ModifiedPreceding, and Unadjusted.

use chrono::{NaiveDate, Datelike};
use serde::{Serialize, Deserialize};
use crate::error::ChronosError;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum BusinessDayConvention {
    Following,
    ModifiedFollowing,
    Preceding,
    ModifiedPreceding,
    Unadjusted,
}

impl BusinessDayConvention {
    /// Adjusts the date using the specified country business day rules.
    pub fn adjust(&self, date: NaiveDate, country: &str) -> Result<NaiveDate, ChronosError> {
        self.adjust_with(date, |d| crate::business_day::is_business_day(d, country))
    }

    /// Adjusts the date using a custom business day checker function.
    pub fn adjust_with<F>(&self, date: NaiveDate, mut is_business_day: F) -> Result<NaiveDate, ChronosError>
    where
        F: FnMut(NaiveDate) -> Result<bool, ChronosError>,
    {
        if is_business_day(date)? {
            return Ok(date);
        }

        match self {
            BusinessDayConvention::Unadjusted => Ok(date),
            BusinessDayConvention::Following => {
                let mut current = date + chrono::Duration::days(1);
                while !is_business_day(current)? {
                    current += chrono::Duration::days(1);
                }
                Ok(current)
            }
            BusinessDayConvention::Preceding => {
                let mut current = date - chrono::Duration::days(1);
                while !is_business_day(current)? {
                    current -= chrono::Duration::days(1);
                }
                Ok(current)
            }
            BusinessDayConvention::ModifiedFollowing => {
                let mut current = date + chrono::Duration::days(1);
                while !is_business_day(current)? {
                    current += chrono::Duration::days(1);
                }
                if current.month() != date.month() {
                    // fall back to preceding
                    let mut prev = date - chrono::Duration::days(1);
                    while !is_business_day(prev)? {
                        prev -= chrono::Duration::days(1);
                    }
                    Ok(prev)
                } else {
                    Ok(current)
                }
            }
            BusinessDayConvention::ModifiedPreceding => {
                let mut current = date - chrono::Duration::days(1);
                while !is_business_day(current)? {
                    current -= chrono::Duration::days(1);
                }
                if current.month() != date.month() {
                    // fall back to following
                    let mut next = date + chrono::Duration::days(1);
                    while !is_business_day(next)? {
                        next += chrono::Duration::days(1);
                    }
                    Ok(next)
                } else {
                    Ok(current)
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_shifting_conventions() {
        // Mock a calendar where May 30 & 31 are weekends/holidays, and June 1 is also a holiday.
        // May 29 (Fri) is business day. June 2 (Tue) is next business day.
        // Let's test shifting May 30 (Sat).
        let sat = NaiveDate::from_ymd_opt(2026, 5, 30).unwrap();
        
        let checker = |d: NaiveDate| -> Result<bool, ChronosError> {
            let m = d.month();
            let day = d.day();
            if m == 5 && day == 29 { return Ok(true); } // May 29 is bd
            if m == 6 && day == 2 { return Ok(true); }  // June 2 is bd
            Ok(false)
        };

        // Following: Sat 30-May -> Tue 02-Jun
        assert_eq!(
            BusinessDayConvention::Following.adjust_with(sat, checker).unwrap(),
            NaiveDate::from_ymd_opt(2026, 6, 2).unwrap()
        );

        // Preceding: Sat 30-May -> Fri 29-May
        assert_eq!(
            BusinessDayConvention::Preceding.adjust_with(sat, checker).unwrap(),
            NaiveDate::from_ymd_opt(2026, 5, 29).unwrap()
        );

        // ModifiedFollowing: Sat 30-May would follow to 02-Jun, but that is in next month (June), 
        // so it must preceding-shift to Fri 29-May.
        assert_eq!(
            BusinessDayConvention::ModifiedFollowing.adjust_with(sat, checker).unwrap(),
            NaiveDate::from_ymd_opt(2026, 5, 29).unwrap()
        );
        
        // ModifiedPreceding: Sat 30-May preceding-shifts to Fri 29-May (same month), so it stays Fri 29-May.
        assert_eq!(
            BusinessDayConvention::ModifiedPreceding.adjust_with(sat, checker).unwrap(),
            NaiveDate::from_ymd_opt(2026, 5, 29).unwrap()
        );
    }
}
