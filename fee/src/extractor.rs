use once_cell::sync::Lazy;
use regex::Regex;
use std::collections::HashMap;

/// Extracted inputs from a query string
#[derive(Debug, Default)]
pub struct QueryInputs {
    pub amounts:    Vec<f64>,
    pub percentage: Option<f64>,
    pub months:     Option<u32>,
    pub years:      Option<u32>,
    pub currency:   Option<String>,
    pub expenses:   HashMap<String, f64>,
    pub income:     Option<f64>,
    /// The query says its amount already includes VAT ("VAT-inclusive", "including VAT", "incl. VAT", "VAT
    /// included", "gross of VAT"). Default false: amounts are VAT-exclusive (owner decision 2026-12-18).
    pub vat_inclusive: bool,
}

// Safe: every pattern below is a hardcoded string literal known to be valid
// regex syntax at compile time, so `Regex::new` on it can never fail at
// runtime; `.expect()` documents that invariant instead of silently
// panicking via `.unwrap()`.

static AMOUNT_RE: Lazy<Regex> = Lazy::new(|| {
    Regex::new(r"(?i)(?:kes?|ksh?|usd|eur|gbp|\$|€|£)?\s*(\d[\d,]*(?:\.\d+)?)(?:\s*(?:million|m\b))?")
        .expect("AMOUNT_RE pattern is a valid hardcoded regex")
});

static PCT_RE: Lazy<Regex> = Lazy::new(|| {
    Regex::new(r"(\d+(?:\.\d+)?)\s*%").expect("PCT_RE pattern is a valid hardcoded regex")
});

static MONTHS_RE: Lazy<Regex> = Lazy::new(|| {
    Regex::new(r"(\d+)\s*month(?:s)?").expect("MONTHS_RE pattern is a valid hardcoded regex")
});

static YEARS_RE: Lazy<Regex> = Lazy::new(|| {
    Regex::new(r"(\d+)\s*year(?:s)?").expect("YEARS_RE pattern is a valid hardcoded regex")
});

static INCOME_RE: Lazy<Regex> = Lazy::new(|| {
    Regex::new(r"(?i)(?:earn|salary|income|make|paid|mshahara|gross)\s+(?:of\s+)?(?:kes?|ksh?)?\s*([\d,]+(?:\.\d+)?)")
        .expect("INCOME_RE pattern is a valid hardcoded regex")
});

static CURRENCY_RE: Lazy<Regex> = Lazy::new(|| {
    Regex::new(r"(?i)\b(usd|eur|gbp|tzs|ugx|kes|ksh)\b").expect("CURRENCY_RE pattern is a valid hardcoded regex")
});

static EXPENSE_RE: Lazy<Regex> = Lazy::new(|| {
    Regex::new(r"(?i)(rent|food|transport|savings?|akiba|kodi|chakula|usafiri|loan|debt|school|insurance|electricity|water|fuel)\s+(?:kes?|ksh?)?\s*([\d,]+(?:\.\d+)?)")
        .expect("EXPENSE_RE pattern is a valid hardcoded regex")
});

static VAT_INCLUSIVE_RE: Lazy<Regex> = Lazy::new(|| {
    Regex::new(r"(?i)\b(?:vat[- ]?inclusive|inclusive\s+of\s+vat|incl(?:\.|uding)?\s+vat|vat\s+included|gross\s+of\s+vat)\b")
        .expect("VAT_INCLUSIVE_RE pattern is a valid hardcoded regex")
});

pub fn extract(query: &str) -> QueryInputs {
    let mut inputs = QueryInputs::default();
    inputs.vat_inclusive = VAT_INCLUSIVE_RE.is_match(query);

    // Currency detection
    if let Some(c) = CURRENCY_RE.find(query) {
        let cur = c.as_str().to_uppercase();
        if cur != "KES" && cur != "KSH" {
            inputs.currency = Some(cur);
        }
    }

    // Income extraction
    if let Some(cap) = INCOME_RE.captures(query) {
        if let Ok(v) = cap[1].replace(',', "").parse::<f64>() {
            inputs.income = Some(v);
        }
    }

    // Expense extraction
    for cap in EXPENSE_RE.captures_iter(query) {
        let label = normalize_expense_label(&cap[1]);
        if let Ok(amount) = cap[2].replace(',', "").parse::<f64>() {
            inputs.expenses.insert(label, amount);
        }
    }

    // All numeric amounts
    let q_clean = query.replace(',', "");
    for cap in AMOUNT_RE.captures_iter(&q_clean) {
        if let Ok(v) = cap[1].parse::<f64>() {
            if v > 0.0 { inputs.amounts.push(v); }
        }
    }
    inputs.amounts.dedup();

    // Percentage
    if let Some(cap) = PCT_RE.captures(query) {
        inputs.percentage = cap[1].parse().ok();
    }

    // Months
    if let Some(cap) = MONTHS_RE.captures(query) {
        inputs.months = cap[1].parse().ok();
    }

    // Years → convert to months if months not found
    if let Some(cap) = YEARS_RE.captures(query) {
        if let Ok(y) = cap[1].parse::<u32>() {
            inputs.years = Some(y);
            if inputs.months.is_none() {
                inputs.months = Some(y * 12);
            }
        }
    }

    inputs
}

fn normalize_expense_label(raw: &str) -> String {
    match raw.to_lowercase().as_str() {
        "kodi"    => "rent".to_string(),
        "chakula" => "food".to_string(),
        "usafiri" => "transport".to_string(),
        "akiba" | "savings" | "saving" => "savings".to_string(),
        other     => other.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::extract;

    #[test]
    fn vat_inclusive_is_read_only_when_the_question_says_so() {
        for q in [
            "VAT on 1,160 VAT-inclusive",
            "how much VAT is in KES 1160 inclusive of VAT",
            "price 1160 incl. VAT, what is the VAT",
            "1160 including VAT",
            "1160 with VAT included",
        ] {
            assert!(extract(q).vat_inclusive, "{q}");
        }
        for q in ["VAT on 1000", "VAT on 1000 exclusive of VAT", "calculate 16% VAT for 50,000"] {
            assert!(!extract(q).vat_inclusive, "{q}");
        }
    }
}
