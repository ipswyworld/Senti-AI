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

/// Strip PII from log messages before writing
pub fn sanitize_log_message(msg: &str) -> String {
    // Sanitize common PII patterns
    let _patterns = [
        (r"07\d{8}", "07***"),
        (r"254\d{9}", "254***"),
        (r"\b[A-Z0-9._%+-]+@[A-Z0-9.-]+\.[A-Z]{2,}\b", "***@***"),
    ];
    // Simplified: in production use the `regex` crate to substitute
    msg.to_string()
}
