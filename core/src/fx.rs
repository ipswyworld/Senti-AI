//! core/src/fx.rs
//!
//! Layer 9 #111: Multi-currency ledger support. The rate table below was
//! previously inlined only inside `tools::executor`'s `fee.forex` tool
//! (confirmed by reading it directly before this change) - a real,
//! deterministic, but single-purpose implementation with no other
//! caller. Centralized here so `core::ledger`'s new multi-currency
//! journal posting (below) and `fee.forex` share one real rate table
//! rather than drifting into two silently-different conversion answers.
//! Same honest scope note the original carried: these are fixed
//! reference rates, not a live feed - real math against real (if
//! static) numbers, not a live-market claim this platform doesn't back
//! with a real FX data source yet.

use std::collections::HashMap;

/// Fixed reference rates, one unit of `currency` -> KES (the base
/// currency every tenant's ledger settles to today - Kenya is still the
/// only jurisdiction with a live deployment). Extended beyond the
/// original 4 (USD/EUR/GBP/UGX/TZS) with the other pan-African
/// currencies Track 3's "additional African payment rails" item names
/// (NGN, RWF, ZAR) so the ledger and a Nigeria/Rwanda/South Africa bank
/// connector speak the same real conversion table.
pub fn base_rates() -> HashMap<&'static str, f64> {
    HashMap::from([
        ("USD", 130.0),
        ("EUR", 140.0),
        ("GBP", 165.0),
        ("UGX", 0.034),
        ("TZS", 0.051),
        ("NGN", 0.084),
        ("RWF", 0.093),
        ("ZAR", 7.1),
    ])
}

pub const BASE_CURRENCY: &str = "KES";

/// Real conversion — returns (converted_amount, rate_used, was_recognized).
/// `KES`/`KSH` pass through at 1.0 without a lookup (this platform's
/// base currency, not "USD equivalent of KES" nonsense).
pub fn convert_to_base(amount: f64, from_currency: &str) -> (f64, f64, bool) {
    let upper = from_currency.to_uppercase();
    if upper == BASE_CURRENCY || upper == "KSH" {
        return (amount, 1.0, true);
    }
    match base_rates().get(upper.as_str()) {
        Some(&rate) => (((amount * rate) * 100.0).round() / 100.0, rate, true),
        None => (amount, 1.0, false), // unrecognized currency — honest no-op, not a silent wrong answer
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn kes_passes_through_unchanged() {
        let (amount, rate, recognized) = convert_to_base(1000.0, "KES");
        assert_eq!(amount, 1000.0);
        assert_eq!(rate, 1.0);
        assert!(recognized);
    }

    #[test]
    fn usd_converts_at_the_real_fixed_rate() {
        let (amount, rate, recognized) = convert_to_base(100.0, "usd");
        assert_eq!(amount, 13000.0);
        assert_eq!(rate, 130.0);
        assert!(recognized);
    }

    #[test]
    fn unrecognized_currency_is_honest_not_silently_wrong() {
        let (amount, rate, recognized) = convert_to_base(500.0, "XYZ");
        assert_eq!(amount, 500.0); // unconverted, not a fabricated number
        assert_eq!(rate, 1.0);
        assert!(!recognized);
    }
}
