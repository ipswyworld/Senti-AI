pub fn months_to_years(months: u32) -> f64 {
    months as f64 / 12.0
}

pub fn years_to_months(years: f64) -> u32 {
    (years * 12.0).round() as u32
}

pub fn bps_to_rate(bps: f64) -> f64 {
    bps / 10000.0
}

pub fn rate_to_bps(rate: f64) -> f64 {
    rate * 10000.0
}

pub fn pct_to_rate(pct: f64) -> f64 {
    pct / 100.0
}

pub fn rate_to_pct(rate: f64) -> f64 {
    rate * 100.0
}
