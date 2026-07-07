//! File: platform/chronos/src/duration.rs
//!
//! Financial duration representation and calculations.

use chrono::{NaiveDate, Datelike, Duration};
use crate::error::ChronosError;
use crate::business_day;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FinancialDuration {
    Days(i64),
    BusinessDays { days: i64, country: String },
    Weeks(i64),
    Months(i64),
    Years(i64),
}

impl FinancialDuration {
    /// Adds the duration to the given date.
    pub fn add_to(&self, date: NaiveDate) -> Result<NaiveDate, ChronosError> {
        match self {
            FinancialDuration::Days(d) => Ok(date + Duration::days(*d)),
            FinancialDuration::BusinessDays { days, country } => {
                business_day::add_business_days(date, *days as i32, country)
            }
            FinancialDuration::Weeks(w) => Ok(date + Duration::weeks(*w)),
            FinancialDuration::Months(m) => Ok(add_months_signed(date, *m)),
            FinancialDuration::Years(y) => Ok(add_months_signed(date, *y * 12)),
        }
    }

    /// Subtracts the duration from the given date.
    pub fn subtract_from(&self, date: NaiveDate) -> Result<NaiveDate, ChronosError> {
        match self {
            FinancialDuration::Days(d) => Ok(date - Duration::days(*d)),
            FinancialDuration::BusinessDays { days, country } => {
                business_day::add_business_days(date, -(*days as i32), country)
            }
            FinancialDuration::Weeks(w) => Ok(date - Duration::weeks(*w)),
            FinancialDuration::Months(m) => Ok(add_months_signed(date, -*m)),
            FinancialDuration::Years(y) => Ok(add_months_signed(date, -*y * 12)),
        }
    }

    /// Returns the most natural representation of the duration between two dates.
    pub fn between(from: NaiveDate, to: NaiveDate) -> Self {
        if from == to {
            return FinancialDuration::Days(0);
        }
        
        if from > to {
            return match Self::between(to, from) {
                FinancialDuration::Days(d) => FinancialDuration::Days(-d),
                FinancialDuration::BusinessDays { days, country } => FinancialDuration::BusinessDays { days: -days, country },
                FinancialDuration::Weeks(w) => FinancialDuration::Weeks(-w),
                FinancialDuration::Months(m) => FinancialDuration::Months(-m),
                FinancialDuration::Years(y) => FinancialDuration::Years(-y),
            };
        }

        // Check if exact months/years
        let from_eom = is_end_of_month(from);
        let to_eom = is_end_of_month(to);
        
        if from.day() == to.day() || (from_eom && to_eom) {
            let total_months = (to.year() - from.year()) * 12 + (to.month() as i32 - from.month() as i32);
            if total_months % 12 == 0 {
                return FinancialDuration::Years((total_months / 12) as i64);
            } else {
                return FinancialDuration::Months(total_months as i64);
            }
        }

        let num_days = (to - from).num_days();
        if num_days % 7 == 0 {
            FinancialDuration::Weeks(num_days / 7)
        } else {
            FinancialDuration::Days(num_days)
        }
    }
}

// Helpers:

fn add_months_signed(date: NaiveDate, m: i64) -> NaiveDate {
    let mut year = date.year();
    let mut month = date.month() as i64 + m;
    while month > 12 {
        year += 1;
        month -= 12;
    }
    while month < 1 {
        year -= 1;
        month += 12;
    }
    // Clamp day to last day of month
    let mut d = date.day();
    loop {
        if let Some(nd) = NaiveDate::from_ymd_opt(year, month as u32, d) {
            return nd;
        }
        d -= 1;
    }
}

fn is_end_of_month(date: NaiveDate) -> bool {
    let next_day = date + Duration::days(1);
    next_day.month() != date.month()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_add_subtract_duration() {
        let date = NaiveDate::from_ymd_opt(2026, 6, 1).unwrap();
        
        let fd_days = FinancialDuration::Days(10);
        assert_eq!(fd_days.add_to(date).unwrap(), NaiveDate::from_ymd_opt(2026, 6, 11).unwrap());
        assert_eq!(fd_days.subtract_from(date).unwrap(), NaiveDate::from_ymd_opt(2026, 5, 22).unwrap());

        let fd_months = FinancialDuration::Months(2);
        assert_eq!(fd_months.add_to(date).unwrap(), NaiveDate::from_ymd_opt(2026, 8, 1).unwrap());
    }

    #[test]
    fn test_duration_between() {
        let from = NaiveDate::from_ymd_opt(2026, 1, 31).unwrap();
        let to = NaiveDate::from_ymd_opt(2026, 2, 28).unwrap(); // end of month to end of month
        assert_eq!(FinancialDuration::between(from, to), FinancialDuration::Months(1));
    }
}
