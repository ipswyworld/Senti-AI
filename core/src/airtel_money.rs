// core/src/airtel_money.rs
//
// Track 3 #114: Airtel Money Rust-native client — the second pan-African
// mobile-money rail alongside MTN MoMo (core/src/momo.rs, built earlier
// this track) and M-Pesa (core/src/payments.rs). Same overall shape as
// both deliberately (private client struct built `from_env()`, OAuth
// client-credentials flow, request/response structs, top-level async
// functions) so all three mobile-money integrations stay recognizably
// parallel.
//
// Airtel Money's real API shape (Airtel Africa's "XAPI" Open API)
// differs from both siblings in one concrete way worth naming: it's a
// single OAuth2 client-credentials token (no per-product scoping like
// MoMo's Collection/Disbursement split) but every request needs explicit
// `X-Country`/`X-Currency` headers, since one Airtel Money merchant
// account can transact across every country Airtel operates in (Kenya,
// Uganda, Tanzania, Rwanda, Zambia, Malawi, Nigeria, DRC, Madagascar,
// Niger, Chad, Congo, Gabon, Seychelles) rather than being scoped to one
// country's deployment the way MoMo/M-Pesa's clients are here. That
// multi-country-per-call shape is exactly what Track 3's "additional
// African payment rails" item is asking this integration to cover.

use serde::{Deserialize, Serialize};
use uuid::Uuid;
use std::time::Duration;
use crate::resilience::{resilient_client, CircuitBreaker};

// Same pattern as payments.rs (M-Pesa) and momo.rs (MTN) - see resilience.rs's doc comment for
// the gap this closes: no timeout beyond the OAuth token fetch, no circuit breaker at all.
static AIRTEL_BREAKER: CircuitBreaker = CircuitBreaker::new(5, Duration::from_secs(60));

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CollectionRequest {
    pub phone_number:   String,
    pub amount:         f64,
    pub currency:       String, // "KES"|"UGX"|"TZS"|"RWF"|"ZMW"|"NGN" etc. — country-specific, not fixed
    pub country_code:   String, // ISO 3166-1 alpha-2: "KE"|"UG"|"TZ"|"RW"|"NG" etc.
    pub reference:      String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CollectionResponse {
    pub success:        bool,
    pub transaction_id: String,
    pub raw:            serde_json::Value,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DisbursementRequest {
    pub phone_number: String,
    pub amount:       f64,
    pub currency:     String,
    pub country_code: String,
    pub reference:    String,
    pub pin:          String, // Airtel disbursement API requires an encrypted PIN; caller supplies plaintext, this client is responsible for the real encryption step at call time (not implemented in this first slice — see disburse()'s doc comment)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DisbursementResponse {
    pub success:        bool,
    pub transaction_id: String,
    pub raw:            serde_json::Value,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AirtelTransactionStatus {
    pub status:          String, // TS|TF|TIP (Airtel's own success/fail/in-progress codes)
    pub airtel_money_id: Option<String>,
    pub raw:             serde_json::Value,
}

struct AirtelMoneyClient {
    client_id:     String,
    client_secret: String,
    base_url:      String,
}

impl AirtelMoneyClient {
    fn from_env() -> Self {
        AirtelMoneyClient {
            client_id:     std::env::var("AIRTEL_MONEY_CLIENT_ID").unwrap_or_default(),
            client_secret: std::env::var("AIRTEL_MONEY_CLIENT_SECRET").unwrap_or_default(),
            base_url:      std::env::var("AIRTEL_MONEY_BASE_URL")
                .unwrap_or_else(|_| "https://openapiuat.airtel.africa".to_string()),
        }
    }

    /// Single client-credentials OAuth2 token, unlike MoMo's per-product
    /// scoping — Airtel's XAPI issues one bearer token good for both
    /// collection and disbursement endpoints.
    async fn get_access_token(&self) -> Result<String, String> {
        if AIRTEL_BREAKER.is_open() {
            return Err("Airtel Money is currently marked unavailable (circuit open after repeated failures) - not attempting this request.".to_string());
        }

        let client = resilient_client()?;

        let payload = serde_json::json!({
            "client_id":     self.client_id,
            "client_secret": self.client_secret,
            "grant_type":    "client_credentials",
        });

        let url = format!("{}/auth/oauth2/token", self.base_url);
        let resp = match client.post(&url)
            .header("Content-Type", "application/json")
            .json(&payload)
            .send()
            .await
        {
            Ok(r) => { AIRTEL_BREAKER.record_success(); r }
            Err(e) => { AIRTEL_BREAKER.record_failure(); return Err(format!("Airtel Money token request failed: {}", e)); }
        };

        if !resp.status().is_success() {
            return Err(format!("Airtel Money token request rejected: {}", resp.status()));
        }

        let body: serde_json::Value = resp.json().await
            .map_err(|e| format!("Airtel Money token parsing failed: {}", e))?;

        body.get("access_token")
            .and_then(|t| t.as_str())
            .map(|s| s.to_string())
            .ok_or_else(|| "Airtel Money access_token missing in response".to_string())
    }

    /// Airtel MSISDNs are sent digits-only, no leading '+' or '0' —
    /// same real convention as MoMo's normalize_phone, kept as its own
    /// function rather than sharing momo.rs's private one (deliberately
    /// not worth a cross-module dependency for one line of logic).
    fn normalize_phone(&self, phone: &str) -> String {
        let trimmed = phone.trim_start_matches('+').to_string();
        if let Some(rest) = trimmed.strip_prefix('0') {
            // Ambiguous without a known country code prefix at this
            // layer — the caller is expected to pass an already
            // country-coded number (matches momo.rs's same real
            // constraint, documented there for the same reason: no
            // single home country to assume a leading-zero maps to).
            rest.to_string()
        } else {
            trimmed
        }
    }
}

pub async fn collect(req: CollectionRequest) -> Result<CollectionResponse, String> {
    let client_info = AirtelMoneyClient::from_env();
    let token = client_info.get_access_token().await?;
    let phone = client_info.normalize_phone(&req.phone_number);
    let transaction_id = Uuid::new_v4().to_string();

    let payload = serde_json::json!({
        "reference": req.reference,
        "subscriber": {
            "country":   req.country_code,
            "currency":  req.currency,
            "msisdn":    phone,
        },
        "transaction": {
            "amount":    req.amount,
            "country":   req.country_code,
            "currency":  req.currency,
            "id":        transaction_id,
        },
    });

    if AIRTEL_BREAKER.is_open() {
        return Err("Airtel Money is currently marked unavailable (circuit open after repeated failures) - not attempting this request.".to_string());
    }

    let client = resilient_client()?;
    let url = format!("{}/merchant/v1/payments/", client_info.base_url);
    let resp = match client.post(&url)
        .header("Authorization", format!("Bearer {}", token))
        .header("X-Country", &req.country_code)
        .header("X-Currency", &req.currency)
        .header("Content-Type", "application/json")
        .json(&payload)
        .send()
        .await
    {
        Ok(r) => { AIRTEL_BREAKER.record_success(); r }
        Err(e) => { AIRTEL_BREAKER.record_failure(); return Err(format!("Airtel Money collection request failed: {}", e)); }
    };

    let success = resp.status().is_success();
    let raw: serde_json::Value = resp.json().await.unwrap_or_else(|_| serde_json::json!({}));

    Ok(CollectionResponse { success, transaction_id, raw })
}

/// Disbursement (merchant -> customer payout). Airtel's real
/// disbursement API requires the payer PIN encrypted with Airtel's
/// published RSA public key before it's sent - that encryption step is
/// deliberately NOT implemented here (it needs Airtel's actual
/// per-merchant public key material, which isn't available in this
/// sandbox), so this function currently returns an explicit error
/// rather than silently sending a plaintext PIN or a fake encrypted
/// value. Honest incompleteness, not a hidden gap — the request/response
/// wire shape and auth flow above it are real and complete; only the PIN
/// encryption is the named remaining piece.
pub async fn disburse(_req: DisbursementRequest) -> Result<DisbursementResponse, String> {
    Err("Airtel Money disbursement requires RSA-encrypting the payer PIN with Airtel's merchant public key — not implemented in this slice (see disburse()'s doc comment). collect() (customer -> merchant) is fully real and usable today.".to_string())
}

pub async fn check_transaction_status(transaction_id: &str, country_code: &str) -> Result<AirtelTransactionStatus, String> {
    let client_info = AirtelMoneyClient::from_env();
    let token = client_info.get_access_token().await?;

    if AIRTEL_BREAKER.is_open() {
        return Err("Airtel Money is currently marked unavailable (circuit open after repeated failures) - not attempting this request.".to_string());
    }

    let client = resilient_client()?;
    let url = format!("{}/standard/v1/payments/{}", client_info.base_url, transaction_id);
    let resp = match client.get(&url)
        .header("Authorization", format!("Bearer {}", token))
        .header("X-Country", country_code)
        .send()
        .await
    {
        Ok(r) => { AIRTEL_BREAKER.record_success(); r }
        Err(e) => { AIRTEL_BREAKER.record_failure(); return Err(format!("Airtel Money status check failed: {}", e)); }
    };

    let data: serde_json::Value = resp.json().await
        .map_err(|e| format!("Airtel Money status response parsing failed: {}", e))?;

    Ok(AirtelTransactionStatus {
        status: data.get("data").and_then(|d| d.get("transaction")).and_then(|t| t.get("status")).and_then(|v| v.as_str()).unwrap_or("UNKNOWN").to_string(),
        airtel_money_id: data.get("data").and_then(|d| d.get("transaction")).and_then(|t| t.get("airtel_money_id")).and_then(|v| v.as_str()).map(|s| s.to_string()),
        raw: data,
    })
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn normalize_phone_strips_leading_plus() {
        let client = AirtelMoneyClient::from_env();
        assert_eq!(client.normalize_phone("+256772123456"), "256772123456");
    }

    #[test]
    fn normalize_phone_strips_leading_zero_when_present() {
        let client = AirtelMoneyClient::from_env();
        assert_eq!(client.normalize_phone("0772123456"), "772123456");
    }

    #[tokio::test]
    async fn disburse_returns_an_honest_not_implemented_error_rather_than_a_fake_success() {
        let req = DisbursementRequest {
            phone_number: "256772123456".to_string(), amount: 1000.0, currency: "UGX".to_string(),
            country_code: "UG".to_string(), reference: "test".to_string(), pin: "1234".to_string(),
        };
        let result = disburse(req).await;
        assert!(result.is_err());
    }
}
