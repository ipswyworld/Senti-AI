//! File: platform/chronos/src/lib.rs
//!
//! Senti Chronos Engine — Senti's canonical time intelligence engine.
//! Exposes error types, UTC clocks, and the mockable clock injection mechanism.

// KNOWN PRE-EXISTING DEBT, not a blanket exemption granted lightly: a first
// `cargo clippy --workspace` run under the new workspace-wide
// unwrap_used/panic deny lints (see root Cargo.toml) found 144 pre-existing
// violations in this crate alone (holiday calendar tables, the date parser,
// simulation clock, fiscal calendar). Fixing all of them properly (real
// error propagation instead of unwrap, mostly in const/lookup-table code
// that's very likely infallible in practice but should still say so via
// `expect("reason")` rather than a bare `unwrap()`) is a real, separate task
// — tracked in SENTI_TODO.md — not something to rush through inline while
// wiring up the lint infrastructure itself. This allow is scoped to this
// crate only; new crates and any crate not listed here are held to the
// workspace-wide deny.
#![allow(clippy::unwrap_used, clippy::panic)]

pub mod clock;
pub mod error;
pub mod timezone;
pub mod holidays;
pub mod business_day;
pub mod fiscal;
pub mod market_sessions;
pub mod recurrence;
pub mod duration;
pub mod parser;
pub mod simulation;
pub mod day_counts;
pub mod shifting;
pub mod custom_calendars;
pub mod organization;

use chrono::{DateTime, Utc, FixedOffset, NaiveDateTime, NaiveDate};
use std::sync::{Mutex, OnceLock};

pub use error::ChronosError;
pub use fiscal::FiscalCalendar;
pub use market_sessions::{Market, MarketSession};
pub use recurrence::Recurrence;
pub use duration::FinancialDuration;
pub use simulation::SimulationClock;
pub use day_counts::DayCount;
pub use shifting::BusinessDayConvention;
pub use custom_calendars::{CustomCalendar, CalendarStore, DynamicCalendarStore};
pub use organization::OrganizationClock;

static CALENDAR_STORE: OnceLock<DynamicCalendarStore> = OnceLock::new();

pub fn global_calendar_store() -> &'static DynamicCalendarStore {
    CALENDAR_STORE.get_or_init(DynamicCalendarStore::new)
}

static MOCK_CLOCK: Mutex<Option<DateTime<Utc>>> = Mutex::new(None);

pub struct Chronos;

impl Chronos {
    /// Returns the current UTC time. If a mock clock is set, returns the mock time;
    /// otherwise, returns the actual system UTC clock.
    pub fn utc_now(&self) -> DateTime<Utc> {
        let mock = MOCK_CLOCK.lock().unwrap();
        if let Some(fixed_time) = *mock {
            fixed_time
        } else {
            clock::system_utc_now()
        }
    }

    /// Sets a fixed mock clock time for testing/replay.
    pub fn set_mock_clock(time: DateTime<Utc>) {
        let mut mock = MOCK_CLOCK.lock().unwrap();
        *mock = Some(time);
    }

    /// Clears the fixed mock clock time, reverting to the real system clock.
    pub fn clear_mock_clock() {
        let mut mock = MOCK_CLOCK.lock().unwrap();
        *mock = None;
    }

    // Clock and localized times
    
    pub fn user_now(&self, timezone: &str) -> Result<DateTime<FixedOffset>, ChronosError> {
        self.convert_timezone(self.utc_now(), timezone)
    }

    pub fn market_time(&self, market: Market) -> Result<DateTime<FixedOffset>, ChronosError> {
        let session = market.session();
        self.convert_timezone(self.utc_now(), session.timezone)
    }

    /// Convert a local DateTime in a named IANA timezone back to UTC.
    pub fn local_time(&self, local: NaiveDateTime, tz: &str) -> Result<DateTime<Utc>, ChronosError> {
        timezone::to_utc(local, tz)
    }

    // Timezone conversions

    pub fn convert_timezone(&self, utc: DateTime<Utc>, tz: &str) -> Result<DateTime<FixedOffset>, ChronosError> {
        timezone::to_timezone(utc, tz)
    }

    pub fn is_dst(&self, tz: &str) -> Result<bool, ChronosError> {
        timezone::is_dst(tz, self.utc_now())
    }

    // Market Sessions

    pub fn is_market_open(&self, market: Market) -> bool {
        market.is_open(self.utc_now())
    }

    pub fn next_market_open(&self, market: Market) -> DateTime<Utc> {
        market.next_open(self.utc_now())
    }

    pub fn next_market_close(&self, market: Market) -> DateTime<Utc> {
        market.next_close(self.utc_now())
    }

    pub fn current_session(&self, market: Market) -> &'static str {
        market.current_session_label(self.utc_now())
    }

    pub fn time_until_open(&self, market: Market) -> chrono::Duration {
        market.time_until_open(self.utc_now())
    }

    pub fn time_until_close(&self, market: Market) -> chrono::Duration {
        market.time_until_close(self.utc_now())
    }

    // Business Calendar

    pub fn is_business_day(&self, date: NaiveDate, country: &str) -> Result<bool, ChronosError> {
        business_day::is_business_day(date, country)
    }

    pub fn next_business_day(&self, from: NaiveDate, country: &str) -> Result<NaiveDate, ChronosError> {
        business_day::next_business_day(from, country)
    }

    pub fn add_business_days(&self, from: NaiveDate, n: i32, country: &str) -> Result<NaiveDate, ChronosError> {
        business_day::add_business_days(from, n, country)
    }

    pub fn business_days_between(&self, from: NaiveDate, to: NaiveDate, country: &str) -> Result<i64, ChronosError> {
        business_day::business_days_between(from, to, country)
    }

    // Holidays

    pub fn is_public_holiday(&self, date: NaiveDate, country: &str) -> Result<bool, ChronosError> {
        global_calendar_store().is_public_holiday(country, date)
    }

    pub fn next_public_holiday(&self, from: NaiveDate, country: &str) -> Result<(NaiveDate, String), ChronosError> {
        let store = global_calendar_store();
        let mut custom_next = None;
        if let Some(cal) = store.get_calendar(country)? {
            let mut current = from + chrono::Duration::days(1);
            for _ in 0..1825 {
                if cal.is_public_holiday(current) {
                    custom_next = Some((current, "Custom Holiday".to_string()));
                    break;
                }
                current += chrono::Duration::days(1);
            }
        }

        let country_next = holidays::next_public_holiday(country, from);

        match (custom_next, country_next) {
            (Some((c_date, c_name)), Ok((co_date, co_name))) => {
                if c_date <= co_date {
                    Ok((c_date, c_name))
                } else {
                    Ok((co_date, co_name))
                }
            }
            (Some(c_res), Err(_)) => Ok(c_res),
            (None, co_res) => co_res,
        }
    }

    pub fn register_holiday(&self, calendar_code: &str, date: NaiveDate) -> Result<(), ChronosError> {
        let store = global_calendar_store();
        let code_upper = calendar_code.to_uppercase();
        let mut cal = match store.get_calendar(&code_upper)? {
            Some(existing) => existing,
            None => CustomCalendar::new(&code_upper),
        };
        cal.register_holiday(date);
        store.register_calendar(cal)?;
        Ok(())
    }

    // Fiscal Calendar

    pub fn fiscal_year(&self, date: NaiveDate, cal: &FiscalCalendar) -> i32 {
        cal.fiscal_year(date)
    }

    pub fn fiscal_quarter(&self, date: NaiveDate, cal: &FiscalCalendar) -> u32 {
        cal.fiscal_quarter(date)
    }

    pub fn fiscal_period_label(&self, date: NaiveDate, cal: &FiscalCalendar) -> String {
        cal.period_label(date)
    }

    // Recurrence

    pub fn next_occurrence(&self, from: NaiveDate, recurrence: &Recurrence) -> Result<NaiveDate, ChronosError> {
        recurrence.next_after(from)
    }

    pub fn next_n_occurrences(&self, from: NaiveDate, recurrence: &Recurrence, n: usize) -> Result<Vec<NaiveDate>, ChronosError> {
        recurrence.next_n(from, n)
    }

    // Natural Language Resolution

    pub fn resolve_date(&self, phrase: &str, country: Option<&str>, fiscal: Option<&FiscalCalendar>) -> Result<NaiveDate, ChronosError> {
        let ref_date = self.utc_now().date_naive();
        parser::resolve_date_phrase(phrase, ref_date, country, fiscal)
    }

    pub fn resolve_time_range(&self, start_phrase: &str, end_phrase: &str, country: Option<&str>, fiscal: Option<&FiscalCalendar>) -> Result<(NaiveDate, NaiveDate), ChronosError> {
        let start = self.resolve_date(start_phrase, country, fiscal)?;
        let end = self.resolve_date(end_phrase, country, fiscal)?;
        if start > end {
            return Err(ChronosError::InvalidRange(start.to_string(), end.to_string()));
        }
        Ok((start, end))
    }

    pub fn resolve_range_phrase(&self, phrase: &str, country: Option<&str>, fiscal: Option<&FiscalCalendar>) -> Result<(NaiveDate, NaiveDate), ChronosError> {
        let ref_date = self.utc_now().date_naive();
        parser::resolve_range_phrase(phrase, ref_date, country, fiscal)
    }

    // Durations

    pub fn seconds_until(&self, target: DateTime<Utc>) -> i64 {
        (target - self.utc_now()).num_seconds()
    }

    pub fn seconds_since(&self, past: DateTime<Utc>) -> i64 {
        (self.utc_now() - past).num_seconds()
    }

    // Simulation

    pub fn simulation_clock(&self) -> SimulationClock {
        SimulationClock::new(self.utc_now())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;

    #[test]
    fn test_mock_clock_injection() {
        let c = Chronos;
        let fixed = Utc.with_ymd_and_hms(2026, 6, 30, 22, 30, 0).unwrap();
        Chronos::set_mock_clock(fixed);
        assert_eq!(c.utc_now(), fixed);
        
        Chronos::clear_mock_clock();
        assert!(c.utc_now() != fixed);
    }

    #[test]
    fn test_register_holiday_and_is_business_day() {
        let c = Chronos;
        let date = NaiveDate::from_ymd_opt(2026, 7, 2).unwrap(); // Thursday
        
        // Initially it's a business day in US
        assert!(c.is_business_day(date, "US").unwrap());

        // Register custom holiday on US calendar
        c.register_holiday("US", date).unwrap();

        // Now it should NOT be a business day, and it should be a public holiday
        assert!(!c.is_business_day(date, "US").unwrap());
        assert!(c.is_public_holiday(date, "US").unwrap());
    }

    #[test]
    fn test_resolve_time_range() {
        let c = Chronos;
        let fixed = Utc.with_ymd_and_hms(2026, 6, 15, 12, 0, 0).unwrap();
        Chronos::set_mock_clock(fixed);

        let (start, end) = c.resolve_time_range("today", "tomorrow", None, None).unwrap();
        assert_eq!(start, NaiveDate::from_ymd_opt(2026, 6, 15).unwrap());
        assert_eq!(end, NaiveDate::from_ymd_opt(2026, 6, 16).unwrap());

        // Test invalid range
        let err = c.resolve_time_range("tomorrow", "today", None, None);
        assert!(err.is_err());

        Chronos::clear_mock_clock();
    }
}
