pub mod kenya_2025;

#[derive(Debug, Clone)]
pub struct PayeBand {
    pub from:  f64,
    pub to:    f64,
    pub rate:  f64,
}

#[derive(Debug, Clone)]
pub struct NssfTier {
    pub from:          f64,
    pub to:            f64,
    pub employee_rate: f64,
    pub employer_rate: f64,
}

#[derive(Debug, Clone)]
pub struct RateSet {
    pub version:           u32,
    pub effective_from:    &'static str,
    pub paye_bands:        Vec<PayeBand>,
    pub personal_relief:   f64,
    pub nssf_tiers:        Vec<NssfTier>,
    pub sha_rate:          f64,
    pub housing_levy_rate: f64,
    pub tot_rate:          f64,
    pub vat_standard:      f64,
    pub par_30_limit:      f64,
    pub par_90_limit:      f64,
    pub sasra_core_capital_min: f64,
}

pub fn get(version: u32) -> &'static RateSet {
    match version {
        7 | _ => &kenya_2025::RATES,
    }
}

pub fn current() -> &'static RateSet {
    &kenya_2025::RATES
}
