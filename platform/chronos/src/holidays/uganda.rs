//! File: platform/chronos/src/holidays/uganda.rs
//!
//! Public holidays in Uganda.

use chrono::NaiveDate;
use super::HolidayCalendar;
use super::common::easter_sunday;

pub struct UgandaCalendar;

impl HolidayCalendar for UgandaCalendar {
    fn country_code(&self) -> &'static str {
        "UG"
    }

    fn holidays_in_year(&self, year: i32) -> Vec<(NaiveDate, &'static str)> {
        let easter = easter_sunday(year);
        
        let mut holidays = vec![
            (NaiveDate::from_ymd_opt(year, 1, 1).unwrap(), "New Year's Day"),
            (NaiveDate::from_ymd_opt(year, 1, 26).unwrap(), "Liberation Day"),
            (NaiveDate::from_ymd_opt(year, 2, 16).unwrap(), "Archbishop Janani Luwum Day"),
            (NaiveDate::from_ymd_opt(year, 3, 8).unwrap(), "International Women's Day"),
            (easter - chrono::Duration::days(2), "Good Friday"),
            (easter + chrono::Duration::days(1), "Easter Monday"),
            (NaiveDate::from_ymd_opt(year, 5, 1).unwrap(), "Labour Day"),
            (NaiveDate::from_ymd_opt(year, 6, 3).unwrap(), "Martyrs' Day"),
            (NaiveDate::from_ymd_opt(year, 6, 9).unwrap(), "National Heroes' Day"),
            (NaiveDate::from_ymd_opt(year, 10, 9).unwrap(), "Independence Day"),
            (NaiveDate::from_ymd_opt(year, 12, 25).unwrap(), "Christmas Day"),
            (NaiveDate::from_ymd_opt(year, 12, 26).unwrap(), "Boxing Day"),
        ];
        
        holidays.sort_by_key(|(d, _)| *d);
        holidays
    }
}
