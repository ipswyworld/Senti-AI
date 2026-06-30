#[derive(Debug, Clone, serde::Serialize)]
pub struct EmiResult {
    pub principal:       f64,
    pub annual_rate_pct: f64,
    pub months:          u32,
    pub emi:             f64,
    pub total_payment:   f64,
    pub total_interest:  f64,
}

pub fn calculate(principal: f64, annual_rate_pct: f64, months: u32) -> EmiResult {
    let emi = if annual_rate_pct == 0.0 {
        principal / months as f64
    } else {
        let r   = annual_rate_pct / 12.0 / 100.0;
        let n   = months as f64;
        let rn  = (1.0 + r).powf(n);
        (principal * r * rn) / (rn - 1.0)
    };

    let emi            = (emi * 100.0).round() / 100.0;
    let total_payment  = (emi * months as f64 * 100.0).round() / 100.0;
    let total_interest = ((total_payment - principal) * 100.0).round() / 100.0;

    EmiResult {
        principal,
        annual_rate_pct,
        months,
        emi,
        total_payment,
        total_interest,
    }
}

pub fn format_result(result: &EmiResult) -> String {
    format!(
        "Loan EMI Calculation\n\
         ─────────────────────────────────────────\n\
         Principal:      KES {:>12.2}\n\
         Annual rate:    {:.2}%\n\
         Tenure:         {} months\n\
         ─────────────────────────────────────────\n\
         Monthly EMI:    KES {:>12.2}\n\
         Total paid:     KES {:>12.2}\n\
         Total interest: KES {:>12.2}",
        result.principal,
        result.annual_rate_pct,
        result.months,
        result.emi,
        result.total_payment,
        result.total_interest,
    )
}
