#[derive(Debug, Clone, serde::Serialize)]
pub struct TotResult {
    pub gross_sales: f64,
    pub tot:         f64,
    pub rate_pct:    f64,
    pub filing_note: String,
}

pub fn calculate(gross_sales: f64, rate: f64) -> TotResult {
    let tot = (gross_sales * rate * 100.0).round() / 100.0;

    TotResult {
        gross_sales,
        tot,
        rate_pct:    rate * 100.0,
        filing_note: "Due: 20th of each month via KRA iTax (Paybill: 572572)".to_string(),
    }
}

pub fn format_result(result: &TotResult) -> String {
    format!(
        "Turnover Tax (TOT) Calculation\n\
         ─────────────────────────────────────────\n\
         Gross sales:    KES {:>12.2}\n\
         Rate:           {:.0}%\n\
         ─────────────────────────────────────────\n\
         TOT payable:    KES {:>12.2}\n\n\
         {}",
        result.gross_sales,
        result.rate_pct,
        result.tot,
        result.filing_note,
    )
}
