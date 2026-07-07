// File: platform/chronos/wasm/src/lib.rs
// Senti Chronos Engine Client-Side WASM Library

use wasm_bindgen::prelude::*;
use serde::{Serialize, Deserialize};
use chrono::NaiveDate;
use senti_chronos::{Chronos, Market, DayCount};

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct DateRangeResult {
    pub start: String,
    pub end: String,
}

// --- Internal Business Logic (Exposes standard Rust types for clean unit testing) ---

fn parse_date_internal(date_str: &str) -> Result<NaiveDate, String> {
    NaiveDate::parse_from_str(date_str, "%Y-%m-%d")
        .map_err(|e| format!("Invalid date format '{}' (expected YYYY-MM-DD): {}", date_str, e))
}

fn parse_market_internal(market_str: &str) -> Result<Market, String> {
    match market_str.to_uppercase().as_str() {
        "NSE" => Ok(Market::NSE),
        "NYSE" => Ok(Market::NYSE),
        "NASDAQ" => Ok(Market::NASDAQ),
        "LSE" => Ok(Market::LSE),
        "JSE" => Ok(Market::JSE),
        "NGX" => Ok(Market::NGX),
        "TSX" => Ok(Market::TSX),
        "ASX" => Ok(Market::ASX),
        "TOKY" => Ok(Market::TOKY),
        "HKEX" => Ok(Market::HKEX),
        "SGX" => Ok(Market::SGX),
        "BSE" => Ok(Market::BSE),
        "CRYPTO" => Ok(Market::CRYPTO),
        "FOREX" => Ok(Market::FOREX),
        _ => Err(format!("Unknown market: {}", market_str)),
    }
}

fn parse_day_count_internal(convention_str: &str) -> Result<DayCount, String> {
    match convention_str.to_lowercase().replace("/", "").replace("_", "").replace("-", "").as_str() {
        "thirty360" | "30360" => Ok(DayCount::Thirty360),
        "thirty360european" | "30e360" | "30european360" => Ok(DayCount::Thirty360European),
        "actualactual" | "actact" | "actualactualisda" => Ok(DayCount::ActualActual),
        "actual360" | "act360" => Ok(DayCount::Actual360),
        "actual365" | "act365" | "act365fixed" => Ok(DayCount::Actual365),
        _ => Err(format!("Unknown day count convention: {}", convention_str)),
    }
}

pub fn is_business_day_internal(date_str: &str, country: &str) -> Result<bool, String> {
    let date = parse_date_internal(date_str)?;
    let chronos = Chronos;
    chronos.is_business_day(date, country)
        .map_err(|e| format!("Error checking business day: {:?}", e))
}

pub fn add_business_days_internal(date_str: &str, days: i32, country: &str) -> Result<String, String> {
    let date = parse_date_internal(date_str)?;
    let chronos = Chronos;
    let res = chronos.add_business_days(date, days, country)
        .map_err(|e| format!("Error adding business days: {:?}", e))?;
    Ok(res.to_string())
}

pub fn next_business_day_internal(date_str: &str, country: &str) -> Result<String, String> {
    let date = parse_date_internal(date_str)?;
    let chronos = Chronos;
    let res = chronos.next_business_day(date, country)
        .map_err(|e| format!("Error finding next business day: {:?}", e))?;
    Ok(res.to_string())
}

pub fn is_market_open_internal(market_str: &str) -> Result<bool, String> {
    let market = parse_market_internal(market_str)?;
    let chronos = Chronos;
    Ok(chronos.is_market_open(market))
}

pub fn time_until_open_internal(market_str: &str) -> Result<f64, String> {
    let market = parse_market_internal(market_str)?;
    let chronos = Chronos;
    Ok(chronos.time_until_open(market).num_seconds() as f64)
}

pub fn time_until_close_internal(market_str: &str) -> Result<f64, String> {
    let market = parse_market_internal(market_str)?;
    let chronos = Chronos;
    Ok(chronos.time_until_close(market).num_seconds() as f64)
}

pub fn resolve_date_phrase_internal(phrase: &str, ref_date_str: &str) -> Result<String, String> {
    let ref_date = parse_date_internal(ref_date_str)?;
    let date = senti_chronos::parser::resolve_date_phrase(phrase, ref_date, None, None)
        .map_err(|e| format!("Error resolving date phrase: {:?}", e))?;
    Ok(date.to_string())
}

pub fn resolve_time_range_internal(phrase: &str, ref_date_str: &str) -> Result<DateRangeResult, String> {
    let ref_date = parse_date_internal(ref_date_str)?;
    let (start, end) = senti_chronos::parser::resolve_range_phrase(phrase, ref_date, None, None)
        .map_err(|e| format!("Error resolving range phrase: {:?}", e))?;
    Ok(DateRangeResult {
        start: start.to_string(),
        end: end.to_string(),
    })
}

pub fn year_fraction_internal(from_str: &str, to_str: &str, convention_str: &str) -> Result<f64, String> {
    let from = parse_date_internal(from_str)?;
    let to = parse_date_internal(to_str)?;
    let day_count = parse_day_count_internal(convention_str)?;
    day_count.year_fraction(from, to)
        .map_err(|e| format!("Error calculating year fraction: {:?}", e))
}

// --- WASM Bindgen Exports ---

#[wasm_bindgen]
pub fn is_business_day(date_str: &str, country: &str) -> Result<bool, JsValue> {
    #[cfg(feature = "console_error_panic_hook")]
    console_error_panic_hook::set_once();

    is_business_day_internal(date_str, country).map_err(|e| JsValue::from_str(&e))
}

#[wasm_bindgen]
pub fn add_business_days(date_str: &str, days: i32, country: &str) -> Result<String, JsValue> {
    #[cfg(feature = "console_error_panic_hook")]
    console_error_panic_hook::set_once();

    add_business_days_internal(date_str, days, country).map_err(|e| JsValue::from_str(&e))
}

#[wasm_bindgen]
pub fn next_business_day(date_str: &str, country: &str) -> Result<String, JsValue> {
    #[cfg(feature = "console_error_panic_hook")]
    console_error_panic_hook::set_once();

    next_business_day_internal(date_str, country).map_err(|e| JsValue::from_str(&e))
}

#[wasm_bindgen]
pub fn is_market_open(market_str: &str) -> Result<bool, JsValue> {
    #[cfg(feature = "console_error_panic_hook")]
    console_error_panic_hook::set_once();

    is_market_open_internal(market_str).map_err(|e| JsValue::from_str(&e))
}

#[wasm_bindgen]
pub fn time_until_open(market_str: &str) -> Result<f64, JsValue> {
    #[cfg(feature = "console_error_panic_hook")]
    console_error_panic_hook::set_once();

    time_until_open_internal(market_str).map_err(|e| JsValue::from_str(&e))
}

#[wasm_bindgen]
pub fn time_until_close(market_str: &str) -> Result<f64, JsValue> {
    #[cfg(feature = "console_error_panic_hook")]
    console_error_panic_hook::set_once();

    time_until_close_internal(market_str).map_err(|e| JsValue::from_str(&e))
}

#[wasm_bindgen]
pub fn resolve_date_phrase(phrase: &str, ref_date_str: &str) -> Result<String, JsValue> {
    #[cfg(feature = "console_error_panic_hook")]
    console_error_panic_hook::set_once();

    resolve_date_phrase_internal(phrase, ref_date_str).map_err(|e| JsValue::from_str(&e))
}

#[wasm_bindgen]
pub fn resolve_time_range(phrase: &str, ref_date_str: &str) -> Result<JsValue, JsValue> {
    #[cfg(feature = "console_error_panic_hook")]
    console_error_panic_hook::set_once();

    let res = resolve_time_range_internal(phrase, ref_date_str).map_err(|e| JsValue::from_str(&e))?;
    serde_wasm_bindgen::to_value(&res)
        .map_err(|e| JsValue::from_str(&format!("Serialization failed: {}", e)))
}

#[wasm_bindgen]
pub fn year_fraction(from_str: &str, to_str: &str, convention_str: &str) -> Result<f64, JsValue> {
    #[cfg(feature = "console_error_panic_hook")]
    console_error_panic_hook::set_once();

    year_fraction_internal(from_str, to_str, convention_str).map_err(|e| JsValue::from_str(&e))
}

// --- Native Unit Tests ---

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_date_parsing() {
        let date = parse_date_internal("2026-07-02").unwrap();
        assert_eq!(date.to_string(), "2026-07-02");
        assert!(parse_date_internal("invalid").is_err());
    }

    #[test]
    fn test_is_business_day() {
        // July 2, 2026 is Thursday
        assert_eq!(is_business_day_internal("2026-07-02", "US").unwrap(), true);
        // July 4, 2026 is Saturday
        assert_eq!(is_business_day_internal("2026-07-04", "US").unwrap(), false);
    }

    #[test]
    fn test_add_business_days() {
        // Thursday -> 1 business day -> Monday, July 6 (since July 3 is Independence Day observed holiday in US)
        assert_eq!(add_business_days_internal("2026-07-02", 1, "US").unwrap(), "2026-07-06");
    }

    #[test]
    fn test_market_open_close() {
        // Crypto is always open
        assert_eq!(is_market_open_internal("CRYPTO").unwrap(), true);
        assert!(time_until_open_internal("CRYPTO").is_ok());
        assert!(time_until_close_internal("CRYPTO").is_ok());
    }

    #[test]
    fn test_resolve_date_phrase() {
        let res = resolve_date_phrase_internal("tomorrow", "2026-07-02").unwrap();
        assert_eq!(res, "2026-07-03");
    }

    #[test]
    fn test_resolve_time_range() {
        let range = resolve_time_range_internal("this month", "2026-07-02").unwrap();
        assert_eq!(range.start, "2026-07-01");
        assert_eq!(range.end, "2026-07-31");
    }

    #[test]
    fn test_day_counts() {
        let frac = year_fraction_internal("2026-01-01", "2026-07-01", "30/360").unwrap();
        assert!((frac - 0.5).abs() < 1e-6);
    }
}
