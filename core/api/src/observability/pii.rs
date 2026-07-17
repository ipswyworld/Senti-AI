/// PII masking for logs and audit trails.
/// Never log raw PII — always mask or hash.

pub fn mask_phone(phone: &str) -> String {
    let digits: String = phone.chars().filter(|c| c.is_ascii_digit()).collect();
    if digits.len() < 6 {
        return "***".to_string();
    }
    format!("{}***{}", &digits[..3], &digits[digits.len()-2..])
}

pub fn mask_email(email: &str) -> String {
    let parts: Vec<&str> = email.split('@').collect();
    if parts.len() != 2 { return "***@***".to_string(); }
    let local = parts[0];
    let domain = parts[1];
    let visible = if local.len() > 2 { &local[..2] } else { "*" };
    format!("{}***@{}", visible, domain)
}

pub fn mask_user_hash(hash: &str) -> String {
    format!("{}...", &hash[..8.min(hash.len())])
}

pub fn mask_amount(amount: f64) -> String {
    // Log only the magnitude, not exact amount
    let magnitude = if amount < 1_000.0       { "< 1K" }
        else if amount < 10_000.0              { "1K-10K" }
        else if amount < 100_000.0             { "10K-100K" }
        else if amount < 1_000_000.0           { "100K-1M" }
        else                                   { "> 1M" };
    format!("KES {}", magnitude)
}

// Final Remediation Part 4 (task #101): this function's own comment said
// "in production use the `regex` crate to substitute" - `regex` is
// already a real workspace dependency (core/api/Cargo.toml), so this was
// a real, honest-but-unfixed gap (the patterns were built and named but
// `_patterns` was underscore-prefixed and never applied - the function
// unconditionally returned the input unchanged). Fixed for real, with
// the same lazily-compiled-once convention core/security's sanitizer.rs
// and fee/src/extractor.rs already use for their own regexes.
static PII_PATTERNS: once_cell::sync::Lazy<Vec<(regex::Regex, &'static str)>> = once_cell::sync::Lazy::new(|| {
    vec![
        (regex::Regex::new(r"\b07\d{8}\b").expect("hardcoded valid regex"), "07***"),
        (regex::Regex::new(r"\b254\d{9}\b").expect("hardcoded valid regex"), "254***"),
        (regex::Regex::new(r"\b[A-Za-z0-9._%+-]+@[A-Za-z0-9.-]+\.[A-Za-z]{2,}\b").expect("hardcoded valid regex"), "***@***"),
        // Kenyan national ID (7-8 digits standalone) - same shape
        // security_center.rs's scan_for_pii() already treats as PII.
        (regex::Regex::new(r"\b\d{7,8}\b").expect("hardcoded valid regex"), "***ID***"),
    ]
});

/// Strip PII from log messages before writing - real regex substitution,
/// not a passthrough.
pub fn sanitize_log_message(msg: &str) -> String {
    let mut out = msg.to_string();
    for (pattern, replacement) in PII_PATTERNS.iter() {
        out = pattern.replace_all(&out, *replacement).into_owned();
    }
    out
}
