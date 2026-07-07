//! File: platform/chronos/src/parser.rs
//!
//! Natural language time expression parser for Chronos.
//! Resolves expressions like "3 business days", "next Monday", "end of quarter".

use chrono::{NaiveDate, Datelike, Weekday, Duration};
use crate::error::ChronosError;
use crate::fiscal::FiscalCalendar;
use crate::business_day;

/// Resolve common natural language time expressions to a concrete NaiveDate.
pub fn resolve_date_phrase(
    phrase: &str,
    reference: NaiveDate,
    country: Option<&str>,
    fiscal: Option<&FiscalCalendar>,
) -> Result<NaiveDate, ChronosError> {
    let norm = phrase.trim().to_lowercase();
    let country_str = country.unwrap_or("KE");
    
    // 1. Exact static matches
    match norm.as_str() {
        "today" => return Ok(reference),
        "tomorrow" => return Ok(reference + Duration::days(1)),
        "yesterday" => return Ok(reference - Duration::days(1)),
        "end of month" => {
            let next_m_first = if reference.month() == 12 {
                NaiveDate::from_ymd_opt(reference.year() + 1, 1, 1).unwrap()
            } else {
                NaiveDate::from_ymd_opt(reference.year(), reference.month() + 1, 1).unwrap()
            };
            return Ok(next_m_first - Duration::days(1));
        }
        "beginning of month" => {
            return Ok(NaiveDate::from_ymd_opt(reference.year(), reference.month(), 1).unwrap());
        }
        "end of quarter" => {
            let cal = fiscal.cloned().unwrap_or_else(FiscalCalendar::calendar_year);
            return Ok(cal.fiscal_quarter_end(reference));
        }
        "beginning of quarter" => {
            let cal = fiscal.cloned().unwrap_or_else(FiscalCalendar::calendar_year);
            return Ok(cal.fiscal_quarter_start(reference));
        }
        "end of year" => {
            let cal = fiscal.cloned().unwrap_or_else(FiscalCalendar::calendar_year);
            return Ok(cal.fiscal_year_end(reference));
        }
        "next business day" => {
            return business_day::next_business_day(reference, country_str);
        }
        "last business day of month" => {
            return get_last_business_day_of_month(reference, country_str);
        }
        "next payroll" => {
            // Next payroll: last business day of current month. If reference is on/after it, next month.
            let this_payroll = get_last_business_day_of_month(reference, country_str)?;
            if reference >= this_payroll {
                let next_m = if reference.month() == 12 {
                    NaiveDate::from_ymd_opt(reference.year() + 1, 1, 15).unwrap()
                } else {
                    NaiveDate::from_ymd_opt(reference.year(), reference.month() + 1, 15).unwrap()
                };
                return get_last_business_day_of_month(next_m, country_str);
            } else {
                return Ok(this_payroll);
            }
        }
        _ => {}
    }

    // 2. Tokenized parsing
    let parts: Vec<&str> = norm.split_whitespace().collect();
    if parts.is_empty() {
        return Err(ChronosError::InvalidRange(phrase.to_string(), "Empty phrase".to_string()));
    }

    // "next Monday" or "last Friday"
    if parts.len() == 2 && (parts[0] == "next" || parts[0] == "last") {
        if let Some(wd) = parse_weekday(parts[1]) {
            let step = if parts[0] == "next" { 1 } else { -1 };
            let mut d = reference + Duration::days(step);
            while d.weekday() != wd {
                d += Duration::days(step);
            }
            return Ok(d);
        }
    }

    // "in 3 days", "in 2 weeks", "in 6 months", "in 1 year"
    if parts.len() == 3 && parts[0] == "in" {
        if let Ok(val) = parts[1].parse::<i64>() {
            let unit = parts[2].trim_end_matches('s');
            return match unit {
                "day" => Ok(reference + Duration::days(val)),
                "week" => Ok(reference + Duration::weeks(val)),
                "month" => Ok(add_months_signed(reference, val)),
                "year" => Ok(add_months_signed(reference, val * 12)),
                _ => Err(ChronosError::InvalidRange(phrase.to_string(), "Invalid unit".to_string())),
            };
        }
    }

    // "3 business days"
    if parts.len() == 3 && parts[1] == "business" && (parts[2] == "day" || parts[2] == "days") {
        if let Ok(val) = parts[0].parse::<i32>() {
            return business_day::add_business_days(reference, val, country_str);
        }
    }

    Err(ChronosError::InvalidRange(phrase.to_string(), "Unsupported date expression".to_string()))
}

// Helpers:

fn parse_weekday(s: &str) -> Option<Weekday> {
    match s {
        "monday" | "mon" => Some(Weekday::Mon),
        "tuesday" | "tue" => Some(Weekday::Tue),
        "wednesday" | "wed" => Some(Weekday::Wed),
        "thursday" | "thu" => Some(Weekday::Thu),
        "friday" | "fri" => Some(Weekday::Fri),
        "saturday" | "sat" => Some(Weekday::Sat),
        "sunday" | "sun" => Some(Weekday::Sun),
        _ => None,
    }
}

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
    let mut d = date.day();
    loop {
        if let Some(nd) = NaiveDate::from_ymd_opt(year, month as u32, d) {
            return nd;
        }
        d -= 1;
    }
}

fn get_last_business_day_of_month(reference: NaiveDate, country: &str) -> Result<NaiveDate, ChronosError> {
    let next_m_first = if reference.month() == 12 {
        NaiveDate::from_ymd_opt(reference.year() + 1, 1, 1).unwrap()
    } else {
        NaiveDate::from_ymd_opt(reference.year(), reference.month() + 1, 1).unwrap()
    };
    let mut d = next_m_first - Duration::days(1);
    loop {
        if business_day::is_business_day(d, country)? {
            return Ok(d);
        }
        d -= Duration::days(1);
    }
}

/// Resolves a single phrase representing a date range (e.g. "this month", "Q1", "FY2026") into a start and end date.
pub fn resolve_range_phrase(
    phrase: &str,
    reference: NaiveDate,
    country: Option<&str>,
    fiscal: Option<&FiscalCalendar>,
) -> Result<(NaiveDate, NaiveDate), ChronosError> {
    let norm = phrase.trim().to_lowercase();
    let cal = fiscal.cloned().unwrap_or_else(FiscalCalendar::calendar_year);

    match norm.as_str() {
        "this month" => {
            let start = NaiveDate::from_ymd_opt(reference.year(), reference.month(), 1).unwrap();
            let next_m_first = if reference.month() == 12 {
                NaiveDate::from_ymd_opt(reference.year() + 1, 1, 1).unwrap()
            } else {
                NaiveDate::from_ymd_opt(reference.year(), reference.month() + 1, 1).unwrap()
            };
            let end = next_m_first - Duration::days(1);
            Ok((start, end))
        }
        "last month" => {
            let prev_month_ref = add_months_signed(reference, -1);
            let start = NaiveDate::from_ymd_opt(prev_month_ref.year(), prev_month_ref.month(), 1).unwrap();
            let next_m_first = if prev_month_ref.month() == 12 {
                NaiveDate::from_ymd_opt(prev_month_ref.year() + 1, 1, 1).unwrap()
            } else {
                NaiveDate::from_ymd_opt(prev_month_ref.year(), prev_month_ref.month() + 1, 1).unwrap()
            };
            let end = next_m_first - Duration::days(1);
            Ok((start, end))
        }
        "next month" => {
            let next_month_ref = add_months_signed(reference, 1);
            let start = NaiveDate::from_ymd_opt(next_month_ref.year(), next_month_ref.month(), 1).unwrap();
            let next_m_first = if next_month_ref.month() == 12 {
                NaiveDate::from_ymd_opt(next_month_ref.year() + 1, 1, 1).unwrap()
            } else {
                NaiveDate::from_ymd_opt(next_month_ref.year(), next_month_ref.month() + 1, 1).unwrap()
            };
            let end = next_m_first - Duration::days(1);
            Ok((start, end))
        }
        "this quarter" => {
            let start = cal.fiscal_quarter_start(reference);
            let end = cal.fiscal_quarter_end(reference);
            Ok((start, end))
        }
        "last quarter" => {
            let q_start = cal.fiscal_quarter_start(reference);
            let last_q_ref = q_start - Duration::days(1);
            let start = cal.fiscal_quarter_start(last_q_ref);
            let end = cal.fiscal_quarter_end(last_q_ref);
            Ok((start, end))
        }
        "next quarter" => {
            let q_end = cal.fiscal_quarter_end(reference);
            let next_q_ref = q_end + Duration::days(1);
            let start = cal.fiscal_quarter_start(next_q_ref);
            let end = cal.fiscal_quarter_end(next_q_ref);
            Ok((start, end))
        }
        "this year" | "this fiscal year" => {
            let start = cal.fiscal_year_start(reference);
            let end = cal.fiscal_year_end(reference);
            Ok((start, end))
        }
        "last year" | "last fiscal year" => {
            let y_start = cal.fiscal_year_start(reference);
            let last_y_ref = y_start - Duration::days(1);
            let start = cal.fiscal_year_start(last_y_ref);
            let end = cal.fiscal_year_end(last_y_ref);
            Ok((start, end))
        }
        "next year" | "next fiscal year" => {
            let y_end = cal.fiscal_year_end(reference);
            let next_y_ref = y_end + Duration::days(1);
            let start = cal.fiscal_year_start(next_y_ref);
            let end = cal.fiscal_year_end(next_y_ref);
            Ok((start, end))
        }
        _ => {
            if norm.contains(" to ") {
                let parts: Vec<&str> = norm.split(" to ").collect();
                if parts.len() == 2 {
                    let start = resolve_date_phrase(parts[0], reference, country, fiscal)?;
                    let end = resolve_date_phrase(parts[1], reference, country, fiscal)?;
                    if start > end {
                        return Err(ChronosError::InvalidRange(start.to_string(), end.to_string()));
                    }
                    return Ok((start, end));
                }
            }
            if norm.contains(" - ") {
                let parts: Vec<&str> = norm.split(" - ").collect();
                if parts.len() == 2 {
                    let start = resolve_date_phrase(parts[0], reference, country, fiscal)?;
                    let end = resolve_date_phrase(parts[1], reference, country, fiscal)?;
                    if start > end {
                        return Err(ChronosError::InvalidRange(start.to_string(), end.to_string()));
                    }
                    return Ok((start, end));
                }
            }

            let single = resolve_date_phrase(&norm, reference, country, fiscal)?;
            Ok((single, single))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_resolve_date_phrase() {
        let start = NaiveDate::from_ymd_opt(2026, 6, 1).unwrap(); // Monday
        
        assert_eq!(resolve_date_phrase("today", start, None, None).unwrap(), start);
        assert_eq!(resolve_date_phrase("tomorrow", start, None, None).unwrap(), NaiveDate::from_ymd_opt(2026, 6, 2).unwrap());
        assert_eq!(resolve_date_phrase("next Wednesday", start, None, None).unwrap(), NaiveDate::from_ymd_opt(2026, 6, 3).unwrap());
        assert_eq!(resolve_date_phrase("in 5 days", start, None, None).unwrap(), NaiveDate::from_ymd_opt(2026, 6, 6).unwrap());
        assert_eq!(resolve_date_phrase("in 2 weeks", start, None, None).unwrap(), NaiveDate::from_ymd_opt(2026, 6, 15).unwrap());
        
        // 3 business days in US from Monday June 1 -> Thursday June 4
        assert_eq!(resolve_date_phrase("3 business days", start, Some("US"), None).unwrap(), NaiveDate::from_ymd_opt(2026, 6, 4).unwrap());
    }

    #[test]
    fn test_resolve_range_phrase() {
        let reference = NaiveDate::from_ymd_opt(2026, 6, 15).unwrap(); // Sunday in mid June

        let (start, end) = resolve_range_phrase("this month", reference, None, None).unwrap();
        assert_eq!(start, NaiveDate::from_ymd_opt(2026, 6, 1).unwrap());
        assert_eq!(end, NaiveDate::from_ymd_opt(2026, 6, 30).unwrap());

        let (start, end) = resolve_range_phrase("today to tomorrow", reference, None, None).unwrap();
        assert_eq!(start, reference);
        assert_eq!(end, reference + Duration::days(1));
    }
}
