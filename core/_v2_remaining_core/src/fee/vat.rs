#[derive(Debug, Clone, serde::Serialize)]
pub struct VatResult {
    pub exclusive:   f64,
    pub vat_amount:  f64,
    pub inclusive:   f64,
    pub rate_pct:    f64,
}

pub fn from_exclusive(exclusive: f64, rate: f64) -> VatResult {
    let vat  = (exclusive * rate * 100.0).round() / 100.0;
    VatResult {
        exclusive, vat_amount: vat,
        inclusive: ((exclusive + vat) * 100.0).round() / 100.0,
        rate_pct: rate * 100.0,
    }
}

pub fn from_inclusive(inclusive: f64, rate: f64) -> VatResult {
    let exclusive = (inclusive / (1.0 + rate) * 100.0).round() / 100.0;
    let vat       = ((inclusive - exclusive) * 100.0).round() / 100.0;
    VatResult {
        exclusive, vat_amount: vat,
        inclusive: (inclusive * 100.0).round() / 100.0,
        rate_pct: rate * 100.0,
    }
}
