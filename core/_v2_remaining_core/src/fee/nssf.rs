use crate::fee::rates::RateSet;

#[derive(Debug, Clone, serde::Serialize)]
pub struct NssfResult {
    pub gross:              f64,
    pub employee_contrib:   f64,
    pub employer_contrib:   f64,
    pub total_contrib:      f64,
}

pub fn calculate(gross: f64, rates: &RateSet) -> NssfResult {
    let mut employee = 0.0_f64;
    let mut employer = 0.0_f64;
    let mut remaining = gross;

    for tier in &rates.nssf_tiers {
        if remaining <= 0.0 { break; }
        let tier_size = tier.to - tier.from;
        let taxable   = remaining.min(tier_size);
        employee     += taxable * tier.employee_rate;
        employer     += taxable * tier.employer_rate;
        remaining    -= taxable;
    }

    let employee = (employee * 100.0).round() / 100.0;
    let employer = (employer * 100.0).round() / 100.0;

    NssfResult {
        gross, employee_contrib: employee,
        employer_contrib: employer,
        total_contrib: ((employee + employer) * 100.0).round() / 100.0,
    }
}
