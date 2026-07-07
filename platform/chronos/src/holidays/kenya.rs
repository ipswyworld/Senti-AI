//! File: platform/chronos/src/holidays/kenya.rs
//!
//! Public holidays in Kenya.

use chrono::{NaiveDate, Datelike};
use super::HolidayCalendar;
use super::common::{easter_sunday, observe_sunday_holiday_on_monday};

pub struct KenyaCalendar;

impl HolidayCalendar for KenyaCalendar {
    fn country_code(&self) -> &'static str {
        "KE"
    }

    fn holidays_in_year(&self, year: i32) -> Vec<(NaiveDate, &'static str)> {
        let easter = easter_sunday(year);
        
        let mut holidays = vec![
            (observe_sunday_holiday_on_monday(NaiveDate::from_ymd_opt(year, 1, 1).unwrap()), "New Year's Day"),
            (easter - chrono::Duration::days(2), "Good Friday"),
            (easter + chrono::Duration::days(1), "Easter Monday"),
            (observe_sunday_holiday_on_monday(NaiveDate::from_ymd_opt(year, 5, 1).unwrap()), "Labour Day"),
            (observe_sunday_holiday_on_monday(NaiveDate::from_ymd_opt(year, 6, 1).unwrap()), "Madaraka Day"),
            (observe_sunday_holiday_on_monday(NaiveDate::from_ymd_opt(year, 10, 10).unwrap()), "Utamaduni Day"),
            (observe_sunday_holiday_on_monday(NaiveDate::from_ymd_opt(year, 10, 20).unwrap()), "Mashujaa Day"),
            (observe_sunday_holiday_on_monday(NaiveDate::from_ymd_opt(year, 12, 12).unwrap()), "Jamhuri Day"),
        ];

        // Christmas and Boxing Day double-observation shifting logic:
        let christmas_base = NaiveDate::from_ymd_opt(year, 12, 25).unwrap();
        let boxing_base = NaiveDate::from_ymd_opt(year, 12, 26).unwrap();
        
        let (christmas_obs, boxing_obs) = if christmas_base.weekday() == chrono::Weekday::Sun {
            (NaiveDate::from_ymd_opt(year, 12, 26).unwrap(), NaiveDate::from_ymd_opt(year, 12, 27).unwrap())
        } else if boxing_base.weekday() == chrono::Weekday::Sun {
            (christmas_base, NaiveDate::from_ymd_opt(year, 12, 27).unwrap())
        } else {
            (christmas_base, boxing_base)
        };

        holidays.push((christmas_obs, "Christmas Day"));
        holidays.push((boxing_obs, "Boxing Day"));
        
        holidays.sort_by_key(|(d, _)| *d);
        holidays
    }
}
