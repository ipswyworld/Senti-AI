// core/src/brain/intent/slots.rs
//
// Minimal free-text slot extraction for the tool-backed intents added in
// Track 1 Phase 2.9 (InitiateMpesaPayment, CheckMpesaStatus, ScreenAmlKyc,
// RequestSaccoLoan, CheckBankBalance). `fee::extractor::extract()` already
// pulls amounts/months/percentage/income out of free text for the FEE
// calculators — reused here for the SACCO loan and M-Pesa amount fields
// rather than duplicating that logic. What's genuinely new here is
// Kenya-specific phone number extraction, a loose transaction-id/account-
// number token grabber, and a bank-code keyword match — all deliberately
// simple regex/heuristic extraction, not a general NLU slot-filler. Where a
// required slot can't be found, callers should surface a "needs more
// data" response (matching the existing incomplete-FEE-result pattern in
// pipeline.rs) rather than guessing or failing hard.

use once_cell::sync::Lazy;
use regex::Regex;

static PHONE_RE: Lazy<Regex> = Lazy::new(|| {
    // Matches 07XXXXXXXX, 01XXXXXXXX, 2547XXXXXXXX, +2547XXXXXXXX,
    // 2541XXXXXXXX, +2541XXXXXXXX — Kenyan mobile number shapes.
    Regex::new(r"(?:\+?254|0)(7\d{8}|1\d{8})").expect("PHONE_RE pattern is a static literal, always valid")
});

static ACCOUNT_NUMBER_RE: Lazy<Regex> = Lazy::new(|| {
    // A bare run of 6+ digits not already matched as a phone number —
    // account numbers vary a lot bank-to-bank, so this is intentionally
    // loose. Checked only after phone extraction fails/doesn't apply.
    Regex::new(r"\b\d{6,20}\b").expect("ACCOUNT_NUMBER_RE pattern is a static literal, always valid")
});

static TXN_ID_RE: Lazy<Regex> = Lazy::new(|| {
    // Safaricom checkout/merchant request IDs and M-Pesa receipt numbers
    // are alphanumeric tokens, commonly containing underscores/hyphens.
    Regex::new(r"\b[A-Za-z0-9][A-Za-z0-9_-]{7,}\b").expect("TXN_ID_RE pattern is a static literal, always valid")
});

/// Normalize to +254XXXXXXXXX form, matching
/// `BankConnector.normalize_phone_ke` on the Python side.
pub fn extract_phone(query: &str) -> Option<String> {
    let caps = PHONE_RE.captures(query)?;
    let national = caps.get(1)?.as_str();
    Some(format!("+254{}", national))
}

pub fn extract_account_number(query: &str, exclude_phone: Option<&str>) -> Option<String> {
    for m in ACCOUNT_NUMBER_RE.find_iter(query) {
        let candidate = m.as_str();
        if let Some(phone) = exclude_phone {
            if phone.contains(candidate) {
                continue;
            }
        }
        return Some(candidate.to_string());
    }
    None
}

pub fn extract_transaction_id(query: &str) -> Option<String> {
    TXN_ID_RE.find(query).map(|m| m.as_str().to_string())
}

pub fn extract_bank_code(query: &str) -> Option<String> {
    let q = query.to_lowercase();
    if q.contains("kcb") {
        Some("kcb_buni".to_string())
    } else if q.contains("equity") {
        Some("equity_jenga".to_string())
    } else {
        None
    }
}

/// Best-effort name extraction: strip the trigger phrase and any leading
/// filler words, return whatever's left if it looks name-shaped (letters
/// and spaces only, 2+ words or one word 3+ chars). Deliberately
/// conservative — returns None rather than guessing wrong for a
/// compliance-sensitive field.
pub fn extract_name_after_triggers(query: &str, triggers: &[&str]) -> Option<String> {
    let lower = query.to_lowercase();
    for trigger in triggers {
        if let Some(idx) = lower.find(trigger) {
            let rest = query[idx + trigger.len()..].trim();
            let rest = rest.trim_start_matches(|c: char| !c.is_alphabetic());
            if rest.chars().all(|c| c.is_alphabetic() || c.is_whitespace()) && rest.len() >= 3 {
                return Some(rest.trim().to_string());
            }
        }
    }
    None
}
