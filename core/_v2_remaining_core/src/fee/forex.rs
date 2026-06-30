#[derive(Debug, Clone, serde::Serialize)]
pub struct FxRate {
    pub from:         String,
    pub to:           String,
    pub rate:         f64,
    pub source_note:  String,
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct FxResult {
    pub original_amount:   f64,
    pub original_currency: String,
    pub kes_amount:        f64,
    pub rate_used:         f64,
    pub note:              String,
}

/// Default rates (must be overridden by live market data in production)
pub fn default_rates() -> Vec<FxRate> {
    vec![
        FxRate {
            from: "USD".to_string(), to: "KES".to_string(),
            rate: 130.0,
            source_note: "Default rate — use CBK daily rate in production".to_string(),
        },
        FxRate {
            from: "EUR".to_string(), to: "KES".to_string(),
            rate: 140.0,
            source_note: "Default rate".to_string(),
        },
        FxRate {
            from: "GBP".to_string(), to: "KES".to_string(),
            rate: 165.0,
            source_note: "Default rate".to_string(),
        },
        FxRate {
            from: "UGX".to_string(), to: "KES".to_string(),
            rate: 0.034,
            source_note: "Default rate".to_string(),
        },
        FxRate {
            from: "TZS".to_string(), to: "KES".to_string(),
            rate: 0.051,
            source_note: "Default rate".to_string(),
        },
    ]
}

pub fn to_kes(amount: f64, currency: &str, rates: &[FxRate]) -> FxResult {
    let currency_upper = currency.to_uppercase();

    if currency_upper == "KES" || currency_upper == "KSH" {
        return FxResult {
            original_amount: amount, original_currency: "KES".to_string(),
            kes_amount:      amount, rate_used:         1.0,
            note: "Already in KES".to_string(),
        };
    }

    let fx = rates.iter().find(|r|
        r.from.to_uppercase() == currency_upper && r.to == "KES"
    );

    match fx {
        Some(rate) => FxResult {
            original_amount:   amount,
            original_currency: currency_upper.clone(),
            kes_amount:        (amount * rate.rate * 100.0).round() / 100.0,
            rate_used:         rate.rate,
            note:              rate.source_note.clone(),
        },
        None => FxResult {
            original_amount:   amount,
            original_currency: currency_upper,
            kes_amount:        amount,  // cannot convert — return as-is
            rate_used:         1.0,
            note: "Currency not recognized — conversion not applied".to_string(),
        },
    }
}
