use once_cell::sync::Lazy;
use super::{RateSet, PayeBand, NssfTier};

pub static RATES: Lazy<RateSet> = Lazy::new(|| RateSet {
    version:        7,
    effective_from: "2024-01-01",

    // Source: KRA Finance Act 2023 / iTax
    // Verified: June 2025
    paye_bands: vec![
        PayeBand { from: 0.0,        to: 24_000.0,     rate: 0.10 },
        PayeBand { from: 24_000.01,  to: 32_333.0,     rate: 0.25 },
        PayeBand { from: 32_333.01,  to: 500_000.0,    rate: 0.30 },
        PayeBand { from: 500_000.01, to: 800_000.0,    rate: 0.325 },
        PayeBand { from: 800_000.01, to: f64::MAX,     rate: 0.35 },
    ],
    personal_relief: 2_400.0,  // KES/month

    // Source: NSSF Act 2013 (as amended 2022)
    nssf_tiers: vec![
        NssfTier {
            from:          0.0,
            to:            6_000.0,
            employee_rate: 0.06,
            employer_rate: 0.06,
        },
        NssfTier {
            from:          6_000.01,
            to:            18_000.0,
            employee_rate: 0.06,
            employer_rate: 0.06,
        },
    ],

    sha_rate:          0.0275, // 2.75% — Social Health Insurance Act 2023
    housing_levy_rate: 0.015,  // 1.5%  — Finance Act 2023
    tot_rate:          0.03,   // 3.0%  — KRA Turnover Tax

    vat_standard:      0.16,   // 16%   — VAT Act 2013

    par_30_limit:      0.05,   // 5%    — SASRA Regulations 2020
    par_90_limit:      0.03,   // 3%    — SASRA Regulations 2020

    sasra_core_capital_min: 10_000_000.0, // KES 10M minimum
});
