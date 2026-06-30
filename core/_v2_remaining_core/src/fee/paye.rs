use crate::fee::rates::{RateSet, PayeBand};

#[derive(Debug, Clone, serde::Serialize)]
pub struct PayeResult {
    pub gross_salary:      f64,
    pub paye:              f64,
    pub nssf:              f64,
    pub sha:               f64,
    pub housing_levy:      f64,
    pub total_deductions:  f64,
    pub take_home:         f64,
    pub band_breakdown:    Vec<BandLine>,
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct BandLine {
    pub label:     String,
    pub taxable:   f64,
    pub rate_pct:  f64,
    pub tax:       f64,
}

pub fn calculate(gross: f64, rates: &RateSet) -> PayeResult {
    // ── Progressive PAYE ─────────────────────────────────
    let mut income_tax  = 0.0_f64;
    let mut remaining   = gross;
    let mut breakdown   = Vec::new();

    for (i, band) in rates.paye_bands.iter().enumerate() {
        if remaining <= 0.0 { break; }

        let band_size = if band.to == f64::MAX {
            remaining
        } else {
            (band.to - band.from).round().min(remaining)
        };

        let taxable = remaining.min(band_size);
        let tax     = (taxable * band.rate * 100.0).round() / 100.0;

        income_tax += tax;
        remaining  -= taxable;

        breakdown.push(BandLine {
            label:    format!("Band {} ({:.0}%)", i + 1, band.rate * 100.0),
            taxable:  (taxable * 100.0).round() / 100.0,
            rate_pct: band.rate * 100.0,
            tax,
        });
    }

    let paye = (income_tax - rates.personal_relief).max(0.0);
    let paye = (paye * 100.0).round() / 100.0;

    // ── NSSF Tiers ───────────────────────────────────────
    let nssf = calculate_nssf(gross, rates);
    let nssf = (nssf * 100.0).round() / 100.0;

    // ── SHA ──────────────────────────────────────────────
    let sha = (gross * rates.sha_rate * 100.0).round() / 100.0;

    // ── Housing Levy ─────────────────────────────────────
    let housing_levy = (gross * rates.housing_levy_rate * 100.0).round() / 100.0;

    let total_deductions = ((paye + nssf + sha + housing_levy) * 100.0).round() / 100.0;
    let take_home        = ((gross - total_deductions) * 100.0).round() / 100.0;

    PayeResult {
        gross_salary: gross,
        paye,
        nssf,
        sha,
        housing_levy,
        total_deductions,
        take_home,
        band_breakdown: breakdown,
    }
}

fn calculate_nssf(gross: f64, rates: &RateSet) -> f64 {
    let mut total     = 0.0_f64;
    let mut remaining = gross;

    for tier in &rates.nssf_tiers {
        if remaining <= 0.0 { break; }
        let tier_size = tier.to - tier.from;
        let taxable   = remaining.min(tier_size);
        total        += taxable * tier.employee_rate;
        remaining    -= taxable;
    }

    total
}

pub fn format_result(result: &PayeResult) -> String {
    let mut lines = vec![
        format!("PAYE Calculation — KES {:.0} gross salary", result.gross_salary),
        "─".repeat(45),
        format!("  Gross salary:      KES {:>12.2}", result.gross_salary),
        String::new(),
        "  Deductions:".to_string(),
        format!("    PAYE:            KES {:>12.2}", result.paye),
        format!("    NSSF:            KES {:>12.2}", result.nssf),
        format!("    SHA (2.75%):     KES {:>12.2}", result.sha),
        format!("    Housing Levy:    KES {:>12.2}", result.housing_levy),
        "    ────────────────────────────────────".to_string(),
        format!("    Total:           KES {:>12.2}", result.total_deductions),
        String::new(),
        format!("  Take-home pay:     KES {:>12.2}", result.take_home),
    ];
    lines.join("\n")
}
