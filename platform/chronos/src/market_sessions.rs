//! File: platform/chronos/src/market_sessions.rs
//!
//! Market session registry for international exchanges. Handles timezone-aware
//! opening/closing times, trading days, and session states.

use chrono::{DateTime, Utc, NaiveDate, NaiveTime, Weekday, Datelike};
use serde::{Serialize, Deserialize};
use crate::timezone;
use crate::holidays;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum Market {
    NSE,        // Nairobi Securities Exchange — UTC+3
    NYSE,       // New York Stock Exchange — Eastern Time (DST-aware)
    NASDAQ,
    LSE,        // London Stock Exchange — GMT/BST
    JSE,        // Johannesburg Stock Exchange — UTC+2
    NGX,        // Nigerian Exchange Group — UTC+1
    TSX,        // Toronto Stock Exchange
    ASX,        // Australian Securities Exchange — AEST/AEDT
    TOKY,       // Tokyo Stock Exchange — UTC+9
    HKEX,       // Hong Kong — UTC+8
    SGX,        // Singapore — UTC+8
    BSE,        // Bombay — IST UTC+5:30
    CRYPTO,     // 24/7 (always open, no sessions)
    FOREX,      // 24/5 (closed weekends)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MarketSession {
    pub open_utc: NaiveTime,
    pub close_utc: NaiveTime,
    pub timezone: &'static str,
    pub trading_days: Vec<Weekday>,
}

impl Market {
    /// Returns the market session configuration using standard winter offsets.
    pub fn session(&self) -> MarketSession {
        let (open_local, close_local) = self.local_hours();
        let tz = self.timezone_str();
        
        // Use standard Jan 1st of current year to compute winter UTC time
        let year = Utc::now().year();
        let standard_jan_1_open = NaiveDate::from_ymd_opt(year, 1, 1).unwrap().and_time(open_local);
        let open_utc = match timezone::to_utc(standard_jan_1_open, tz) {
            Ok(dt) => dt.time(),
            Err(_) => open_local,
        };
        
        let standard_jan_1_close = NaiveDate::from_ymd_opt(year, 1, 1).unwrap().and_time(close_local);
        let close_utc = match timezone::to_utc(standard_jan_1_close, tz) {
            Ok(dt) => dt.time(),
            Err(_) => close_local,
        };
        
        MarketSession {
            open_utc,
            close_utc,
            timezone: tz,
            trading_days: self.default_trading_days(),
        }
    }

    /// Returns true if the market is open at the specified UTC time.
    pub fn is_open(&self, utc: DateTime<Utc>) -> bool {
        if *self == Market::CRYPTO {
            return true;
        }
        
        let session = self.session();
        let local_dt = match timezone::to_timezone(utc, session.timezone) {
            Ok(dt) => dt,
            Err(_) => return false,
        };
        
        let weekday = local_dt.weekday();
        if !session.trading_days.contains(&weekday) {
            return false;
        }

        // Check if exchange holiday
        if !self.is_trading_day(local_dt.date_naive()) {
            return false;
        }
        
        if *self == Market::FOREX {
            return true; // 24 hours on trading days
        }
        
        let (open_local, close_local) = self.local_hours();
        let local_time = local_dt.time();
        local_time >= open_local && local_time < close_local
    }

    /// Returns true if the calendar date is a trading day for this market.
    pub fn is_trading_day(&self, date: NaiveDate) -> bool {
        let session = self.session();
        if !session.trading_days.contains(&date.weekday()) {
            return false;
        }
        if *self == Market::CRYPTO {
            return true;
        }
        if let Some(country) = self.country_code() {
            if let Ok(is_h) = holidays::is_public_holiday(country, date) {
                return !is_h;
            }
        }
        true
    }

    /// Returns the next market open time strictly after `from`.
    pub fn next_open(&self, from: DateTime<Utc>) -> DateTime<Utc> {
        let mut current_date = from.date_naive();
        let (open_local, _) = self.local_hours();
        let tz = self.timezone_str();

        loop {
            if self.is_trading_day(current_date) {
                let local_open = current_date.and_time(open_local);
                if let Ok(open_utc) = timezone::to_utc(local_open, tz) {
                    if open_utc > from {
                        return open_utc;
                    }
                }
            }
            current_date += chrono::Duration::days(1);
        }
    }

    /// Returns the next market close time strictly after `from`.
    pub fn next_close(&self, from: DateTime<Utc>) -> DateTime<Utc> {
        let mut current_date = from.date_naive();
        let (_, close_local) = self.local_hours();
        let tz = self.timezone_str();

        loop {
            if self.is_trading_day(current_date) {
                let local_close = current_date.and_time(close_local);
                if let Ok(close_utc) = timezone::to_utc(local_close, tz) {
                    if close_utc > from {
                        return close_utc;
                    }
                }
            }
            current_date += chrono::Duration::days(1);
        }
    }

    /// Duration until the next market open.
    pub fn time_until_open(&self, from: DateTime<Utc>) -> chrono::Duration {
        self.next_open(from) - from
    }

    /// Duration until the next market close.
    pub fn time_until_close(&self, from: DateTime<Utc>) -> chrono::Duration {
        self.next_close(from) - from
    }

    /// Returns the current session label: "pre-market", "regular", "after-hours", "closed".
    pub fn current_session_label(&self, from: DateTime<Utc>) -> &'static str {
        if *self == Market::CRYPTO {
            return "regular";
        }
        
        let tz = self.timezone_str();
        let local_dt = match timezone::to_timezone(from, tz) {
            Ok(dt) => dt,
            Err(_) => return "closed",
        };

        if !self.is_trading_day(local_dt.date_naive()) {
            return "closed";
        }

        let local_time = local_dt.time();
        
        if *self == Market::NYSE || *self == Market::NASDAQ {
            // NYSE/NASDAQ have pre-market (04:00 - 09:30) and after-hours (16:00 - 20:00)
            let pre_open = NaiveTime::from_hms_opt(4, 0, 0).unwrap();
            let regular_open = NaiveTime::from_hms_opt(9, 30, 0).unwrap();
            let regular_close = NaiveTime::from_hms_opt(16, 0, 0).unwrap();
            let after_close = NaiveTime::from_hms_opt(20, 0, 0).unwrap();

            if local_time >= pre_open && local_time < regular_open {
                "pre-market"
            } else if local_time >= regular_open && local_time < regular_close {
                "regular"
            } else if local_time >= regular_close && local_time < after_close {
                "after-hours"
            } else {
                "closed"
            }
        } else {
            let (open_local, close_local) = self.local_hours();
            if local_time >= open_local && local_time < close_local {
                "regular"
            } else {
                "closed"
            }
        }
    }

    // Helper functions:
    fn local_hours(&self) -> (NaiveTime, NaiveTime) {
        match self {
            Market::NSE => (NaiveTime::from_hms_opt(9, 0, 0).unwrap(), NaiveTime::from_hms_opt(15, 30, 0).unwrap()),
            Market::NYSE | Market::NASDAQ | Market::TSX => (NaiveTime::from_hms_opt(9, 30, 0).unwrap(), NaiveTime::from_hms_opt(16, 0, 0).unwrap()),
            Market::LSE => (NaiveTime::from_hms_opt(8, 0, 0).unwrap(), NaiveTime::from_hms_opt(16, 30, 0).unwrap()),
            Market::JSE => (NaiveTime::from_hms_opt(9, 0, 0).unwrap(), NaiveTime::from_hms_opt(17, 0, 0).unwrap()),
            Market::NGX => (NaiveTime::from_hms_opt(9, 30, 0).unwrap(), NaiveTime::from_hms_opt(14, 30, 0).unwrap()),
            Market::ASX => (NaiveTime::from_hms_opt(10, 0, 0).unwrap(), NaiveTime::from_hms_opt(16, 0, 0).unwrap()),
            Market::TOKY => (NaiveTime::from_hms_opt(9, 0, 0).unwrap(), NaiveTime::from_hms_opt(15, 0, 0).unwrap()),
            Market::HKEX => (NaiveTime::from_hms_opt(9, 30, 0).unwrap(), NaiveTime::from_hms_opt(16, 0, 0).unwrap()),
            Market::SGX => (NaiveTime::from_hms_opt(9, 0, 0).unwrap(), NaiveTime::from_hms_opt(17, 0, 0).unwrap()),
            Market::BSE => (NaiveTime::from_hms_opt(9, 15, 0).unwrap(), NaiveTime::from_hms_opt(15, 30, 0).unwrap()),
            Market::CRYPTO | Market::FOREX => (NaiveTime::from_hms_opt(0, 0, 0).unwrap(), NaiveTime::from_hms_opt(23, 59, 59).unwrap()),
        }
    }

    fn timezone_str(&self) -> &'static str {
        match self {
            Market::NSE => "Africa/Nairobi",
            Market::NYSE | Market::NASDAQ => "America/New_York",
            Market::LSE => "Europe/London",
            Market::JSE => "Africa/Johannesburg",
            Market::NGX => "Africa/Lagos",
            Market::TSX => "America/Toronto",
            Market::ASX => "Australia/Sydney",
            Market::TOKY => "Asia/Tokyo",
            Market::HKEX => "Asia/Hong_Kong",
            Market::SGX => "Asia/Singapore",
            Market::BSE => "Asia/Kolkata",
            Market::CRYPTO | Market::FOREX => "UTC",
        }
    }

    fn default_trading_days(&self) -> Vec<Weekday> {
        match self {
            Market::CRYPTO => vec![Weekday::Mon, Weekday::Tue, Weekday::Wed, Weekday::Thu, Weekday::Fri, Weekday::Sat, Weekday::Sun],
            _ => vec![Weekday::Mon, Weekday::Tue, Weekday::Wed, Weekday::Thu, Weekday::Fri],
        }
    }

    fn country_code(&self) -> Option<&'static str> {
        match self {
            Market::NSE => Some("KE"),
            Market::NYSE | Market::NASDAQ => Some("US"),
            Market::LSE => Some("GB"),
            Market::JSE => Some("ZA"),
            Market::NGX => Some("NG"),
            _ => None, // Falls back to standard weekday checks
        }
    }
}

// Top level functions:

pub fn is_market_open(market: Market, utc: DateTime<Utc>) -> bool {
    market.is_open(utc)
}

pub fn next_market_open(market: Market, utc: DateTime<Utc>) -> DateTime<Utc> {
    market.next_open(utc)
}

pub fn current_session(market: Market, utc: DateTime<Utc>) -> &'static str {
    market.current_session_label(utc)
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;

    #[test]
    fn test_nse_open_close() {
        // NSE: 09:00 - 15:30 EAT (UTC+3)
        // A Tuesday at 10:00 UTC (13:00 EAT) should be open
        let utc = Utc.with_ymd_and_hms(2026, 6, 30, 10, 0, 0).unwrap();
        assert!(is_market_open(Market::NSE, utc));

        // A Tuesday at 18:00 UTC (21:00 EAT) should be closed
        let utc_closed = Utc.with_ymd_and_hms(2026, 6, 30, 18, 0, 0).unwrap();
        assert!(!is_market_open(Market::NSE, utc_closed));
    }

    #[test]
    fn test_crypto_always_open() {
        let utc = Utc.with_ymd_and_hms(2026, 6, 28, 4, 0, 0).unwrap(); // Sunday
        assert!(is_market_open(Market::CRYPTO, utc));
    }
}
