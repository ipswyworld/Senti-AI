#[derive(Debug, Clone, serde::Serialize)]
pub struct ShaResult {
    pub gross:       f64,
    pub sha_amount:  f64,
    pub rate_pct:    f64,
    pub note:        String,
}

pub fn calculate(gross: f64, rate: f64) -> ShaResult {
    let sha = (gross * rate * 100.0).round() / 100.0;
    ShaResult {
        gross, sha_amount: sha, rate_pct: rate * 100.0,
        note: "SHA replaced NHIF (October 2024). No upper cap.".to_string(),
    }
}
