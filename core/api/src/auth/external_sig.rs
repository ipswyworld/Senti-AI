// core/api/src/auth/external_sig.rs
//
// A-60: signature checks for callers that cannot carry a Senti JWT (Telegram sign-in, Slack events). Each route
// that uses these is on the RLS middleware's no-JWT list, so the signature is the ONLY thing standing between the
// internet and the handler. Every check fails closed: a missing secret, a missing field, a stale timestamp or a bad
// signature is a refusal, never a pass.

use std::collections::BTreeMap;

use hmac::{Hmac, Mac};
use sha2::{Digest, Sha256};
use subtle::ConstantTimeEq;

type HmacSha256 = Hmac<Sha256>;

/// Telegram login data older than this is refused (replay window).
pub const TELEGRAM_MAX_AGE_SECS: i64 = 86_400;
/// Slack's own recommendation: refuse requests whose timestamp is more than five minutes off.
pub const SLACK_MAX_SKEW_SECS: i64 = 300;

fn hmac_hex(key: &[u8], msg: &[u8]) -> Option<String> {
    let mut mac = HmacSha256::new_from_slice(key).ok()?;
    mac.update(msg);
    Some(hex::encode(mac.finalize().into_bytes()))
}

fn ct_eq(a: &str, b: &str) -> bool {
    a.len() == b.len() && bool::from(a.as_bytes().ct_eq(b.as_bytes()))
}

/// Telegram Login Widget check (https://core.telegram.org/widgets/login#checking-authorization):
/// `hash == hex(HMAC_SHA256(key = SHA256(bot_token), data_check_string))`, where the data-check-string is every
/// received field except `hash`, as `key=value`, sorted by key, joined with '\n'. `fields` must hold exactly the
/// fields Telegram sent (id, first_name, last_name, username, photo_url, auth_date; absent ones left out).
pub fn verify_telegram_login(fields: &BTreeMap<String, String>, hash: &str, bot_token: &str, now: i64) -> bool {
    if bot_token.is_empty() || hash.is_empty() {
        return false;
    }
    let Some(auth_date) = fields.get("auth_date").and_then(|v| v.parse::<i64>().ok()) else { return false };
    if now - auth_date > TELEGRAM_MAX_AGE_SECS || auth_date - now > 60 {
        return false;
    }
    let data_check = fields.iter().map(|(k, v)| format!("{k}={v}")).collect::<Vec<_>>().join("\n");
    let secret = Sha256::digest(bot_token.as_bytes());
    match hmac_hex(&secret, data_check.as_bytes()) {
        Some(expected) => ct_eq(&expected, &hash.to_ascii_lowercase()),
        None => false,
    }
}

/// Slack request signing (https://api.slack.com/authentication/verifying-requests-from-slack):
/// `X-Slack-Signature == "v0=" + hex(HMAC_SHA256(signing_secret, "v0:{timestamp}:{raw body}"))`, with the
/// `X-Slack-Request-Timestamp` within five minutes of now.
pub fn verify_slack_request(signing_secret: &str, timestamp: &str, body: &[u8], signature: &str, now: i64) -> bool {
    if signing_secret.is_empty() || signature.is_empty() {
        return false;
    }
    let Ok(ts) = timestamp.parse::<i64>() else { return false };
    if (now - ts).abs() > SLACK_MAX_SKEW_SECS {
        return false;
    }
    let mut base = format!("v0:{timestamp}:").into_bytes();
    base.extend_from_slice(body);
    match hmac_hex(signing_secret.as_bytes(), &base) {
        Some(hex) => ct_eq(&format!("v0={hex}"), signature),
        None => false,
    }
}

/// Meta (WhatsApp Cloud API) webhook signing (https://developers.facebook.com/docs/graph-api/webhooks/getting-started):
/// `X-Hub-Signature-256 == "sha256=" + hex(HMAC_SHA256(app_secret, raw body))`.
pub fn verify_meta_signature(app_secret: &str, body: &[u8], signature: &str) -> bool {
    if app_secret.is_empty() || signature.is_empty() {
        return false;
    }
    match hmac_hex(app_secret.as_bytes(), body) {
        Some(hex) => ct_eq(&format!("sha256={hex}"), &signature.to_ascii_lowercase()),
        None => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn meta_signature() {
        // Vector from Python's hmac/hashlib.
        let body = br#"{"object":"whatsapp_business_account","entry":[]}"#;
        let sig = "sha256=3b7700ae20d8f9395c72e54515040776bb4a62c6c90edc14f71654c788418168";
        assert!(verify_meta_signature("meta-app-secret-123", body, sig));
        assert!(!verify_meta_signature("meta-app-secret-123", br#"{"object":"forged"}"#, sig));
        assert!(!verify_meta_signature("other-secret", body, sig));
        assert!(!verify_meta_signature("", body, sig));
        assert!(!verify_meta_signature("meta-app-secret-123", body, ""));
    }

    // Vectors computed independently with Python's hmac/hashlib, not with this code.
    const BOT: &str = "123456:TEST-bot-token"; // secret-scan: allow gitleaks:allow (made-up test value)
    const TG_HASH: &str = "7ac969267a0074bd3f221414e006d32c81b2a1f8552d9f1774ce1a689a0c233a";
    const NOW: i64 = 1_765_400_100;

    fn tg_fields() -> BTreeMap<String, String> {
        [("id", "424242"), ("first_name", "Amani"), ("username", "amani_k"), ("auth_date", "1765400000")]
            .into_iter().map(|(k, v)| (k.to_string(), v.to_string())).collect()
    }

    #[test]
    fn telegram_accepts_a_genuine_login() {
        assert!(verify_telegram_login(&tg_fields(), TG_HASH, BOT, NOW));
        assert!(verify_telegram_login(&tg_fields(), &TG_HASH.to_uppercase(), BOT, NOW));
    }

    #[test]
    fn telegram_refuses_forgery_staleness_and_missing_config() {
        let mut other_user = tg_fields();
        other_user.insert("id".into(), "999".into()); // someone else's id with the same hash
        assert!(!verify_telegram_login(&other_user, TG_HASH, BOT, NOW));
        assert!(!verify_telegram_login(&tg_fields(), TG_HASH, "another-bot", NOW));
        assert!(!verify_telegram_login(&tg_fields(), TG_HASH, "", NOW));
        assert!(!verify_telegram_login(&tg_fields(), "", BOT, NOW));
        assert!(!verify_telegram_login(&tg_fields(), TG_HASH, BOT, 1_765_400_000 + TELEGRAM_MAX_AGE_SECS + 1));
        let mut no_date = tg_fields();
        no_date.remove("auth_date");
        assert!(!verify_telegram_login(&no_date, TG_HASH, BOT, NOW));
    }

    const SLACK_SECRET: &str = "8f742231b10e8888abcd99yyyzzz85a5"; // secret-scan: allow gitleaks:allow (Slack docs example)
    const SLACK_TS: &str = "1765400000";
    const SLACK_BODY: &str = r#"{"type":"event_callback","event":{"type":"message","text":"hi"}}"#;
    const SLACK_SIG: &str = "v0=18a71046d49e7a79b636f32f9b1e2904b148079b1baf860ff8daa05c5b3a718f";

    #[test]
    fn slack_accepts_a_genuine_request() {
        assert!(verify_slack_request(SLACK_SECRET, SLACK_TS, SLACK_BODY.as_bytes(), SLACK_SIG, NOW));
    }

    #[test]
    fn slack_refuses_tampering_replay_and_missing_config() {
        let tampered = SLACK_BODY.replace("hi", "pay");
        assert!(!verify_slack_request(SLACK_SECRET, SLACK_TS, tampered.as_bytes(), SLACK_SIG, NOW));
        assert!(!verify_slack_request("wrong-secret", SLACK_TS, SLACK_BODY.as_bytes(), SLACK_SIG, NOW));
        assert!(!verify_slack_request("", SLACK_TS, SLACK_BODY.as_bytes(), SLACK_SIG, NOW));
        assert!(!verify_slack_request(SLACK_SECRET, SLACK_TS, SLACK_BODY.as_bytes(), "", NOW));
        assert!(!verify_slack_request(SLACK_SECRET, SLACK_TS, SLACK_BODY.as_bytes(), SLACK_SIG, 1_765_400_000 + 301));
        assert!(!verify_slack_request(SLACK_SECRET, "not-a-number", SLACK_BODY.as_bytes(), SLACK_SIG, NOW));
    }
}
