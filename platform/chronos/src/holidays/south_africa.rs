//! File: platform/chronos/src/holidays/south_africa.rs
//!
//! Public holidays in South Africa.

use chrono::{NaiveDate, Datelike};
use super::HolidayCalendar;
use super::common::{easter_sunday, observe_sunday_holiday_on_monday};

pub struct SouthAfricaCalendar;

impl HolidayCalendar for SouthAfricaCalendar {
    fn country_code(&self) -> &'static str {
        "ZA"
    }

    fn holidays_in_year(&self, year: i32) -> Vec<(NaiveDate, &'static str)> {
        let easter = easter_sunday(year);
        
        let mut holidays = vec![
            (observe_sunday_holiday_on_monday(NaiveDate::from_ymd_opt(year, 1, 1).unwrap()), "New Year's Day"),
            (observe_sunday_holiday_on_monday(NaiveDate::from_ymd_opt(year, 3, 21).unwrap()), "Human Rights Day"),
            (easter - chrono::Duration::days(2), "Good Friday"),
            (easter + chrono::Duration::days(1), "Family Day"),
            (observe_sunday_holiday_on_monday(NaiveDate::from_ymd_opt(year, 4, 27).unwrap()), "Freedom Day"),
            (observe_sunday_holiday_on_monday(NaiveDate::from_ymd_opt(year, 5, 1).unwrap()), "Workers' Day"),
            (observe_sunday_holiday_on_monday(NaiveDate::from_ymd_opt(year, 6, 16).unwrap()), "Youth Day"),
            (observe_sunday_holiday_on_monday(NaiveDate::from_ymd_opt(year, 8, 9).unwrap()), "National Women's Day"),
            (observe_sunday_holiday_on_monday(NaiveDate::from_ymd_opt(year, 9, 24).unwrap()), "Heritage Day"),
            (observe_sunday_holiday_on_monday(NaiveDate::from_ymd_opt(year, 12, 16).unwrap()), "Day of Reconciliation"),
        ];

        // Christmas and Day of Goodwill double-observation shifting logic:
        let christmas_base = NaiveDate::from_ymd_opt(year, 12, 25).unwrap();
        let goodwill_base = NaiveDate::from_ymd_opt(year, 12, 26).unwrap();
        
        let (christmas_obs, goodwill_obs) = if christmas_base.weekday() == chrono::Weekday::Sun {
            (NaiveDate::from_ymd_opt(year, 12, 26).unwrap(), NaiveDate::from_ymd_opt(year, 12, 27).unwrap())
        } else if goodwill_base.weekday() == chrono::Weekday::Sun {
            (christmas_base, NaiveDate::from_ymd_opt(year, 12, 27).unwrap())
        } else {
            (christmas_base, goodwill_base)
        };

        holidays.push((christmas_obs, "Christmas Day"));
        holidays.push((goodwill_obs, "Day of Goodwill"));
        
        holidays.sort_by_key(|(d, _)| *d);
        holidays
    }
}
