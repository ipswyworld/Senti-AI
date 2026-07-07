//! File: platform/chronos/src/holidays/nigeria.rs
//!
//! Public holidays in Nigeria.

use chrono::{NaiveDate, Datelike};
use super::HolidayCalendar;
use super::common::easter_sunday;

pub struct NigeriaCalendar;

impl HolidayCalendar for NigeriaCalendar {
    fn country_code(&self) -> &'static str {
        "NG"
    }

    fn holidays_in_year(&self, year: i32) -> Vec<(NaiveDate, &'static str)> {
        let easter = easter_sunday(year);
        
        // Define fixed-date holidays
        let ny = NaiveDate::from_ymd_opt(year, 1, 1).unwrap();
        let wd = NaiveDate::from_ymd_opt(year, 5, 1).unwrap();
        let dd = NaiveDate::from_ymd_opt(year, 6, 12).unwrap();
        let id = NaiveDate::from_ymd_opt(year, 10, 1).unwrap();
        let xm = NaiveDate::from_ymd_opt(year, 12, 25).unwrap();
        let bx = NaiveDate::from_ymd_opt(year, 12, 26).unwrap();

        let gf = easter - chrono::Duration::days(2);
        let em = easter + chrono::Duration::days(1);

        // Standard Nigerian shift logic:
        let mut observed = Vec::new();
        
        let add_observed = |base: NaiveDate, name: &'static str, obs_list: &mut Vec<NaiveDate>| {
            let mut d = base;
            while d.weekday() == chrono::Weekday::Sat || d.weekday() == chrono::Weekday::Sun || obs_list.contains(&d) {
                d += chrono::Duration::days(1);
            }
            obs_list.push(d);
            (d, name)
        };

        let mut temp_obs = vec![gf, em];
        let h_ny = add_observed(ny, "New Year's Day", &mut temp_obs);
        let h_gf = (gf, "Good Friday");
        let h_em = (em, "Easter Monday");
        let h_wd = add_observed(wd, "Workers' Day", &mut temp_obs);
        let h_dd = add_observed(dd, "Democracy Day", &mut temp_obs);
        let h_id = add_observed(id, "Independence Day", &mut temp_obs);
        let h_xm = add_observed(xm, "Christmas Day", &mut temp_obs);
        let h_bx = add_observed(bx, "Boxing Day", &mut temp_obs);

        observed.push(h_ny);
        observed.push(h_gf);
        observed.push(h_em);
        observed.push(h_wd);
        observed.push(h_dd);
        observed.push(h_id);
        observed.push(h_xm);
        observed.push(h_bx);

        observed.sort_by_key(|(d, _)| *d);
        observed
    }
}
