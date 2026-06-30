use sha2::{Sha256, Digest};

/// Hash a phone number into a user_hash.
/// Deterministic: same phone + salt always → same hash.
/// PII never stored — only the hash.
pub fn hash_phone(phone: &str, salt: &str) -> String {
    let normalized = normalize_phone(phone);
    let input      = format!("{}{}", normalized, salt);
    let mut hasher = Sha256::new();
    hasher.update(input.as_bytes());
    hex::encode(hasher.finalize())
}

/// Hash any PII field for storage.
pub fn hash_pii(value: &str, salt: &str) -> String {
    let input      = format!("{}{}", value, salt);
    let mut hasher = Sha256::new();
    hasher.update(input.as_bytes());
    hex::encode(hasher.finalize())
}

/// Normalize phone to E.164 format (Kenya: +254xxxxxxxxx)
fn normalize_phone(phone: &str) -> String {
    let digits: String = phone.chars()
        .filter(|c| c.is_ascii_digit())
        .collect();

    // Kenya: 07xxxxxxxx → 2547xxxxxxxx
    if digits.starts_with("07") && digits.len() == 10 {
        return format!("254{}", &digits[1..]);
    }
    // Already has country code
    if digits.starts_with("254") {
        return digits;
    }
    // International with +
    if phone.starts_with('+') {
        return digits;
    }
    digits
}
