use hmac::{Hmac, Mac};
use sha2::Sha256;
use chrono::Utc;

type HmacSha256 = Hmac<Sha256>;

/// Sign payload: returns "t=1234567890,v1=hex_signature"
pub fn sign_payload(secret: &str, payload: &str, timestamp: i64) -> String {
    let signed = format!("{}.{}", timestamp, payload);
    let mut mac = HmacSha256::new_from_slice(secret.as_bytes())
        .expect("HMAC init failed");
    mac.update(signed.as_bytes());
    format!("t={},v1={}", timestamp, hex::encode(mac.finalize().into_bytes()))
}

/// Verify — tolerates 5-minute clock skew
pub fn verify_signature(secret: &str, payload: &str, signature: &str) -> bool {
    use subtle::ConstantTimeEq;
    let parts: std::collections::HashMap<&str, &str> = signature
        .split(',')
        .filter_map(|p| {
            let mut kv = p.splitn(2, '=');
            Some((kv.next()?, kv.next()?))
        })
        .collect();

    let timestamp = match parts.get("t").and_then(|t| t.parse::<i64>().ok()) {
        Some(t) => t,
        None => return false,
    };
    let expected = match parts.get("v1") {
        Some(s) => *s,
        None => return false,
    };

    if (senti_chronos::Chronos.utc_now().timestamp() - timestamp).abs() > 300 {
        return false;
    }

    let computed = sign_payload(secret, payload, timestamp);
    let computed_sig = computed.split("v1=").nth(1).unwrap_or("");
    expected.as_bytes().ct_eq(computed_sig.as_bytes()).into()
}
