//! File: platform/chronos/src/holidays/uk.rs
//!
//! Bank holidays in the United Kingdom (specifically England and Wales).

use chrono::{NaiveDate, Datelike};
use super::HolidayCalendar;
use super::common::easter_sunday;

pub struct UkCalendar;

impl HolidayCalendar for UkCalendar {
    fn country_code(&self) -> &'static str {
        "GB"
    }

    fn holidays_in_year(&self, year: i32) -> Vec<(NaiveDate, &'static str)> {
        let easter = easter_sunday(year);
        
        let mut holidays = vec![
            (easter - chrono::Duration::days(2), "Good Friday"),
            (easter + chrono::Duration::days(1), "Easter Monday"),
            (first_monday_of_month(year, 5), "Early May Bank Holiday"),
            (last_monday_of_month(year, 5), "Spring Bank Holiday"),
            (last_monday_of_month(year, 8), "Summer Bank Holiday"),
        ];

        // New Year's Day substitution:
        let ny_base = NaiveDate::from_ymd_opt(year, 1, 1).unwrap();
        let ny_obs = match ny_base.weekday() {
            chrono::Weekday::Sat => NaiveDate::from_ymd_opt(year, 1, 3).unwrap(),
            chrono::Weekday::Sun => NaiveDate::from_ymd_opt(year, 1, 2).unwrap(),
            _ => ny_base,
        };
        holidays.push((ny_obs, "New Year's Day"));

        // Christmas and Boxing Day substitution:
        let christmas_base = NaiveDate::from_ymd_opt(year, 12, 25).unwrap();
        let boxing_base = NaiveDate::from_ymd_opt(year, 12, 26).unwrap();
        
        let (christmas_obs, boxing_obs) = match (christmas_base.weekday(), boxing_base.weekday()) {
            (chrono::Weekday::Sat, _) => {
                // Christmas Sat -> Mon 27th, Boxing Sun -> Tue 28th
                (NaiveDate::from_ymd_opt(year, 12, 27).unwrap(), NaiveDate::from_ymd_opt(year, 12, 28).unwrap())
            }
            (chrono::Weekday::Sun, _) => {
                // Christmas Sun -> Mon 27th, Boxing Mon -> Tue 28th
                (NaiveDate::from_ymd_opt(year, 12, 27).unwrap(), NaiveDate::from_ymd_opt(year, 12, 28).unwrap())
            }
            (_, chrono::Weekday::Sun) => {
                // Christmas Fri -> Fri 25th, Boxing Sat -> Mon 28th
                (christmas_base, NaiveDate::from_ymd_opt(year, 12, 28).unwrap())
            }
            _ => (christmas_base, boxing_base),
        };

        holidays.push((christmas_obs, "Christmas Day"));
        holidays.push((boxing_obs, "Boxing Day"));

        holidays.sort_by_key(|(d, _)| *d);
        holidays
    }
}

fn first_monday_of_month(year: i32, month: u32) -> NaiveDate {
    let mut d = NaiveDate::from_ymd_opt(year, month, 1).unwrap();
    while d.weekday() != chrono::Weekday::Mon {
        d += chrono::Duration::days(1);
    }
    d
}

fn last_monday_of_month(year: i32, month: u32) -> NaiveDate {
    let next_month_first = if month == 12 {
        NaiveDate::from_ymd_opt(year + 1, 1, 1).unwrap()
    } else {
        NaiveDate::from_ymd_opt(year, month + 1, 1).unwrap()
    };
    let mut d = next_month_first - chrono::Duration::days(1);
    while d.weekday() != chrono::Weekday::Mon {
        d -= chrono::Duration::days(1);
    }
    d
}
