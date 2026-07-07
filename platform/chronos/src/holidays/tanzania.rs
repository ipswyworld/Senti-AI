//! File: platform/chronos/src/holidays/tanzania.rs
//!
//! Public holidays in Tanzania.

use chrono::NaiveDate;
use super::HolidayCalendar;
use super::common::easter_sunday;

pub struct TanzaniaCalendar;

impl HolidayCalendar for TanzaniaCalendar {
    fn country_code(&self) -> &'static str {
        "TZ"
    }

    fn holidays_in_year(&self, year: i32) -> Vec<(NaiveDate, &'static str)> {
        let easter = easter_sunday(year);
        
        let mut holidays = vec![
            (NaiveDate::from_ymd_opt(year, 1, 1).unwrap(), "New Year's Day"),
            (NaiveDate::from_ymd_opt(year, 1, 12).unwrap(), "Zanzibar Revolution Day"),
            (easter - chrono::Duration::days(2), "Good Friday"),
            (easter + chrono::Duration::days(1), "Easter Monday"),
            (NaiveDate::from_ymd_opt(year, 4, 7).unwrap(), "Karume Day"),
            (NaiveDate::from_ymd_opt(year, 4, 26).unwrap(), "Union Day"),
            (NaiveDate::from_ymd_opt(year, 5, 1).unwrap(), "Labour Day"),
            (NaiveDate::from_ymd_opt(year, 7, 7).unwrap(), "Saba Saba"),
            (NaiveDate::from_ymd_opt(year, 8, 8).unwrap(), "Nane Nane"),
            (NaiveDate::from_ymd_opt(year, 10, 14).unwrap(), "Nyerere Day"),
            (NaiveDate::from_ymd_opt(year, 12, 9).unwrap(), "Independence and Republic Day"),
            (NaiveDate::from_ymd_opt(year, 12, 25).unwrap(), "Christmas Day"),
            (NaiveDate::from_ymd_opt(year, 12, 26).unwrap(), "Boxing Day"),
        ];
        
        holidays.sort_by_key(|(d, _)| *d);
        holidays
    }
}
