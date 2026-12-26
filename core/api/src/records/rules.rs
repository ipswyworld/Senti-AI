// core/api/src/records/rules.rs
//
// Records decisions as pure functions: what kind of document a text is, what can be read from it, which status
// changes are allowed, and when a record may be deleted.

use regex::Regex;
use serde::Serialize;
use std::sync::LazyLock;

pub const DOCUMENT_TYPES: &[&str] = &[
    "invoice", "receipt", "purchase_order", "bank_statement", "contract", "payroll", "tax_filing", "policy", "other",
];

/// (type, phrase, weight). Phrases rather than single words, so "invoice" inside a contract does not decide it.
const CUES: &[(&str, &str, u32)] = &[
    ("invoice", "tax invoice", 4), ("invoice", "invoice number", 3), ("invoice", "invoice no", 3),
    ("invoice", "amount due", 2), ("invoice", "invoice", 1),
    ("receipt", "official receipt", 4), ("receipt", "receipt no", 3), ("receipt", "payment received", 3), ("receipt", "receipt", 1),
    ("purchase_order", "purchase order", 4), ("purchase_order", "lpo no", 4), ("purchase_order", "p.o. number", 3),
    ("bank_statement", "statement of account", 4), ("bank_statement", "opening balance", 3), ("bank_statement", "closing balance", 3),
    ("bank_statement", "m-pesa statement", 5),
    ("contract", "this agreement", 4), ("contract", "hereinafter", 3), ("contract", "governing law", 3), ("contract", "terminat", 1),
    ("payroll", "payslip", 5), ("payroll", "net pay", 3), ("payroll", " paye ", 2), ("payroll", "nssf", 2),
    ("tax_filing", "acknowledgement receipt", 5), ("tax_filing", "kenya revenue authority", 3), ("tax_filing", "tax return", 3),
    ("policy", "policy", 1), ("policy", "procedure", 1), ("policy", "this policy", 4),
];

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Filing {
    pub document_type: String,
    /// 0 to 1: the winning type's share of all the cues found.
    pub confidence: f64,
    pub reference: Option<String>,
    pub date: Option<String>,
    pub total: Option<f64>,
}

static REFERENCE: LazyLock<Option<Regex>> = LazyLock::new(|| {
    Regex::new(r"(?i)\b(?:tax\s+)?(?:invoice|receipt|lpo|purchase order|p\.o\.)\s*(?:number|no\.?|#)\s*[:#.]?\s*([A-Z0-9][A-Z0-9/\-]{1,30})").ok()
});
static ISO_DATE: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new(r"\b(20\d{2})-(\d{2})-(\d{2})\b").ok());
static DAY_FIRST: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new(r"\b(\d{1,2})[/.\-](\d{1,2})[/.\-](20\d{2})\b").ok());
static TOTAL: LazyLock<Option<Regex>> = LazyLock::new(|| {
    Regex::new(r"(?i)\b(?:grand total|total due|amount due|total amount|total)\b[^0-9\n]{0,20}([0-9][0-9,]*(?:\.[0-9]{1,2})?)").ok()
});

pub fn file_text(text: &str) -> Filing {
    let lower = text.to_lowercase();
    let mut scores: Vec<(&str, u32)> = Vec::new();
    for (kind, phrase, weight) in CUES {
        if lower.contains(phrase) {
            match scores.iter_mut().find(|(k, _)| k == kind) {
                Some((_, s)) => *s += weight,
                None => scores.push((kind, *weight)),
            }
        }
    }
    let all: u32 = scores.iter().map(|(_, s)| s).sum();
    let best = scores.iter().max_by_key(|(_, s)| *s).copied();
    // One weak cue is not a classification.
    let (document_type, confidence) = match best {
        Some((kind, s)) if s >= 2 => (kind.to_string(), f64::from(s) / f64::from(all)),
        _ => ("other".to_string(), 0.0),
    };

    let reference = REFERENCE
        .as_ref()
        .and_then(|re| re.captures_iter(text).map(|c| c[1].to_string()).find(|r| r.chars().any(|ch| ch.is_ascii_digit())));
    Filing { document_type, confidence, reference, date: find_date(text), total: find_total(text) }
}

/// The first valid date. Slashed dates are read day first, as they are written in Kenya.
fn find_date(text: &str) -> Option<String> {
    let valid = |y: i32, m: u32, d: u32| chrono::NaiveDate::from_ymd_opt(y, m, d).map(|v| v.to_string());
    let iso = ISO_DATE.as_ref().and_then(|re| {
        re.captures_iter(text).find_map(|c| valid(c[1].parse().ok()?, c[2].parse().ok()?, c[3].parse().ok()?))
    });
    iso.or_else(|| {
        DAY_FIRST.as_ref()?.captures_iter(text).find_map(|c| valid(c[3].parse().ok()?, c[2].parse().ok()?, c[1].parse().ok()?))
    })
}

/// The largest figure labelled as a total: subtotals and VAT lines are always smaller than the grand total.
fn find_total(text: &str) -> Option<f64> {
    TOTAL
        .as_ref()?
        .captures_iter(text)
        .filter_map(|c| c[1].replace(',', "").parse::<f64>().ok())
        .filter(|v| v.is_finite())
        .fold(None, |best: Option<f64>, v| Some(best.map_or(v, |b| b.max(v))))
}

/// A folder path as "/A/B", or None when it is not usable.
pub fn folder(path: &str) -> Option<String> {
    let parts: Vec<&str> = path.split('/').map(str::trim).filter(|p| !p.is_empty()).collect();
    if parts.len() > 8 || parts.iter().any(|p| *p == "." || *p == ".." || p.chars().count() > 80 || p.chars().any(char::is_control)) {
        return None;
    }
    Some(format!("/{}", parts.join("/")))
}

pub fn can_move(from: &str, to: &str) -> bool {
    matches!(
        (from, to),
        ("draft", "review") | ("review", "draft") | ("review", "approved") | ("approved", "archived") | ("approved", "draft")
            | ("draft", "archived") | ("archived", "draft")
    )
}

/// Why a record cannot be deleted, or None when it can.
pub fn delete_blocker(status: &str, on_hold: bool, retain_until: Option<chrono::NaiveDate>, today: chrono::NaiveDate) -> Option<String> {
    if on_hold {
        return Some("This record is under a legal hold.".into());
    }
    if let Some(d) = retain_until.filter(|d| *d > today) {
        return Some(format!("This record must be kept until {d}."));
    }
    (status != "archived").then(|| "Archive the record before deleting it.".into())
}

/// A filename safe to put in a Content-Disposition header.
pub fn header_filename(name: &str) -> String {
    let s: String = name.chars().map(|c| if c.is_ascii_alphanumeric() || " ._-()".contains(c) { c } else { '_' }).take(120).collect();
    if s.trim().is_empty() { "record".into() } else { s }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::NaiveDate;

    #[test]
    fn reads_an_invoice() {
        let f = file_text("TAX INVOICE\nInvoice No: INV-2026-014\nDate: 03/11/2026\nSubtotal 100,000.00\nVAT 16,000.00\nTotal Due: KES 116,000.00");
        assert_eq!(f.document_type, "invoice");
        assert_eq!(f.reference.as_deref(), Some("INV-2026-014"));
        assert_eq!(f.date.as_deref(), Some("2026-11-03"));
        assert_eq!(f.total, Some(116_000.0));
        assert!(f.confidence > 0.9);
    }

    #[test]
    fn a_contract_that_mentions_invoices_is_a_contract() {
        let f = file_text("This Agreement is made between the parties, hereinafter the Client. Each invoice is payable in 30 days.");
        assert_eq!(f.document_type, "contract");
    }

    #[test]
    fn unknown_text_is_not_guessed() {
        let f = file_text("Lunch on Friday?");
        assert_eq!((f.document_type.as_str(), f.confidence), ("other", 0.0));
        assert_eq!((f.reference, f.date, f.total), (None, None, None));
        assert_eq!(file_text("31/02/2026").date, None);
    }

    #[test]
    fn folders() {
        assert_eq!(folder("Finance//2026/ Tax ").as_deref(), Some("/Finance/2026/Tax"));
        assert_eq!(folder("").as_deref(), Some("/"));
        assert_eq!(folder("/a/../b"), None);
    }

    #[test]
    fn approval_cannot_be_skipped() {
        assert!(!can_move("draft", "approved"));
        assert!(can_move("draft", "review") && can_move("review", "approved"));
        assert!(!can_move("archived", "approved"));
    }

    #[test]
    fn deletion_rules() {
        let day = |y| NaiveDate::from_ymd_opt(y, 1, 1);
        let today = day(2026).unwrap_or_default();
        assert!(delete_blocker("archived", true, None, today).is_some());
        assert!(delete_blocker("archived", false, day(2030), today).is_some());
        assert!(delete_blocker("approved", false, None, today).is_some());
        assert!(delete_blocker("archived", false, day(2020), today).is_none());
    }

    #[test]
    fn header_names_cannot_break_out() {
        assert_eq!(header_filename("a\"\r\nX: y.pdf"), "a___X_ y.pdf");
        assert_eq!(header_filename(""), "record");
    }
}
