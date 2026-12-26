// core/api/src/countercheck/rules.rs
//
// The Countercheck Engine's decisions, as pure functions: what counts as a spending spike, how confident a duplicate
// match is, when a proposed salary or payment needs the user to confirm it. The checkers in checks.rs only fetch
// rows and hand them here, so every threshold is unit-tested without the database the backend crate needs.

use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Severity {
    Low,
    Medium,
    High,
    Critical,
}

impl Severity {
    pub fn as_str(self) -> &'static str {
        match self {
            Severity::Low => "low",
            Severity::Medium => "medium",
            Severity::High => "high",
            Severity::Critical => "critical",
        }
    }

    pub fn parse(s: &str) -> Option<Severity> {
        match s {
            "low" => Some(Severity::Low),
            "medium" => Some(Severity::Medium),
            "high" => Some(Severity::High),
            "critical" => Some(Severity::Critical),
            _ => None,
        }
    }
}

/// Stable identity of one problem: the same record failing the same rule always gives the same fingerprint, so a
/// re-run refreshes the existing finding instead of adding another.
pub fn fingerprint(checker: &str, rule: &str, subject_ref: &str) -> String {
    format!("{checker}:{rule}:{subject_ref}")
}

/// Statuses a user may set on a finding. `open` is only set by the engine (and by reopening an acknowledged one).
pub fn valid_status_transition(from: &str, to: &str) -> bool {
    matches!(
        (from, to),
        ("open", "acknowledged")
            | ("open", "resolved")
            | ("open", "dismissed")
            | ("acknowledged", "open")
            | ("acknowledged", "resolved")
            | ("acknowledged", "dismissed")
            | ("dismissed", "open")
    )
}

// ── duplicates ────────────────────────────────────────────────

/// Two supplier invoices from the same supplier for the same amount within a week. The same invoice number is
/// almost certainly the same bill keyed twice; a different number may be a genuine repeat order.
pub fn duplicate_invoice_confidence(same_number: bool, days_apart: i64) -> (Severity, f64) {
    if same_number {
        (Severity::High, 0.95)
    } else if days_apart == 0 {
        (Severity::Medium, 0.75)
    } else {
        (Severity::Medium, 0.6)
    }
}

/// Two expense claims by the same person for the same amount within three days.
pub fn duplicate_claim_confidence(same_title: bool) -> (Severity, f64) {
    if same_title { (Severity::High, 0.9) } else { (Severity::Medium, 0.65) }
}

// ── historical pattern ────────────────────────────────────────

/// Minimum KES a month must exceed its usual level by before it is worth a finding: a jump from 200 to 900 is
/// 4.5 times but not a problem anyone needs to look at.
pub const SPIKE_MIN_EXCESS_KES: f64 = 10_000.0;
pub const SPIKE_MULTIPLIER: f64 = 3.0;
/// Months of history needed before "unusual for this account" means anything.
pub const SPIKE_MIN_HISTORY_MONTHS: usize = 3;

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Spike {
    pub current: f64,
    pub baseline: f64,
    pub ratio: f64,
    pub months_of_history: usize,
}

/// Is `current` (this month's spending on one expense account) unusual against `history` (the previous months that
/// had any spending)? The baseline is the median, so one earlier odd month does not hide or create a spike.
pub fn spending_spike(current: f64, history: &[f64]) -> Option<Spike> {
    let mut past: Vec<f64> = history.iter().copied().filter(|v| v.is_finite() && *v > 0.0).collect();
    if past.len() < SPIKE_MIN_HISTORY_MONTHS || !current.is_finite() {
        return None;
    }
    let baseline = median(&mut past)?;
    if baseline <= 0.0 {
        return None;
    }
    let ratio = current / baseline;
    if ratio >= SPIKE_MULTIPLIER && current - baseline >= SPIKE_MIN_EXCESS_KES {
        Some(Spike { current, baseline, ratio, months_of_history: past.len() })
    } else {
        None
    }
}

pub fn spike_severity(ratio: f64) -> (Severity, f64) {
    if ratio >= 10.0 {
        (Severity::High, 0.8)
    } else if ratio >= 5.0 {
        (Severity::Medium, 0.7)
    } else {
        (Severity::Low, 0.6)
    }
}

pub fn median(values: &mut [f64]) -> Option<f64> {
    if values.is_empty() {
        return None;
    }
    values.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let n = values.len();
    Some(if n % 2 == 1 { values[n / 2] } else { (values[n / 2 - 1] + values[n / 2]) / 2.0 })
}

// ── data quality ──────────────────────────────────────────────

/// Kenyan VAT rates a supplier invoice can carry: standard 16%, petroleum 8%, and zero-rated or exempt.
pub const VAT_RATES: &[f64] = &[0.16, 0.08, 0.0];

/// Does the VAT on an invoice match one of the Kenyan rates (to within KES 1 or half a percent of the subtotal,
/// whichever is larger, for rounding across lines)?
pub fn vat_matches_a_rate(subtotal: f64, vat: f64) -> bool {
    if subtotal <= 0.0 {
        return vat.abs() < 1.0;
    }
    let tolerance = (subtotal * 0.005).max(1.0);
    VAT_RATES.iter().any(|rate| (subtotal * rate - vat).abs() <= tolerance)
}

/// Does subtotal + VAT add up to the invoice total (to within KES 1)?
pub fn totals_add_up(subtotal: f64, vat: f64, total: f64) -> bool {
    (subtotal + vat - total).abs() <= 1.0
}

// ── conversational counterchecking ────────────────────────────

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Assessment {
    pub needs_confirmation: bool,
    pub severity: Option<Severity>,
    pub reasons: Vec<String>,
}

impl Assessment {
    fn from_reasons(reasons: Vec<(Severity, String)>) -> Assessment {
        let severity = reasons.iter().map(|(s, _)| *s).max();
        Assessment {
            needs_confirmation: !reasons.is_empty(),
            severity,
            reasons: reasons.into_iter().map(|(_, r)| r).collect(),
        }
    }
}

pub const SALARY_RAISE_CONFIRM_RATIO: f64 = 1.5;
pub const SALARY_CUT_CONFIRM_RATIO: f64 = 0.7;
pub const SALARY_PEER_CONFIRM_RATIO: f64 = 3.0;

/// Before changing someone's basic salary from `current` to `proposed`, compare it with what they earn now and
/// with the median of colleagues in the same job title (`peer_median`, None when there are fewer than three).
pub fn assess_salary_change(current: f64, proposed: f64, peer_median: Option<f64>) -> Assessment {
    let mut reasons = Vec::new();
    if !proposed.is_finite() || proposed <= 0.0 {
        reasons.push((Severity::High, "The new salary is zero or negative.".to_string()));
        return Assessment::from_reasons(reasons);
    }
    if current > 0.0 {
        let ratio = proposed / current;
        if ratio >= SALARY_RAISE_CONFIRM_RATIO {
            reasons.push((
                if ratio >= 3.0 { Severity::High } else { Severity::Medium },
                format!(
                    "This is a {:.0}% increase on the current basic salary of KES {}.",
                    (ratio - 1.0) * 100.0,
                    kes(current)
                ),
            ));
        } else if ratio <= SALARY_CUT_CONFIRM_RATIO {
            reasons.push((
                Severity::Medium,
                format!("This cuts the current basic salary of KES {} by {:.0}%.", kes(current), (1.0 - ratio) * 100.0),
            ));
        }
    }
    if let Some(peer) = peer_median.filter(|p| *p > 0.0) {
        if proposed / peer >= SALARY_PEER_CONFIRM_RATIO {
            reasons.push((
                Severity::Medium,
                format!(
                    "It is {:.1} times the median of colleagues with the same job title (KES {}).",
                    proposed / peer,
                    kes(peer)
                ),
            ));
        }
    }
    Assessment::from_reasons(reasons)
}

pub const PAYMENT_MEDIAN_CONFIRM_RATIO: f64 = 3.0;
pub const PAYMENT_MAX_CONFIRM_RATIO: f64 = 1.5;

/// Before paying a supplier `amount`, compare it with their invoices over the last year (`median`, `max`, None when
/// there are none) and with what the workspace actually owes them (`outstanding`).
pub fn assess_supplier_payment(amount: f64, median: Option<f64>, max: Option<f64>, outstanding: f64) -> Assessment {
    let mut reasons = Vec::new();
    if !amount.is_finite() || amount <= 0.0 {
        reasons.push((Severity::High, "The payment amount is zero or negative.".to_string()));
        return Assessment::from_reasons(reasons);
    }
    if amount > outstanding + 1.0 {
        reasons.push((
            if outstanding <= 0.0 { Severity::High } else { Severity::Medium },
            if outstanding <= 0.0 {
                "Nothing is outstanding to this supplier.".to_string()
            } else {
                format!("It is more than the KES {} outstanding to this supplier.", kes(outstanding))
            },
        ));
    }
    match (median, max) {
        (Some(med), Some(mx)) if med > 0.0 && amount >= med * PAYMENT_MEDIAN_CONFIRM_RATIO && amount >= mx * PAYMENT_MAX_CONFIRM_RATIO => {
            reasons.push((
                Severity::Medium,
                format!(
                    "It is {:.1} times this supplier's usual invoice (KES {}) and above their largest in the last year (KES {}).",
                    amount / med,
                    kes(med),
                    kes(mx)
                ),
            ));
        }
        (None, _) => reasons.push((Severity::Low, "This supplier has no invoices in the last year.".to_string())),
        _ => {}
    }
    Assessment::from_reasons(reasons)
}

/// KES amount with thousands separators and no decimals, for finding text ("1,250,000").
pub fn kes(amount: f64) -> String {
    let rounded = amount.round() as i64;
    let digits = rounded.abs().to_string();
    let mut out = String::new();
    for (i, ch) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(ch);
    }
    if rounded < 0 { format!("-{out}") } else { out }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)] // tests: a None here is the failure being reported
mod tests {
    use super::*;

    #[test]
    fn fingerprint_is_stable_and_distinct() {
        assert_eq!(fingerprint("financial", "unbalanced_journal", "journal:1"), "financial:unbalanced_journal:journal:1");
        assert_ne!(fingerprint("financial", "a", "x"), fingerprint("financial", "b", "x"));
    }

    #[test]
    fn status_transitions() {
        assert!(valid_status_transition("open", "acknowledged"));
        assert!(valid_status_transition("acknowledged", "resolved"));
        assert!(valid_status_transition("dismissed", "open"));
        assert!(!valid_status_transition("resolved", "open"));
        assert!(!valid_status_transition("open", "open"));
        assert!(!valid_status_transition("open", "deleted"));
    }

    #[test]
    fn duplicate_confidence_ranks_same_number_highest() {
        let (s1, c1) = duplicate_invoice_confidence(true, 3);
        let (s2, c2) = duplicate_invoice_confidence(false, 0);
        let (_, c3) = duplicate_invoice_confidence(false, 5);
        assert_eq!(s1, Severity::High);
        assert_eq!(s2, Severity::Medium);
        assert!(c1 > c2 && c2 > c3);
    }

    #[test]
    fn spike_needs_history_ratio_and_size() {
        // Too little history.
        assert!(spending_spike(90_000.0, &[10_000.0, 10_000.0]).is_none());
        // Big ratio but tiny money.
        assert!(spending_spike(900.0, &[200.0, 200.0, 200.0]).is_none());
        // Real spike.
        let s = spending_spike(60_000.0, &[10_000.0, 12_000.0, 9_000.0, 11_000.0]).unwrap();
        assert_eq!(s.baseline, 10_500.0);
        assert!(s.ratio > 5.0);
        // Normal month.
        assert!(spending_spike(14_000.0, &[10_000.0, 12_000.0, 9_000.0]).is_none());
        // Zero months are not history.
        assert!(spending_spike(60_000.0, &[0.0, 0.0, 10_000.0]).is_none());
    }

    #[test]
    fn spike_baseline_is_robust_to_one_odd_month() {
        // One earlier huge month must not hide a real spike now.
        let s = spending_spike(50_000.0, &[10_000.0, 10_000.0, 10_000.0, 400_000.0]).unwrap();
        assert_eq!(s.baseline, 10_000.0);
    }

    #[test]
    fn spike_severity_scales() {
        assert_eq!(spike_severity(3.5).0, Severity::Low);
        assert_eq!(spike_severity(6.0).0, Severity::Medium);
        assert_eq!(spike_severity(12.0).0, Severity::High);
    }

    #[test]
    fn vat_rates() {
        assert!(vat_matches_a_rate(10_000.0, 1_600.0));
        assert!(vat_matches_a_rate(10_000.0, 800.0));
        assert!(vat_matches_a_rate(10_000.0, 0.0));
        assert!(vat_matches_a_rate(10_000.0, 1_620.0)); // within 0.5% of subtotal
        assert!(!vat_matches_a_rate(10_000.0, 1_000.0));
        assert!(!vat_matches_a_rate(0.0, 500.0));
    }

    #[test]
    fn totals() {
        assert!(totals_add_up(10_000.0, 1_600.0, 11_600.0));
        assert!(totals_add_up(10_000.0, 1_600.0, 11_600.5));
        assert!(!totals_add_up(10_000.0, 1_600.0, 11_000.0));
    }

    #[test]
    fn salary_raise_from_100k_to_500k_needs_confirmation() {
        let a = assess_salary_change(100_000.0, 500_000.0, Some(110_000.0));
        assert!(a.needs_confirmation);
        assert_eq!(a.severity, Some(Severity::High));
        assert_eq!(a.reasons.len(), 2);
        assert!(a.reasons[0].contains("400% increase"));
        assert!(a.reasons[0].contains("100,000"));
    }

    #[test]
    fn ordinary_salary_review_passes() {
        let a = assess_salary_change(100_000.0, 110_000.0, Some(105_000.0));
        assert!(!a.needs_confirmation);
        assert_eq!(a.severity, None);
        assert!(a.reasons.is_empty());
    }

    #[test]
    fn salary_cut_and_zero() {
        assert!(assess_salary_change(100_000.0, 60_000.0, None).needs_confirmation);
        let zero = assess_salary_change(100_000.0, 0.0, None);
        assert_eq!(zero.severity, Some(Severity::High));
    }

    #[test]
    fn new_hire_compared_only_with_peers() {
        // No current salary (new record): only the peer comparison applies.
        assert!(!assess_salary_change(0.0, 120_000.0, Some(100_000.0)).needs_confirmation);
        assert!(assess_salary_change(0.0, 400_000.0, Some(100_000.0)).needs_confirmation);
    }

    #[test]
    fn supplier_payment_checks() {
        // Usual payment against an outstanding bill.
        assert!(!assess_supplier_payment(50_000.0, Some(45_000.0), Some(80_000.0), 50_000.0).needs_confirmation);
        // Nothing owed.
        let none_owed = assess_supplier_payment(50_000.0, Some(45_000.0), Some(80_000.0), 0.0);
        assert_eq!(none_owed.severity, Some(Severity::High));
        // Far above usual and above outstanding.
        let big = assess_supplier_payment(500_000.0, Some(45_000.0), Some(80_000.0), 600_000.0);
        assert!(big.needs_confirmation);
        assert_eq!(big.reasons.len(), 1);
        // Unknown supplier.
        assert!(assess_supplier_payment(10_000.0, None, None, 10_000.0).needs_confirmation);
    }

    #[test]
    fn kes_formatting() {
        assert_eq!(kes(0.0), "0");
        assert_eq!(kes(999.4), "999");
        assert_eq!(kes(1_000.0), "1,000");
        assert_eq!(kes(1_250_000.0), "1,250,000");
        assert_eq!(kes(-12_345.0), "-12,345");
    }

    #[test]
    fn median_even_and_odd() {
        assert_eq!(median(&mut [3.0, 1.0, 2.0]), Some(2.0));
        assert_eq!(median(&mut [4.0, 1.0, 2.0, 3.0]), Some(2.5));
        assert_eq!(median(&mut Vec::<f64>::new()), None);
    }
}
