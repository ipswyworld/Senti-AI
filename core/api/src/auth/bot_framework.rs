// core/api/src/auth/bot_framework.rs
//
// A-60: Microsoft Bot Framework authentication for requests FROM the Bot Connector service (Teams) TO Senti's bot
// endpoint. The rules are Microsoft's ("Authentication with the Bot Connector API", bot-framework-rest-connector-
// authentication):
//
//   1. a Bearer JWT in Authorization, signed RS256 with a key from the Bot Framework OpenID metadata's jwks_uri;
//   2. iss == https://api.botframework.com;
//   3. aud == the bot's Microsoft App ID (TEAMS_APP_ID);
//   4. within nbf/exp, allowing 5 minutes of clock skew;
//   5. the token's serviceUrl claim == the Activity's serviceUrl (otherwise a forged Activity could make the bot send
//      its own credentials to an attacker's server when it replies);
//   6. the signing key is endorsed for the Activity's channelId (403 when it is not).
//
// Fails closed: no App ID configured, no token, unknown key, or any rule broken is a refusal. There is no switch to
// turn this off (Microsoft: "shouldn't expose a way to disable validation").

use std::time::{Duration, Instant};

use jsonwebtoken::{decode, decode_header, Algorithm, DecodingKey, Validation};
use once_cell::sync::Lazy;
use serde::Deserialize;
use tokio::sync::RwLock;

pub const ISSUER: &str = "https://api.botframework.com";
pub const OPENID_METADATA_URL: &str = "https://login.botframework.com/v1/.well-known/openidconfiguration";
pub const MAX_SKEW_SECS: i64 = 300;
/// Microsoft: refresh the cached metadata at least once every 24 hours.
const KEYS_TTL: Duration = Duration::from_secs(24 * 3600);
/// An unknown `kid` forces a refresh (keys can be added at any time), but no more often than this, so a stream of
/// tokens with made-up kids cannot turn into a stream of requests to Microsoft.
const FORCED_REFRESH_MIN_INTERVAL: Duration = Duration::from_secs(300);

#[derive(Debug, Clone, Deserialize)]
pub struct Jwk {
    pub kid: String,
    #[serde(default)]
    pub kty: String,
    pub n: Option<String>,
    pub e: Option<String>,
    #[serde(default)]
    pub endorsements: Vec<String>,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct JwkSet {
    pub keys: Vec<Jwk>,
}

#[derive(Debug, PartialEq)]
pub enum BotAuthError {
    /// 401: not a valid Bot Connector token for this bot.
    Unauthorized(String),
    /// 403: a valid token, but the key is not endorsed for this channel.
    Forbidden(String),
    /// The token names a key we do not have (refresh the key set and try once more).
    UnknownKey(String),
}

#[derive(Debug, Deserialize)]
struct ConnectorClaims {
    exp: i64,
    #[serde(default)]
    nbf: Option<i64>,
    #[serde(rename = "serviceUrl", default)]
    service_url: Option<String>,
}

fn same_service_url(a: &str, b: &str) -> bool {
    !a.is_empty() && a.trim_end_matches('/').eq_ignore_ascii_case(b.trim_end_matches('/'))
}

/// Check one Bot Connector token against the rules above. `now` is unix seconds.
pub fn verify_connector_token(
    token: &str,
    keys: &JwkSet,
    app_id: &str,
    channel_id: &str,
    activity_service_url: &str,
    now: i64,
) -> Result<(), BotAuthError> {
    use BotAuthError::*;
    if app_id.trim().is_empty() {
        return Err(Unauthorized("bot App ID not configured".into()));
    }
    let header = decode_header(token).map_err(|e| Unauthorized(format!("malformed token: {e}")))?;
    if header.alg != Algorithm::RS256 {
        return Err(Unauthorized(format!("algorithm {:?} not accepted", header.alg)));
    }
    let kid = header.kid.ok_or_else(|| Unauthorized("token names no signing key".into()))?;
    let jwk = keys.keys.iter().find(|k| k.kid == kid).ok_or_else(|| UnknownKey(kid.clone()))?;
    let (Some(n), Some(e)) = (jwk.n.as_deref(), jwk.e.as_deref()) else {
        return Err(Unauthorized("signing key is not an RSA key".into()));
    };
    if !jwk.kty.is_empty() && jwk.kty != "RSA" {
        return Err(Unauthorized("signing key is not an RSA key".into()));
    }
    let key = DecodingKey::from_rsa_components(n, e).map_err(|e| Unauthorized(format!("bad signing key: {e}")))?;

    let mut v = Validation::new(Algorithm::RS256);
    v.set_issuer(&[ISSUER]);
    v.set_audience(&[app_id]);
    // Time is checked below against `now` (with Microsoft's 5-minute skew), so tests can pin the clock.
    v.validate_exp = false;
    v.validate_nbf = false;
    v.set_required_spec_claims(&["exp", "iss", "aud"]);
    let claims = decode::<ConnectorClaims>(token, &key, &v)
        .map_err(|e| Unauthorized(format!("token rejected: {e}")))?
        .claims;

    if now > claims.exp + MAX_SKEW_SECS {
        return Err(Unauthorized("token expired".into()));
    }
    if let Some(nbf) = claims.nbf {
        if now + MAX_SKEW_SECS < nbf {
            return Err(Unauthorized("token not yet valid".into()));
        }
    }
    match claims.service_url.as_deref() {
        Some(su) if same_service_url(su, activity_service_url) => {}
        _ => return Err(Unauthorized("serviceUrl does not match the token".into())),
    }
    if channel_id.is_empty() || !jwk.endorsements.iter().any(|c| c == channel_id) {
        return Err(Forbidden(format!("signing key is not endorsed for channel '{channel_id}'")));
    }
    Ok(())
}

// ---- the key set, fetched from Microsoft and cached ------------------------------------------------------------

struct Cached {
    keys: JwkSet,
    fetched: Instant,
}

static KEY_CACHE: Lazy<RwLock<Option<Cached>>> = Lazy::new(|| RwLock::new(None));

#[derive(Deserialize)]
struct OpenIdMetadata {
    jwks_uri: String,
}

async fn fetch_keys() -> Result<JwkSet, String> {
    let metadata_url = std::env::var("BOT_FRAMEWORK_OPENID_URL").unwrap_or_else(|_| OPENID_METADATA_URL.to_string());
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(10))
        .build()
        .map_err(|e| format!("http client: {e}"))?;
    let meta: OpenIdMetadata = client.get(&metadata_url).send().await
        .and_then(|r| r.error_for_status())
        .map_err(|e| format!("openid metadata: {e}"))?
        .json().await
        .map_err(|e| format!("openid metadata body: {e}"))?;
    if !meta.jwks_uri.starts_with("https://") {
        return Err("jwks_uri is not https".into());
    }
    client.get(&meta.jwks_uri).send().await
        .and_then(|r| r.error_for_status())
        .map_err(|e| format!("jwks: {e}"))?
        .json::<JwkSet>().await
        .map_err(|e| format!("jwks body: {e}"))
}

/// The current key set: cached for 24 hours; `force` refetches (rate-limited) when a token names an unknown key.
pub async fn connector_keys(force: bool) -> Result<JwkSet, String> {
    {
        let cache = KEY_CACHE.read().await;
        if let Some(c) = cache.as_ref() {
            let age = c.fetched.elapsed();
            let fresh = age < KEYS_TTL;
            let may_force = age >= FORCED_REFRESH_MIN_INTERVAL;
            if fresh && !(force && may_force) {
                return Ok(c.keys.clone());
            }
        }
    }
    let mut cache = KEY_CACHE.write().await;
    // another request may have refreshed while we waited for the lock
    if let Some(c) = cache.as_ref() {
        if c.fetched.elapsed() < FORCED_REFRESH_MIN_INTERVAL {
            return Ok(c.keys.clone());
        }
    }
    match fetch_keys().await {
        Ok(keys) => {
            *cache = Some(Cached { keys: keys.clone(), fetched: Instant::now() });
            Ok(keys)
        }
        Err(e) => match cache.as_ref() {
            // Microsoft unreachable: keep using the last good set rather than refusing every Teams message.
            Some(c) => {
                tracing::warn!("Bot Framework key refresh failed, using cached keys: {e}");
                Ok(c.keys.clone())
            }
            None => Err(e),
        },
    }
}

/// Verify a Bot Connector request end to end: fetch keys, verify, refetch once on an unknown key.
pub async fn verify_connector_request(
    authorization: Option<&str>,
    app_id: &str,
    channel_id: &str,
    activity_service_url: &str,
) -> Result<(), BotAuthError> {
    let token = authorization
        .and_then(|h| h.strip_prefix("Bearer "))
        .filter(|t| !t.is_empty())
        .ok_or_else(|| BotAuthError::Unauthorized("missing Bearer token".into()))?;
    if app_id.trim().is_empty() {
        return Err(BotAuthError::Unauthorized("bot App ID not configured".into()));
    }
    let now = chrono::Utc::now().timestamp();
    let keys = connector_keys(false).await.map_err(BotAuthError::Unauthorized)?;
    match verify_connector_token(token, &keys, app_id, channel_id, activity_service_url, now) {
        Err(BotAuthError::UnknownKey(_)) => {
            let keys = connector_keys(true).await.map_err(BotAuthError::Unauthorized)?;
            match verify_connector_token(token, &keys, app_id, channel_id, activity_service_url, now) {
                Err(BotAuthError::UnknownKey(kid)) => Err(BotAuthError::Unauthorized(format!("unknown signing key {kid}"))),
                other => other,
            }
        }
        other => other,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use BotAuthError::*;

    // Vectors made with PyJWT + cryptography from throwaway RSA keys; only the PUBLIC halves are here, and the
    // private keys were never saved. Token times: nbf 1700000000, exp 1700003600.
    const N1: &str = "l8gUZprWuI6R36Odk18TzBF0Ws2kaRfwhMPGyihPQi9Bpk3nN__LcCBpfb_dCdI-pN9M1JYunE5siJd52CjovevHAhP2OiIPgDAQqr6RNpecREz3pNWpQjOvqgvVnQKJu_ciD4pcUnmrNNL5OMAcLXOvsswDUTHgCqJuu-aXPF5elZNMWgJjIyL4-36iplbByAtFFz1T2b9pz8PPGHFACmVyz-hdxIX61RyZ6Blj0fnXCrFDfWPDlhsLTX49yGoqHsUEgC6-msAtKIrmtlC5A02WesI1UBZiAh7y08D-TKQScNg2bm2AWHnLwGE0dx7swnZwdAL5l9eSXgmX4Q1D6w";
    const N2: &str = "y7GygCKWPjJ9kX4lVJOG84PRwf6UCJseToFEnFcp4-DY3_8xFx-j9hjSdzbaqf10vKlvDg-zDICM9krE-YhmqcMuUGObxcGPcdJvLy7PjllC4Rz5c-Lb_KKg99v6qhhSRYfvBNM54WBB97nnLwkRLK1-QgumFZN3CxOpr8PfVIX0TdLUh-gIPTjRu9fI_JfAV8GEERm6ZJtQlV1_vSQiwRc79yEOx6raOsmeetoM3OXiBfhSnxMXZHN31ATeJE2oTkDeGW7-fDFEci7jUSgxd2knEa1C036z-PY4EkRylktELsoTFR78v6kj93Mmtt58fssO1BuYDpoZv958_v0dfw";
    const E: &str = "AQAB";
    const GOOD: &str = "eyJhbGciOiJSUzI1NiIsImtpZCI6ImJmLWtleS0xIiwidHlwIjoiSldUIn0.eyJpc3MiOiJodHRwczovL2FwaS5ib3RmcmFtZXdvcmsuY29tIiwiYXVkIjoiYXBwLTEyMyIsInNlcnZpY2VVcmwiOiJodHRwczovL3NtYmEudHJhZmZpY21hbmFnZXIubmV0L2VtZWEvIiwibmJmIjoxNzAwMDAwMDAwLCJleHAiOjE3MDAwMDM2MDB9.cI6OVMGrzdXY_ocuqp0RjIagAvXVyEg6-mn5mFYky3E2GoWFoecyK-5oEZ3zsfHRMQ8sqSfULXd-YCAMCUKUZm1drxkFBwdqxCZktcVR4eWQW3nh8RELj1Mi8n_3TrJCVXb0x1JqK2PjEvkPnzaofsnGFyMluhbQIhA2OhqES-FQswBoYMNGjJmhjEUU-Yy0wq_2CyXZbvmUrsiKigrjjVzmwTh_yOq5ZSfF-pt2kfBI8xKf8wsCWxSyuQ6NrTGY_RyOD--EIM6_GdmKp4qqlW2oGc-j18VF5xd9IWoCxjnO0jqv4XZiuGu73t01CenmmJMcqL00UDOqLFtpm_RCGA"; // secret-scan: allow gitleaks:allow (test token signed by a throwaway key)
    const WRONG_AUD: &str = "eyJhbGciOiJSUzI1NiIsImtpZCI6ImJmLWtleS0xIiwidHlwIjoiSldUIn0.eyJpc3MiOiJodHRwczovL2FwaS5ib3RmcmFtZXdvcmsuY29tIiwiYXVkIjoic29tZW9uZS1lbHNlIiwic2VydmljZVVybCI6Imh0dHBzOi8vc21iYS50cmFmZmljbWFuYWdlci5uZXQvZW1lYS8iLCJuYmYiOjE3MDAwMDAwMDAsImV4cCI6MTcwMDAwMzYwMH0.ICKxqa_P6cfNpUzT7G8xwWv099P3EMz3GvVZZaHy8NKTiIB5Zmu6LwlDPaV2k68aSviVdvRUYga3b8lbxErWMwdcZjkhnVehG4LBR8Uknc6sHSjsjTD_hoowk54EQjpjchTvcy8To1EGU2RIBNJ5-E7mqAHFdmzaAmbHVQ_bMslSxtq5p09SNfOZTJA_NwfKhAGFZvztDgK6U5aMxp-L-NZkq8a7rPvjJ0XJFZcggRHZod2HTeAihtR4Equ_2S6qWQxlBjwbL5rq5hOoV23Yzrqv2EeKAoCcnIP87vYEhLWaSodb_J8VjPCKXhHdjGb7xm0JCz4f3CDwg9jj8KFWqA"; // secret-scan: allow gitleaks:allow
    const WRONG_ISS: &str = "eyJhbGciOiJSUzI1NiIsImtpZCI6ImJmLWtleS0xIiwidHlwIjoiSldUIn0.eyJpc3MiOiJodHRwczovL2V2aWwuZXhhbXBsZSIsImF1ZCI6ImFwcC0xMjMiLCJzZXJ2aWNlVXJsIjoiaHR0cHM6Ly9zbWJhLnRyYWZmaWNtYW5hZ2VyLm5ldC9lbWVhLyIsIm5iZiI6MTcwMDAwMDAwMCwiZXhwIjoxNzAwMDAzNjAwfQ.U0LTB6ffY1hkISPvp8uzY1ungWkeaLkyPLSkq9zSBp4LoLS9s6vTsnUZOi-O4VJ1lyQ86g-4_8xgybTc8sE6b6pk6rWg8T753YTvZ_ETiH8YBfuk8p92vdoJRSXcGw_Z09H84AOKPPp3whxUgaI95_2JVGA7i46zKeTCPsf1pQwnuE97cKhaExUDX3SZFCEXQgkUIkI1Le9_rQKngDj98ERZ2hYJy3meazreRH9gb-2QbK2PfhtP8pncipwa_z9Fa4crHs1wwAz9ZcOmWVuNvZYoi0F1YoQ5aqcuzFuX7UxCTZ46tyqmWdEZETJYWSbithFWCj8cjYFyPqIsGNxLSg"; // secret-scan: allow gitleaks:allow
    const OTHER_SERVICE_URL: &str = "eyJhbGciOiJSUzI1NiIsImtpZCI6ImJmLWtleS0xIiwidHlwIjoiSldUIn0.eyJpc3MiOiJodHRwczovL2FwaS5ib3RmcmFtZXdvcmsuY29tIiwiYXVkIjoiYXBwLTEyMyIsInNlcnZpY2VVcmwiOiJodHRwczovL2F0dGFja2VyLmV4YW1wbGUvIiwibmJmIjoxNzAwMDAwMDAwLCJleHAiOjE3MDAwMDM2MDB9.HvQ7G6MtwuDy998n6nXs9zTiJ55msQOjJSAvBRK_G6dqQMmwheEBjZ7RF8Ogh7L3tIJmIJacI3I_pKIuZNrCAuoww4IggfmW0wYe02Xi2oSMK3Q96Mj5j6HabL6vksJVCH2ZTjmR7cPJ6FgP-K-__QWlRZgrp5Z4l6gtKHnaEWsbet92g2NCRUC8Wa02HcWNcS0ogu0XJJRja1Vqwu_ToXlgWVZtlTkk_2J_XY44r4lgtVu0tyi42cG3wr4RldhXmWS2as_CG9NKmwvn63Gmi5tP75VIB01tHjvywSmmUQmlpfUeKwfxKABIVyZp9QHoNL3sVu-5kkWXKI3JBcM7TQ"; // secret-scan: allow gitleaks:allow
    const NO_SERVICE_URL: &str = "eyJhbGciOiJSUzI1NiIsImtpZCI6ImJmLWtleS0xIiwidHlwIjoiSldUIn0.eyJpc3MiOiJodHRwczovL2FwaS5ib3RmcmFtZXdvcmsuY29tIiwiYXVkIjoiYXBwLTEyMyIsIm5iZiI6MTcwMDAwMDAwMCwiZXhwIjoxNzAwMDAzNjAwfQ.khR7klg5REoIu-QrGgmYJrQC5scI90TRy4mBWiDjyNTZZw9K_Zm-Zsw5O3lyUROD7x5p0Jt3aMRNR3b2V2RD9Ky7Sf4XebVIXbEY4zzc5Y7nwmUFqpRKFhHKTMg5Qn5JoDA8fSALu1cI0lZv970Gs2sJ9xn4qJfIOpgayqSqQ_qERMXvzyQMRGInXvVlFDVrHlB6vDlBz05U_3CoGw6GVf14PjiveclubLC8WdEuNUIpJo9je8LGKXrqk5u6aD3uZa3sJUxGpKLobRFdalCOdAj8KKCK_7fCuu3jgWFU1LVptqLR0miylqMgJubL5_gEVe72M76_DzF2ZL8jjsvYng"; // secret-scan: allow gitleaks:allow
    const FORGED_SIGNATURE: &str = "eyJhbGciOiJSUzI1NiIsImtpZCI6ImJmLWtleS0xIiwidHlwIjoiSldUIn0.eyJpc3MiOiJodHRwczovL2FwaS5ib3RmcmFtZXdvcmsuY29tIiwiYXVkIjoiYXBwLTEyMyIsInNlcnZpY2VVcmwiOiJodHRwczovL3NtYmEudHJhZmZpY21hbmFnZXIubmV0L2VtZWEvIiwibmJmIjoxNzAwMDAwMDAwLCJleHAiOjE3MDAwMDM2MDB9.K4pFoLT8hfNirGMyBBcOKqSOYSKBqiK_ykQjmOuOTjOP3PwIpjuNkWu8mXlXhMIYa03ewHfaOTn9CtHi11gCrtv-cH_9Tz3xzl2wOuNOrYEJAbdo7tGkOcbge5aYPJgtthp0uPuY4y41GCUkHSeECMIpBwmzh4YipZBr2lZU1lWOTVZRWVaKSEhFX7aPu67R4bpg_aYFVvtY9UBuUHot9zW84gwHQBOqAFhs_vPt7KlP9bA9444vNeo5FbIigaIcxPewz_NoZqyk7pcTzQaMf_4vuG0GVhvhKit0dhHJoBKcf7B2OToQwt0nJWOYC-ymPSzepHUEoRhTRiYty3Sl7Q"; // secret-scan: allow gitleaks:allow
    const UNKNOWN_KID: &str = "eyJhbGciOiJSUzI1NiIsImtpZCI6Im5vcGUiLCJ0eXAiOiJKV1QifQ.eyJpc3MiOiJodHRwczovL2FwaS5ib3RmcmFtZXdvcmsuY29tIiwiYXVkIjoiYXBwLTEyMyIsInNlcnZpY2VVcmwiOiJodHRwczovL3NtYmEudHJhZmZpY21hbmFnZXIubmV0L2VtZWEvIiwibmJmIjoxNzAwMDAwMDAwLCJleHAiOjE3MDAwMDM2MDB9.MFFV2b_zVe_dBBRixb8GDASsPrbhm9PpscQrtYHjtqpVL3ZajK3KvDnFy3OSaR5tcCqroqVSPtj5xZ4GPhUCZf0gnhRYp5IZpC63w2RMbiSSnNVsTJNl8EaHhRQ1inInis9Xc6HHVO_P-3dU66TY7xFCAbj349kXXA4vhqrWp1tj7IkV-otWHMgG0qdGM7qMTqqHHNtaCBT4WurTXgynZMhIS3IytIXrQ8L51iiBAbTX6l-YjzgCAuDSu8Ugw5_77yQbjLcbeHkZ_haclBF8UC5oXpEN1lLrOqMAdpUVUKKW4PaQjgj9mNff44XBXi8ykKzD88O4c-ihTjwKIMi6EQ"; // secret-scan: allow gitleaks:allow
    const NOT_ENDORSED: &str = "eyJhbGciOiJSUzI1NiIsImtpZCI6ImJmLWtleS0yIiwidHlwIjoiSldUIn0.eyJpc3MiOiJodHRwczovL2FwaS5ib3RmcmFtZXdvcmsuY29tIiwiYXVkIjoiYXBwLTEyMyIsInNlcnZpY2VVcmwiOiJodHRwczovL3NtYmEudHJhZmZpY21hbmFnZXIubmV0L2VtZWEvIiwibmJmIjoxNzAwMDAwMDAwLCJleHAiOjE3MDAwMDM2MDB9.s_JdC-vZDZAZ4NZCDvohlcsiY2f-0yEmuOEqyrJ188onOwWy4Y0KTcCQbAc5IlI-yTn9LaAH9wux57RsBluVydagutX_hAS1v1QpQoWNVHoadSyIUp4l9Zf_1XhQK96J1Zwj4ivuNTNxbwSsYB9u6NTWteuSnTmnSDzPkXhGf3lrFB86O9mt9urCOcofofwCVvV1P0RR7pYkK_aN7nX_60LS-I1EGRQX7WhCfBbasppPxmBuDy7InwN2cInnrgh3JfmLgDo9t1V3uxspvoFWJ5k_2m_OPHm_pkrtkIH3vKABxbmyxzb-zegOd-xNDDtJPqY58HKkOi4A_pwGwiFR3A"; // secret-scan: allow gitleaks:allow
    const HS256: &str = "eyJhbGciOiJIUzI1NiIsImtpZCI6ImJmLWtleS0xIiwidHlwIjoiSldUIn0.eyJpc3MiOiJodHRwczovL2FwaS5ib3RmcmFtZXdvcmsuY29tIiwiYXVkIjoiYXBwLTEyMyIsInNlcnZpY2VVcmwiOiJodHRwczovL3NtYmEudHJhZmZpY21hbmFnZXIubmV0L2VtZWEvIiwibmJmIjoxNzAwMDAwMDAwLCJleHAiOjE3MDAwMDM2MDB9.FPbBOnJSWZIXOKbMXTuNGkklXUZdJtBdtxSMU5_PWaQ"; // secret-scan: allow gitleaks:allow

    const APP: &str = "app-123";
    const SU: &str = "https://smba.trafficmanager.net/emea/";
    const NOW: i64 = 1_700_001_000;

    fn keys() -> JwkSet {
        JwkSet { keys: vec![
            Jwk { kid: "bf-key-1".into(), kty: "RSA".into(), n: Some(N1.into()), e: Some(E.into()),
                  endorsements: vec!["msteams".into(), "webchat".into()] },
            Jwk { kid: "bf-key-2".into(), kty: "RSA".into(), n: Some(N2.into()), e: Some(E.into()),
                  endorsements: vec!["webchat".into()] },
        ]}
    }

    fn check(token: &str) -> Result<(), BotAuthError> {
        verify_connector_token(token, &keys(), APP, "msteams", SU, NOW)
    }

    #[test]
    fn a_genuine_connector_token_passes() {
        assert_eq!(check(GOOD), Ok(()));
        // trailing slash and case differences in serviceUrl are the same endpoint
        assert_eq!(verify_connector_token(GOOD, &keys(), APP, "msteams",
                                          "https://SMBA.trafficmanager.net/emea", NOW), Ok(()));
    }

    #[test]
    fn every_broken_rule_is_refused() {
        for (name, t) in [("aud", WRONG_AUD), ("iss", WRONG_ISS), ("serviceUrl", OTHER_SERVICE_URL),
                          ("no serviceUrl", NO_SERVICE_URL), ("signature", FORGED_SIGNATURE), ("HS256", HS256)] {
            assert!(matches!(check(t), Err(Unauthorized(_))), "{name} was accepted: {:?}", check(t));
        }
        assert!(matches!(check("not-a-jwt"), Err(Unauthorized(_))));
    }

    #[test]
    fn a_forged_activity_cannot_redirect_the_reply() {
        // a real token, replayed with an Activity pointing the reply at another server
        assert!(matches!(verify_connector_token(GOOD, &keys(), APP, "msteams", "https://attacker.example/", NOW),
                         Err(Unauthorized(_))));
    }

    #[test]
    fn time_window_allows_five_minutes_of_skew() {
        let at = |now| verify_connector_token(GOOD, &keys(), APP, "msteams", SU, now);
        assert_eq!(at(1_700_003_600 + 300), Ok(()));
        assert!(matches!(at(1_700_003_600 + 301), Err(Unauthorized(_))));
        assert_eq!(at(1_700_000_000 - 300), Ok(()));
        assert!(matches!(at(1_700_000_000 - 301), Err(Unauthorized(_))));
    }

    #[test]
    fn endorsement_is_per_channel() {
        assert!(matches!(check(NOT_ENDORSED), Err(Forbidden(_))));
        assert_eq!(verify_connector_token(NOT_ENDORSED, &keys(), APP, "webchat", SU, NOW), Ok(()));
        assert!(matches!(verify_connector_token(GOOD, &keys(), APP, "", SU, NOW), Err(Forbidden(_))));
    }

    #[test]
    fn unknown_key_asks_for_a_refresh_and_no_app_id_fails_closed() {
        assert_eq!(check(UNKNOWN_KID), Err(UnknownKey("nope".into())));
        assert!(matches!(verify_connector_token(GOOD, &keys(), "", "msteams", SU, NOW), Err(Unauthorized(_))));
        assert!(matches!(verify_connector_token(GOOD, &keys(), APP, "msteams", SU, NOW).and(
            verify_connector_token(GOOD, &JwkSet::default(), APP, "msteams", SU, NOW)), Err(UnknownKey(_))));
    }
}
