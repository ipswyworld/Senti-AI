use rand::{Rng, SeedableRng, rngs::StdRng};

#[derive(Debug, Clone, serde::Serialize)]
pub struct RunwayResult {
    pub initial_cash:    f64,
    pub monthly_burn:    f64,
    pub p10_months:      f64,
    pub p50_months:      f64,
    pub p90_months:      f64,
    pub is_critical:     bool,
    pub advisory:        String,
}

pub fn calculate(initial_cash: f64, monthly_burn: f64, simulations: usize) -> RunwayResult {
    if monthly_burn <= 0.0 {
        return RunwayResult {
            initial_cash, monthly_burn,
            p10_months: f64::MAX, p50_months: f64::MAX, p90_months: f64::MAX,
            is_critical: false,
            advisory: "No burn rate — unlimited runway.".to_string(),
        };
    }

    let std_dev = monthly_burn * 0.15; // 15% variability
    let mut rng = StdRng::seed_from_u64(42);
    let mut runs: Vec<f64> = Vec::with_capacity(simulations);

    for _ in 0..simulations {
        let mut cash      = initial_cash;
        let mut months    = 0u32;

        loop {
            let noise   = rng.gen_range(-std_dev..std_dev);
            let burn    = (monthly_burn + noise).max(0.0);
            cash       -= burn;
            months     += 1;

            if cash <= 0.0 || months > 120 { break; }
        }
        runs.push(months as f64);
    }

    runs.sort_by(|a, b| a.partial_cmp(b).unwrap());

    let p10 = runs[(simulations as f64 * 0.10) as usize];
    let p50 = runs[(simulations as f64 * 0.50) as usize];
    let p90 = runs[(simulations as f64 * 0.90) as usize];

    let is_critical = p50 < 3.0;

    let advisory = if is_critical {
        format!(
            "CRITICAL: Median runway is {:.1} months. \
             Immediate action required. Consider invoice factoring or \
             reducing burn rate.",
            p50
        )
    } else if p50 < 6.0 {
        format!(
            "Warning: Runway is {:.1} months (median). \
             Plan for additional funding or cost reduction.",
            p50
        )
    } else {
        format!("Runway appears adequate at {:.1} months (median).", p50)
    };

    RunwayResult { initial_cash, monthly_burn, p10_months: p10,
                   p50_months: p50, p90_months: p90, is_critical, advisory }
}
