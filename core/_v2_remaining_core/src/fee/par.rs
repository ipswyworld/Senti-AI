#[derive(Debug, Clone, serde::Serialize)]
pub struct ParResult {
    pub par_30_pct:    f64,
    pub total_portfolio: f64,
    pub overdue_balance: f64,
    pub sasra_limit:   f64,
    pub is_breach:     bool,
    pub severity:      ParSeverity,
    pub message:       String,
}

#[derive(Debug, Clone, serde::Serialize)]
pub enum ParSeverity {
    Healthy,
    Warning,
    Breach,
    Critical,
}

pub fn calculate(overdue: f64, total: f64, sasra_limit: f64) -> ParResult {
    let par = if total == 0.0 { 0.0 } else {
        (overdue / total * 10000.0).round() / 100.0
    };

    let is_breach = par > sasra_limit * 100.0;
    let severity  = match par {
        p if p <= sasra_limit * 100.0 * 0.7 => ParSeverity::Healthy,
        p if p <= sasra_limit * 100.0       => ParSeverity::Warning,
        p if p <= sasra_limit * 100.0 * 1.5 => ParSeverity::Breach,
        _                                    => ParSeverity::Critical,
    };

    let message = if is_breach {
        format!(
            "SASRA BREACH: PAR 30 is {:.2}% — exceeds {:.0}% limit. \
             Immediate remediation required. Notify SASRA.",
            par, sasra_limit * 100.0
        )
    } else {
        format!(
            "PAR 30 is {:.2}% — within SASRA {:.0}% limit.",
            par, sasra_limit * 100.0
        )
    };

    ParResult {
        par_30_pct:      par,
        total_portfolio: total,
        overdue_balance: overdue,
        sasra_limit:     sasra_limit * 100.0,
        is_breach,
        severity,
        message,
    }
}
