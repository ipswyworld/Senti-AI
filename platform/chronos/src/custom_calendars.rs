//! File: platform/chronos/src/custom_calendars.rs
//!
//! Dynamic custom calendar registry.
//! Allows registering custom holidays and business day definitions at runtime.

use std::collections::{HashMap, HashSet};
use std::sync::RwLock;
use chrono::{NaiveDate, Datelike, Weekday};
use serde::{Serialize, Deserialize};
use crate::error::ChronosError;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CustomCalendar {
    pub code: String,
    pub holidays: HashSet<NaiveDate>,
    pub weekends: HashSet<Weekday>,
}

impl CustomCalendar {
    /// Creates a new custom calendar with Saturday and Sunday as weekends by default.
    pub fn new(code: &str) -> Self {
        let mut weekends = HashSet::new();
        weekends.insert(Weekday::Sat);
        weekends.insert(Weekday::Sun);
        Self {
            code: code.to_uppercase(),
            holidays: HashSet::new(),
            weekends,
        }
    }

    /// Sets the list of custom holidays.
    pub fn with_holidays(mut self, holidays: HashSet<NaiveDate>) -> Self {
        self.holidays = holidays;
        self
    }

    /// Sets the weekend days.
    pub fn with_weekends(mut self, weekends: HashSet<Weekday>) -> Self {
        self.weekends = weekends;
        self
    }

    /// Registers a single holiday.
    pub fn register_holiday(&mut self, date: NaiveDate) {
        self.holidays.insert(date);
    }

    /// Checks if the date is a business day (not a weekend, not a custom holiday).
    pub fn is_business_day(&self, date: NaiveDate) -> bool {
        let wd = date.weekday();
        if self.weekends.contains(&wd) {
            return false;
        }
        !self.holidays.contains(&date)
    }

    /// Checks if the date is a registered holiday.
    pub fn is_public_holiday(&self, date: NaiveDate) -> bool {
        self.holidays.contains(&date)
    }
}

pub trait CalendarStore: Send + Sync {
    /// Returns the calendar for the given code, if registered.
    fn get_calendar(&self, code: &str) -> Result<Option<CustomCalendar>, ChronosError>;

    /// Registers a custom calendar in the store.
    fn register_calendar(&self, calendar: CustomCalendar) -> Result<(), ChronosError>;

    /// Checks if a date is a business day for the specified calendar code (fallback to country calendar if not registered).
    fn is_business_day(&self, code: &str, date: NaiveDate) -> Result<bool, ChronosError>;

    /// Checks if a date is a holiday/weekend for the specified calendar code (fallback to country calendar if not registered).
    fn is_public_holiday(&self, code: &str, date: NaiveDate) -> Result<bool, ChronosError>;
}

pub struct DynamicCalendarStore {
    calendars: RwLock<HashMap<String, CustomCalendar>>,
}

impl DynamicCalendarStore {
    /// Creates a new empty dynamic calendar store.
    pub fn new() -> Self {
        Self {
            calendars: RwLock::new(HashMap::new()),
        }
    }
}

impl Default for DynamicCalendarStore {
    fn default() -> Self {
        Self::new()
    }
}

impl CalendarStore for DynamicCalendarStore {
    fn get_calendar(&self, code: &str) -> Result<Option<CustomCalendar>, ChronosError> {
        let guard = self.calendars.read().map_err(|e| ChronosError::CalendarError(e.to_string()))?;
        Ok(guard.get(&code.to_uppercase()).cloned())
    }

    fn register_calendar(&self, calendar: CustomCalendar) -> Result<(), ChronosError> {
        let mut guard = self.calendars.write().map_err(|e| ChronosError::CalendarError(e.to_string()))?;
        guard.insert(calendar.code.to_uppercase(), calendar);
        Ok(())
    }

    fn is_business_day(&self, code: &str, date: NaiveDate) -> Result<bool, ChronosError> {
        let code_upper = code.to_uppercase();
        // Check registered custom calendars first
        {
            let guard = self.calendars.read().map_err(|e| ChronosError::CalendarError(e.to_string()))?;
            if let Some(cal) = guard.get(&code_upper) {
                return Ok(cal.is_business_day(date));
            }
        }
        // Fallback to standard country business day logic
        let weekday = date.weekday();
        let is_weekend = weekday == Weekday::Sat || weekday == Weekday::Sun;
        let is_holiday = crate::holidays::is_public_holiday(&code_upper, date)?;
        Ok(!is_holiday && !is_weekend)
    }

    fn is_public_holiday(&self, code: &str, date: NaiveDate) -> Result<bool, ChronosError> {
        let code_upper = code.to_uppercase();
        // Check registered custom calendars first
        {
            let guard = self.calendars.read().map_err(|e| ChronosError::CalendarError(e.to_string()))?;
            if let Some(cal) = guard.get(&code_upper) {
                return Ok(cal.is_public_holiday(date));
            }
        }
        // Fallback to standard country holiday logic
        crate::holidays::is_public_holiday(&code_upper, date)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_custom_calendar() {
        let mut cal = CustomCalendar::new("MY_CORP");
        let date = NaiveDate::from_ymd_opt(2026, 7, 2).unwrap(); // Thursday
        assert!(cal.is_business_day(date));
        
        cal.register_holiday(date);
        assert!(!cal.is_business_day(date));
        assert!(cal.is_public_holiday(date));
    }

    #[test]
    fn test_dynamic_calendar_store() {
        let store = DynamicCalendarStore::new();
        let date = NaiveDate::from_ymd_opt(2026, 7, 2).unwrap();

        // Initially business day in US (standard country fallback)
        assert!(store.is_business_day("US", date).unwrap());

        // Register custom calendar
        let mut custom = CustomCalendar::new("US");
        custom.register_holiday(date);
        store.register_calendar(custom).unwrap();

        // Now it's not a business day because the custom US calendar overrides it
        assert!(!store.is_business_day("US", date).unwrap());
    }
}
