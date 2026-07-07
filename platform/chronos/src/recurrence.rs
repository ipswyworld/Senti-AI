//! File: platform/chronos/src/recurrence.rs
//!
//! Recurrence scheduling engine. Handles daily, weekly, monthly, quarterly, yearly,
//! and business-day-aware cycles.

use chrono::{NaiveDate, Weekday, Datelike, Duration};
use serde::{Serialize, Deserialize};
use crate::error::ChronosError;
use crate::business_day;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum Recurrence {
    Daily,
    Weekly { weekday: Weekday },
    Monthly { day_of_month: u32 },
    MonthlyLastWeekday { weekday: Weekday },
    MonthlyNthWeekday { n: u32, weekday: Weekday },
    Quarterly { month_offset: u32, day: u32 },
    Yearly { month: u32, day: u32 },
    BusinessDays { every_n: u32, country: String },
    EveryNDays { n: u32 },
}

impl Recurrence {
    /// Returns the next occurrence strictly after `from`.
    pub fn next_after(&self, from: NaiveDate) -> Result<NaiveDate, ChronosError> {
        match self {
            Recurrence::Daily => Ok(from + Duration::days(1)),
            Recurrence::Weekly { weekday } => {
                let mut d = from + Duration::days(1);
                while d.weekday() != *weekday {
                    d += Duration::days(1);
                }
                Ok(d)
            }
            Recurrence::Monthly { day_of_month } => {
                let d = from + Duration::days(1);
                // Check if current month's target day is after from
                let target_current = clamp_date(d.year(), d.month(), *day_of_month);
                if target_current > from {
                    Ok(target_current)
                } else {
                    // Next month
                    let (next_y, next_m) = next_month(d.year(), d.month());
                    Ok(clamp_date(next_y, next_m, *day_of_month))
                }
            }
            Recurrence::MonthlyLastWeekday { weekday } => {
                let d = from + Duration::days(1);
                let target_current = last_weekday_of_month(d.year(), d.month(), *weekday);
                if target_current > from {
                    Ok(target_current)
                } else {
                    let (next_y, next_m) = next_month(d.year(), d.month());
                    Ok(last_weekday_of_month(next_y, next_m, *weekday))
                }
            }
            Recurrence::MonthlyNthWeekday { n, weekday } => {
                let d = from + Duration::days(1);
                let target_current = nth_weekday_of_month(d.year(), d.month(), *n, *weekday);
                if target_current > from {
                    Ok(target_current)
                } else {
                    let (next_y, next_m) = next_month(d.year(), d.month());
                    Ok(nth_weekday_of_month(next_y, next_m, *n, *weekday))
                }
            }
            Recurrence::Quarterly { month_offset, day } => {
                let mut d = from + Duration::days(1);
                loop {
                    if (d.month() + 12 - *month_offset) % 3 == 0 {
                        let target = clamp_date(d.year(), d.month(), *day);
                        if target > from {
                            return Ok(target);
                        }
                    }
                    // Jump to start of next month
                    let (ny, nm) = next_month(d.year(), d.month());
                    d = NaiveDate::from_ymd_opt(ny, nm, 1).unwrap();
                }
            }
            Recurrence::Yearly { month, day } => {
                let target_current = clamp_date(from.year(), *month, *day);
                if target_current > from {
                    Ok(target_current)
                } else {
                    Ok(clamp_date(from.year() + 1, *month, *day))
                }
            }
            Recurrence::BusinessDays { every_n, country } => {
                business_day::add_business_days(from, *every_n as i32, country)
            }
            Recurrence::EveryNDays { n } => {
                Ok(from + Duration::days(*n as i64))
            }
        }
    }

    /// Returns the next N occurrences after `from`.
    pub fn next_n(&self, from: NaiveDate, n: usize) -> Result<Vec<NaiveDate>, ChronosError> {
        let mut result = Vec::new();
        let mut current = from;
        for _ in 0..n {
            current = self.next_after(current)?;
            result.push(current);
        }
        Ok(result)
    }

    /// Returns all occurrences between `from` (inclusive) and `until` (exclusive).
    pub fn occurrences_between(&self, from: NaiveDate, until: NaiveDate) -> Result<Vec<NaiveDate>, ChronosError> {
        let mut result = Vec::new();
        if from >= until {
            return Ok(result);
        }
        
        // Check if `from` itself matches the recurrence pattern
        let matches_from = match self {
            Recurrence::Daily => true,
            Recurrence::Weekly { weekday } => from.weekday() == *weekday,
            Recurrence::Monthly { day_of_month } => {
                let clamped = clamp_date(from.year(), from.month(), *day_of_month);
                from == clamped
            }
            Recurrence::MonthlyLastWeekday { weekday } => {
                from == last_weekday_of_month(from.year(), from.month(), *weekday)
            }
            Recurrence::MonthlyNthWeekday { n, weekday } => {
                from == nth_weekday_of_month(from.year(), from.month(), *n, *weekday)
            }
            Recurrence::Quarterly { month_offset, day } => {
                if (from.month() + 12 - *month_offset) % 3 == 0 {
                    from == clamp_date(from.year(), from.month(), *day)
                } else {
                    false
                }
            }
            Recurrence::Yearly { month, day } => {
                from.month() == *month && from == clamp_date(from.year(), *month, *day)
            }
            Recurrence::BusinessDays { .. } => true, // from acts as the start anchor
            Recurrence::EveryNDays { .. } => true,   // from acts as the start anchor
        };
        
        let mut current = if matches_from {
            result.push(from);
            from
        } else {
            let next = self.next_after(from)?;
            if next < until {
                result.push(next);
            }
            next
        };
        
        loop {
            let next = self.next_after(current)?;
            if next >= until {
                break;
            }
            result.push(next);
            current = next;
        }
        
        Ok(result)
    }
}

// Helpers:

fn clamp_date(year: i32, month: u32, day: u32) -> NaiveDate {
    let mut d = day;
    loop {
        if let Some(date) = NaiveDate::from_ymd_opt(year, month, d) {
            return date;
        }
        d -= 1;
    }
}

fn next_month(year: i32, month: u32) -> (i32, u32) {
    if month == 12 {
        (year + 1, 1)
    } else {
        (year, month + 1)
    }
}

fn nth_weekday_of_month(year: i32, month: u32, n: u32, weekday: Weekday) -> NaiveDate {
    let mut d = NaiveDate::from_ymd_opt(year, month, 1).unwrap();
    let mut count = 0;
    loop {
        if d.weekday() == weekday {
            count += 1;
            if count == n {
                return d;
            }
        }
        d += Duration::days(1);
    }
}

fn last_weekday_of_month(year: i32, month: u32, weekday: Weekday) -> NaiveDate {
    let (ny, nm) = next_month(year, month);
    let next_month_first = NaiveDate::from_ymd_opt(ny, nm, 1).unwrap();
    let mut d = next_month_first - Duration::days(1);
    while d.weekday() != weekday {
        d -= Duration::days(1);
    }
    d
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_weekly_recurrence() {
        let start = NaiveDate::from_ymd_opt(2026, 6, 29).unwrap(); // Monday
        let r = Recurrence::Weekly { weekday: Weekday::Wed };
        assert_eq!(r.next_after(start).unwrap(), NaiveDate::from_ymd_opt(2026, 7, 1).unwrap());
    }

    #[test]
    fn test_monthly_last_weekday() {
        let start = NaiveDate::from_ymd_opt(2026, 6, 25).unwrap(); // Thursday
        let r = Recurrence::MonthlyLastWeekday { weekday: Weekday::Fri };
        // Last Friday of June 2026 is June 26.
        assert_eq!(r.next_after(start).unwrap(), NaiveDate::from_ymd_opt(2026, 6, 26).unwrap());
    }

    #[test]
    fn test_occurrences_between() {
        let start = NaiveDate::from_ymd_opt(2026, 6, 1).unwrap();
        let end = NaiveDate::from_ymd_opt(2026, 6, 15).unwrap();
        let r = Recurrence::EveryNDays { n: 5 };
        // June 1, June 6, June 11
        let list = r.occurrences_between(start, end).unwrap();
        assert_eq!(list, vec![
            NaiveDate::from_ymd_opt(2026, 6, 1).unwrap(),
            NaiveDate::from_ymd_opt(2026, 6, 6).unwrap(),
            NaiveDate::from_ymd_opt(2026, 6, 11).unwrap(),
        ]);
    }
}
