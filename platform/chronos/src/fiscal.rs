//! File: platform/chronos/src/fiscal.rs
//!
//! Fiscal calendar logic for corporate and government financial planning.

use chrono::{NaiveDate, Datelike};
use serde::{Serialize, Deserialize};
use crate::error::ChronosError;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct FiscalCalendar {
    /// Month the fiscal year starts (1 = January, 4 = April, 7 = July, etc.)
    pub fiscal_year_start_month: u32,
    /// Optional: override fiscal year label
    /// e.g. a year starting July 2025 could be labeled "FY2026" (offset = 1)
    pub year_label_offset: i32,
}

impl FiscalCalendar {
    /// Standard Calendar Year (January - December)
    pub fn calendar_year() -> Self {
        Self {
            fiscal_year_start_month: 1,
            year_label_offset: 0,
        }
    }

    /// April - March (Kenya Government, UK Corporates)
    pub fn april_march() -> Self {
        Self {
            fiscal_year_start_month: 4,
            year_label_offset: 1,
        }
    }

    /// July - June (East African SACCOs, corporate standard)
    pub fn july_june() -> Self {
        Self {
            fiscal_year_start_month: 7,
            year_label_offset: 1,
        }
    }

    /// October - September (US Federal Government)
    pub fn october_september() -> Self {
        Self {
            fiscal_year_start_month: 10,
            year_label_offset: 1,
        }
    }

    /// Custom fiscal year start month
    pub fn custom(start_month: u32) -> Result<Self, ChronosError> {
        if !(1..=12).contains(&start_month) {
            return Err(ChronosError::InvalidRange(
                start_month.to_string(),
                "Fiscal start month must be between 1 and 12".to_string()
            ));
        }
        
        let offset = if start_month == 1 { 0 } else { 1 };
        Ok(Self {
            fiscal_year_start_month: start_month,
            year_label_offset: offset,
        })
    }

    /// Returns the fiscal year label for a given calendar date.
    pub fn fiscal_year(&self, date: NaiveDate) -> i32 {
        let calendar_year = date.year();
        let calendar_month = date.month();
        
        if calendar_month >= self.fiscal_year_start_month {
            calendar_year + self.year_label_offset
        } else {
            calendar_year - 1 + self.year_label_offset
        }
    }

    /// Returns the fiscal quarter (1-4) for a given calendar date.
    pub fn fiscal_quarter(&self, date: NaiveDate) -> u32 {
        let fm = self.fiscal_month(date);
        (fm - 1) / 3 + 1
    }

    /// Returns the fiscal month (1-12) for a given calendar date.
    pub fn fiscal_month(&self, date: NaiveDate) -> u32 {
        let m = date.month();
        let s = self.fiscal_year_start_month;
        (m + 12 - s) % 12 + 1
    }

    /// Returns the first day of the fiscal year containing `date`.
    pub fn fiscal_year_start(&self, date: NaiveDate) -> NaiveDate {
        let mut year = date.year();
        if date.month() < self.fiscal_year_start_month {
            year -= 1;
        }
        NaiveDate::from_ymd_opt(year, self.fiscal_year_start_month, 1).unwrap()
    }

    /// Returns the last day of the fiscal year containing `date`.
    pub fn fiscal_year_end(&self, date: NaiveDate) -> NaiveDate {
        let start = self.fiscal_year_start(date);
        let next_year_start = NaiveDate::from_ymd_opt(start.year() + 1, self.fiscal_year_start_month, 1).unwrap();
        next_year_start - chrono::Duration::days(1)
    }

    /// Returns the first day of the fiscal quarter containing `date`.
    pub fn fiscal_quarter_start(&self, date: NaiveDate) -> NaiveDate {
        let start = self.fiscal_year_start(date);
        let q = self.fiscal_quarter(date);
        add_months(start, (q - 1) * 3)
    }

    /// Returns the last day of the fiscal quarter containing `date`.
    pub fn fiscal_quarter_end(&self, date: NaiveDate) -> NaiveDate {
        let q_start = self.fiscal_quarter_start(date);
        let next_q_start = add_months(q_start, 3);
        next_q_start - chrono::Duration::days(1)
    }

    /// Returns a human-readable period label: "Q3 FY2026", "FY2025", etc.
    pub fn period_label(&self, date: NaiveDate) -> String {
        let q = self.fiscal_quarter(date);
        let y = self.fiscal_year(date);
        format!("Q{} FY{}", q, y)
    }
}

fn add_months(date: NaiveDate, months: u32) -> NaiveDate {
    let mut year = date.year();
    let mut month = date.month() + months;
    while month > 12 {
        year += 1;
        month -= 12;
    }
    NaiveDate::from_ymd_opt(year, month, 1).unwrap()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_april_march_calendar() {
        let cal = FiscalCalendar::april_march();
        
        // Jan 2026 is in Q4 FY2026 (since Apr 2025 starts FY2026)
        let jan = NaiveDate::from_ymd_opt(2026, 1, 15).unwrap();
        assert_eq!(cal.fiscal_year(jan), 2026);
        assert_eq!(cal.fiscal_quarter(jan), 4);
        assert_eq!(cal.fiscal_month(jan), 10);
        assert_eq!(cal.period_label(jan), "Q4 FY2026");

        // April 2026 starts FY2027
        let apr = NaiveDate::from_ymd_opt(2026, 4, 15).unwrap();
        assert_eq!(cal.fiscal_year(apr), 2027);
        assert_eq!(cal.fiscal_quarter(apr), 1);
        assert_eq!(cal.period_label(apr), "Q1 FY2027");
    }

    #[test]
    fn test_boundaries() {
        let cal = FiscalCalendar::july_june();
        let date = NaiveDate::from_ymd_opt(2025, 8, 15).unwrap();
        
        assert_eq!(cal.fiscal_year_start(date), NaiveDate::from_ymd_opt(2025, 7, 1).unwrap());
        assert_eq!(cal.fiscal_year_end(date), NaiveDate::from_ymd_opt(2026, 6, 30).unwrap());
        
        assert_eq!(cal.fiscal_quarter_start(date), NaiveDate::from_ymd_opt(2025, 7, 1).unwrap());
        assert_eq!(cal.fiscal_quarter_end(date), NaiveDate::from_ymd_opt(2025, 9, 30).unwrap());
    }

    #[test]
    fn test_invalid_custom_month() {
        assert!(FiscalCalendar::custom(0).is_err());
        assert!(FiscalCalendar::custom(13).is_err());
    }
}
