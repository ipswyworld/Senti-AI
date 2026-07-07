//! File: platform/chronos/src/holidays/rwanda.rs
//!
//! Public holidays in Rwanda.

use chrono::{NaiveDate, Datelike};
use super::HolidayCalendar;
use super::common::easter_sunday;

pub struct RwandaCalendar;

impl HolidayCalendar for RwandaCalendar {
    fn country_code(&self) -> &'static str {
        "RW"
    }

    fn holidays_in_year(&self, year: i32) -> Vec<(NaiveDate, &'static str)> {
        let easter = easter_sunday(year);
        
        let mut holidays = vec![
            (NaiveDate::from_ymd_opt(year, 1, 1).unwrap(), "New Year's Day"),
            (NaiveDate::from_ymd_opt(year, 1, 2).unwrap(), "Day after New Year's Day"),
            (NaiveDate::from_ymd_opt(year, 2, 1).unwrap(), "National Heroes Day"),
            (easter - chrono::Duration::days(2), "Good Friday"),
            (easter + chrono::Duration::days(1), "Easter Monday"),
            (NaiveDate::from_ymd_opt(year, 4, 7).unwrap(), "Tutsi Genocide Memorial Day"),
            (NaiveDate::from_ymd_opt(year, 5, 1).unwrap(), "Labour Day"),
            (NaiveDate::from_ymd_opt(year, 7, 1).unwrap(), "Independence Day"),
            (NaiveDate::from_ymd_opt(year, 7, 4).unwrap(), "Liberation Day"),
            (first_friday_of_august(year), "Umuganura (Thanksgiving Day)"),
            (NaiveDate::from_ymd_opt(year, 8, 15).unwrap(), "Assumption Day"),
            (NaiveDate::from_ymd_opt(year, 12, 25).unwrap(), "Christmas Day"),
            (NaiveDate::from_ymd_opt(year, 12, 26).unwrap(), "Boxing Day"),
        ];
        
        holidays.sort_by_key(|(d, _)| *d);
        holidays
    }
}

fn first_friday_of_august(year: i32) -> NaiveDate {
    let mut d = NaiveDate::from_ymd_opt(year, 8, 1).unwrap();
    while d.weekday() != chrono::Weekday::Fri {
        d += chrono::Duration::days(1);
    }
    d
}
