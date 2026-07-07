//! File: platform/chronos/src/holidays/mod.rs
//!
//! Holiday calendars module for Chronos.
//! Defines the HolidayCalendar trait and country-specific implementations.

pub mod common;
pub mod kenya;
pub mod uganda;
pub mod tanzania;
pub mod rwanda;
pub mod nigeria;
pub mod south_africa;
pub mod uk;
pub mod usa;

use chrono::{NaiveDate, Datelike};
use crate::error::ChronosError;

pub trait HolidayCalendar: Send + Sync {
    /// Returns the ISO 3166-1 alpha-2 country code.
    fn country_code(&self) -> &'static str;

    /// Returns a list of all public holidays (date and name) in the specified year.
    fn holidays_in_year(&self, year: i32) -> Vec<(NaiveDate, &'static str)>;

    /// Returns true if the given date is a public holiday.
    fn is_public_holiday(&self, date: NaiveDate) -> bool {
        self.holidays_in_year(date.year()).iter().any(|(d, _)| *d == date)
    }

    /// Returns the name of the holiday if the date is a public holiday.
    fn holiday_name(&self, date: NaiveDate) -> Option<&'static str> {
        self.holidays_in_year(date.year()).iter().find(|(d, _)| *d == date).map(|(_, name)| *name)
    }

    /// Returns the next public holiday strictly after `from`.
    fn next_holiday(&self, from: NaiveDate) -> (NaiveDate, &'static str) {
        let mut year = from.year();
        loop {
            let mut holidays = self.holidays_in_year(year);
            holidays.sort_by_key(|(d, _)| *d);
            for (date, name) in holidays {
                if date > from {
                    return (date, name);
                }
            }
            year += 1;
        }
    }

    /// Returns all public holidays between `from` (inclusive) and `to` (exclusive).
    fn holidays_between(&self, from: NaiveDate, to: NaiveDate) -> Vec<(NaiveDate, &'static str)> {
        let mut result = Vec::new();
        if from > to {
            return result;
        }
        for year in from.year()..=to.year() {
            let mut holidays = self.holidays_in_year(year);
            holidays.sort_by_key(|(d, _)| *d);
            for (date, name) in holidays {
                if date >= from && date < to {
                    result.push((date, name));
                }
            }
        }
        result
    }
}

/// Factory function to return a HolidayCalendar trait object for a country code.
pub fn calendar_for_country(code: &str) -> Result<Box<dyn HolidayCalendar>, ChronosError> {
    match code.to_uppercase().as_str() {
        "KE" | "KENYA" => Ok(Box::new(kenya::KenyaCalendar)),
        "UG" | "UGANDA" => Ok(Box::new(uganda::UgandaCalendar)),
        "TZ" | "TANZANIA" => Ok(Box::new(tanzania::TanzaniaCalendar)),
        "RW" | "RWANDA" => Ok(Box::new(rwanda::RwandaCalendar)),
        "NG" | "NIGERIA" => Ok(Box::new(nigeria::NigeriaCalendar)),
        "ZA" | "SOUTH_AFRICA" => Ok(Box::new(south_africa::SouthAfricaCalendar)),
        "GB" | "UK" | "UNITED_KINGDOM" => Ok(Box::new(uk::UkCalendar)),
        "US" | "USA" | "UNITED_STATES" => Ok(Box::new(usa::UsaCalendar)),
        _ => Err(ChronosError::InvalidCountryCode(code.to_string())),
    }
}

/// Returns true if the given date is a public holiday in the specified country.
pub fn is_public_holiday(country: &str, date: NaiveDate) -> Result<bool, ChronosError> {
    let cal = calendar_for_country(country)?;
    Ok(cal.is_public_holiday(date))
}

/// Returns the next public holiday strictly after `from` in the specified country.
pub fn next_public_holiday(country: &str, from: NaiveDate) -> Result<(NaiveDate, String), ChronosError> {
    let cal = calendar_for_country(country)?;
    let (date, name) = cal.next_holiday(from);
    Ok((date, name.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_kenya_holidays() {
        // Madaraka Day: June 1, 2026
        let date = NaiveDate::from_ymd_opt(2026, 6, 1).unwrap();
        assert!(is_public_holiday("KE", date).unwrap());
        
        // Madaraka Day falls on Sunday in 2025 (June 1, 2025). Should be observed on Monday (June 2, 2025).
        let sun_2025 = NaiveDate::from_ymd_opt(2025, 6, 1).unwrap();
        let mon_2025 = NaiveDate::from_ymd_opt(2025, 6, 2).unwrap();
        assert!(is_public_holiday("KE", mon_2025).unwrap());
        // Sunday itself is not registered as the public holiday under the observation rule
        assert!(!is_public_holiday("KE", sun_2025).unwrap());
    }

    #[test]
    fn test_invalid_country() {
        assert!(calendar_for_country("XX").is_err());
    }
}
