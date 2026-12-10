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
//!
//! P0-B (audit 2026-12-08): rates and amounts are exact decimals (`rust_decimal::Decimal`), not f64. A converted
//! amount is rounded half away from zero to 2 decimal places, which is what the ledger stores (NUMERIC(18,2)).

use std::collections::HashMap;

use rust_decimal::{Decimal, RoundingStrategy};

/// Fixed reference rates, one unit of `currency` -> KES (the base
/// currency every tenant's ledger settles to today - Kenya is still the
/// only jurisdiction with a live deployment). Extended beyond the
/// original 4 (USD/EUR/GBP/UGX/TZS) with the other pan-African
/// currencies Track 3's "additional African payment rails" item names
/// (NGN, RWF, ZAR) so the ledger and a Nigeria/Rwanda/South Africa bank
/// connector speak the same real conversion table.
pub fn base_rates() -> HashMap<&'static str, Decimal> {
    HashMap::from([
        ("USD", Decimal::new(130, 0)),
        ("EUR", Decimal::new(140, 0)),
        ("GBP", Decimal::new(165, 0)),
        ("UGX", Decimal::new(34, 3)),   // 0.034
        ("TZS", Decimal::new(51, 3)),   // 0.051
        ("NGN", Decimal::new(84, 3)),   // 0.084
        ("RWF", Decimal::new(93, 3)),   // 0.093
        ("ZAR", Decimal::new(71, 1)),   // 7.1
    ])
}

pub const BASE_CURRENCY: &str = "KES";

/// Round a money amount to cents, half away from zero.
pub fn to_cents(amount: Decimal) -> Decimal {
    amount.round_dp_with_strategy(2, RoundingStrategy::MidpointAwayFromZero)
}

/// Real conversion — returns (converted_amount, rate_used, was_recognized).
/// `KES`/`KSH` pass through at 1 without a lookup (this platform's
/// base currency, not "USD equivalent of KES" nonsense).
pub fn convert_to_base(amount: Decimal, from_currency: &str) -> (Decimal, Decimal, bool) {
    let upper = from_currency.to_uppercase();
    if upper == BASE_CURRENCY || upper == "KSH" {
        return (amount, Decimal::ONE, true);
    }
    match base_rates().get(upper.as_str()) {
        Some(&rate) => (to_cents(amount * rate), rate, true),
        None => (amount, Decimal::ONE, false), // unrecognized currency — honest no-op, not a silent wrong answer
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;
    use std::str::FromStr;

    fn dec(s: &str) -> Decimal {
        Decimal::from_str(s).unwrap()
    }

    #[test]
    fn kes_passes_through_unchanged() {
        let (amount, rate, recognized) = convert_to_base(dec("1000"), "KES");
        assert_eq!(amount, dec("1000"));
        assert_eq!(rate, Decimal::ONE);
        assert!(recognized);
    }

    #[test]
    fn usd_converts_at_the_real_fixed_rate() {
        let (amount, rate, recognized) = convert_to_base(dec("100"), "usd");
        assert_eq!(amount, dec("13000"));
        assert_eq!(rate, dec("130"));
        assert!(recognized);
    }

    #[test]
    fn conversion_is_exact_and_rounds_half_away_from_zero() {
        // 1,234,567 UGX x 0.034 = 41,975.278 -> 41,975.28
        assert_eq!(convert_to_base(dec("1234567"), "UGX").0, dec("41975.28"));
        // 0.05 ZAR x 7.1 = 0.355 -> 0.36 (f64 would see 0.35499999... and round down)
        assert_eq!(convert_to_base(dec("0.05"), "ZAR").0, dec("0.36"));
    }

    #[test]
    fn unrecognized_currency_is_honest_not_silently_wrong() {
        let (amount, rate, recognized) = convert_to_base(dec("500"), "XYZ");
        assert_eq!(amount, dec("500")); // unconverted, not a fabricated number
        assert_eq!(rate, Decimal::ONE);
        assert!(!recognized);
    }
}
