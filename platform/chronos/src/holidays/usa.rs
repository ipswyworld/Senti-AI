//! File: platform/chronos/src/holidays/usa.rs
//!
//! Federal holidays in the United States (5 U.S.C. 6103).

use chrono::{NaiveDate, Datelike};
use super::HolidayCalendar;

pub struct UsaCalendar;

impl HolidayCalendar for UsaCalendar {
    fn country_code(&self) -> &'static str {
        "US"
    }

    fn holidays_in_year(&self, year: i32) -> Vec<(NaiveDate, &'static str)> {
        let mut holidays = vec![
            (observe_us_holiday(NaiveDate::from_ymd_opt(year, 1, 1).unwrap()), "New Year's Day"),
            (nth_weekday_of_month(year, 1, 3, chrono::Weekday::Mon), "Martin Luther King Jr. Day"),
            (nth_weekday_of_month(year, 2, 3, chrono::Weekday::Mon), "Presidents' Day"),
            (last_monday_of_month(year, 5), "Memorial Day"),
            (observe_us_holiday(NaiveDate::from_ymd_opt(year, 6, 19).unwrap()), "Juneteenth"),
            (observe_us_holiday(NaiveDate::from_ymd_opt(year, 7, 4).unwrap()), "Independence Day"),
            (nth_weekday_of_month(year, 9, 1, chrono::Weekday::Mon), "Labor Day"),
            (nth_weekday_of_month(year, 10, 2, chrono::Weekday::Mon), "Columbus Day"),
            (observe_us_holiday(NaiveDate::from_ymd_opt(year, 11, 11).unwrap()), "Veterans Day"),
            (nth_weekday_of_month(year, 11, 4, chrono::Weekday::Thu), "Thanksgiving Day"),
            (observe_us_holiday(NaiveDate::from_ymd_opt(year, 12, 25).unwrap()), "Christmas Day"),
        ];

        holidays.sort_by_key(|(d, _)| *d);
        holidays
    }
}

fn observe_us_holiday(date: NaiveDate) -> NaiveDate {
    match date.weekday() {
        chrono::Weekday::Sat => date - chrono::Duration::days(1), // Preceding Friday
        chrono::Weekday::Sun => date + chrono::Duration::days(1), // Following Monday
        _ => date,
    }
}

fn nth_weekday_of_month(year: i32, month: u32, n: u32, weekday: chrono::Weekday) -> NaiveDate {
    let mut d = NaiveDate::from_ymd_opt(year, month, 1).unwrap();
    let mut count = 0;
    loop {
        if d.weekday() == weekday {
            count += 1;
            if count == n {
                return d;
            }
        }
        d += chrono::Duration::days(1);
    }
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
