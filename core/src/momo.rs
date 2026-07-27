// core/src/momo.rs
//
// Track 3 Wave 3.4: MTN Mobile Money (MoMo) Rust-native client — the
// mobile-money sibling to M-Pesa (`core/src/payments.rs`), built the same
// way M-Pesa itself was: a native Rust integration, not a Python
// `BankConnector` ABC implementation (M-Pesa was never modeled that way
// either, so there's no established precedent to break by doing the
// same here). Same overall shape as `payments.rs` deliberately — a
// private client struct built `from_env()`, an OAuth-token-based auth
// flow, request/response structs, and top-level async functions — so the
// two mobile-money integrations stay recognizably parallel for anyone
// reading both.
//
// MTN MoMo's actual API shape differs from M-Pesa's in a few concrete
// ways this client follows: it's Collection/Disbursement-product-scoped
// (separate OAuth tokens per product), every request needs an
// externally-generated `X-Reference-Id` UUID (M-Pesa generates its own
// CheckoutRequestID instead), and status is polled by that reference ID
// rather than pushed via a callback-only model (though MoMo also
// supports callback URLs — this first slice uses polling, since it needs
// no publicly reachable callback endpoint to work end-to-end).

use serde::{Deserialize, Serialize};
use uuid::Uuid;
use std::time::Duration;
use crate::resilience::{resilient_client, CircuitBreaker};

// One breaker across all MoMo call sites (both Collection and Disbursement products hit the
// same MTN upstream) - see resilience.rs's doc comment and payments.rs's identical pattern for
// the gap this closes: no outbound call here had any timeout beyond the OAuth token fetch, and
// no circuit breaker existed anywhere in the workspace.
static MOMO_BREAKER: CircuitBreaker = CircuitBreaker::new(5, Duration::from_secs(60));

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RequestToPayRequest {
    pub phone_number:  String,
    pub amount:        f64,
    pub currency:      String, // e.g. "EUR" in sandbox, "UGX"/"GHS"/"XAF" etc. in production per country
    pub external_id:   String,
    pub payer_message: String,
    pub payee_note:    String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RequestToPayResponse {
    pub success:      bool,
    pub reference_id: String,
    pub raw:          serde_json::Value,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TransferRequest {
    pub phone_number: String,
    pub amount:       f64,
    pub currency:     String,
    pub external_id:  String,
    pub payee_note:   String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TransferResponse {
    pub success:      bool,
    pub reference_id: String,
    pub raw:          serde_json::Value,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MomoStatus {
    pub status:                 String, // PENDING|SUCCESSFUL|FAILED
    pub financial_transaction_id: Option<String>,
    pub reason:                  Option<String>,
    pub raw:                     serde_json::Value,
}

struct MomoClient {
    subscription_key_collection:   String,
    subscription_key_disbursement: String,
    api_user:                       String,
    api_key:                        String,
    target_environment:             String, // sandbox|production
    base_url:                       String,
}

impl MomoClient {
    fn from_env() -> Self {
        let subscription_key_collection   = std::env::var("MOMO_SUBSCRIPTION_KEY_COLLECTION").unwrap_or_default();
        let subscription_key_disbursement = std::env::var("MOMO_SUBSCRIPTION_KEY_DISBURSEMENT").unwrap_or_default();
        let api_user           = std::env::var("MOMO_API_USER").unwrap_or_default();
        let api_key            = std::env::var("MOMO_API_KEY").unwrap_or_default();
        let target_environment = std::env::var("MOMO_TARGET_ENVIRONMENT").unwrap_or_else(|_| "sandbox".to_string());
        let base_url = std::env::var("MOMO_BASE_URL")
            .unwrap_or_else(|_| "https://sandbox.momodeveloper.mtn.com".to_string());

        MomoClient {
            subscription_key_collection,
            subscription_key_disbursement,
            api_user,
            api_key,
            target_environment,
            base_url,
        }
    }

    /// MoMo scopes OAuth tokens per product (Collection vs Disbursement),
    /// unlike M-Pesa's single Daraja token — `product` must be
    /// "collection" or "disbursement".
    async fn get_access_token(&self, product: &str) -> Result<String, String> {
        use base64::{Engine as _, engine::general_purpose::STANDARD};
        let subscription_key = match product {
            "collection" => &self.subscription_key_collection,
            "disbursement" => &self.subscription_key_disbursement,
            other => return Err(format!("Unknown MoMo product '{}'", other)),
        };

        let raw_creds = format!("{}:{}", self.api_user, self.api_key);
        let credentials = STANDARD.encode(raw_creds.as_bytes());

        if MOMO_BREAKER.is_open() {
            return Err("MTN MoMo is currently marked unavailable (circuit open after repeated failures) - not attempting this request.".to_string());
        }

        let client = resilient_client()?;

        let url = format!("{}/{}/token/", self.base_url, product);
        let resp = match client.post(&url)
            .header("Authorization", format!("Basic {}", credentials))
            .header("Ocp-Apim-Subscription-Key", subscription_key)
            .send()
            .await
        {
            Ok(r) => { MOMO_BREAKER.record_success(); r }
            Err(e) => { MOMO_BREAKER.record_failure(); return Err(format!("MoMo token request failed: {}", e)); }
        };

        if !resp.status().is_success() {
            return Err(format!("MoMo token request rejected: {}", resp.status()));
        }

        let body: serde_json::Value = resp.json().await
            .map_err(|e| format!("MoMo token parsing failed: {}", e))?;

        body.get("access_token")
            .and_then(|t| t.as_str())
            .map(|s| s.to_string())
            .ok_or_else(|| "MoMo access_token missing in response".to_string())
    }

    fn normalize_phone(&self, phone: &str) -> String {
        // MoMo's partyId (MSISDN) format wants digits only, no leading
        // '+' and no leading '0' — mirrors payments.rs's own
        // Kenya-specific normalize but without a hardcoded country
        // prefix, since MoMo spans many countries; the caller is
        // responsible for passing an already-country-coded number
        // (e.g. "2567xxxxxxxx" for Uganda) since this client has no
        // single home country the way M-Pesa does.
        phone.trim_start_matches('+').to_string()
    }
}

pub async fn execute_request_to_pay(req: RequestToPayRequest) -> Result<RequestToPayResponse, String> {
    let client_info = MomoClient::from_env();
    let token = client_info.get_access_token("collection").await?;
    let reference_id = Uuid::new_v4().to_string();
    let phone = client_info.normalize_phone(&req.phone_number);

    let payload = serde_json::json!({
        "amount":       format!("{:.2}", req.amount),
        "currency":     req.currency,
        "externalId":   req.external_id,
        "payer": {
            "partyIdType": "MSISDN",
            "partyId":     phone,
        },
        "payerMessage": req.payer_message,
        "payeeNote":    req.payee_note,
    });

    if MOMO_BREAKER.is_open() {
        return Err("MTN MoMo is currently marked unavailable (circuit open after repeated failures) - not attempting this request.".to_string());
    }

    let client = resilient_client()?;
    let url = format!("{}/collection/v1_0/requesttopay", client_info.base_url);
    let resp = match client.post(&url)
        .header("Authorization", format!("Bearer {}", token))
        .header("X-Reference-Id", &reference_id)
        .header("X-Target-Environment", &client_info.target_environment)
        .header("Ocp-Apim-Subscription-Key", &client_info.subscription_key_collection)
        .header("Content-Type", "application/json")
        .json(&payload)
        .send()
        .await
    {
        Ok(r) => { MOMO_BREAKER.record_success(); r }
        Err(e) => { MOMO_BREAKER.record_failure(); return Err(format!("MoMo request-to-pay failed: {}", e)); }
    };

    // A successful request-to-pay call returns 202 Accepted with an empty
    // body — the actual outcome is only known via the status-check
    // endpoint (unlike M-Pesa's STK push, which returns a ResponseCode
    // inline). Treat any 2xx as "accepted for processing", not "paid".
    let success = resp.status().is_success();
    let raw = serde_json::json!({ "http_status": resp.status().as_u16() });

    Ok(RequestToPayResponse { success, reference_id, raw })
}

pub async fn check_request_to_pay_status(reference_id: &str) -> Result<MomoStatus, String> {
    let client_info = MomoClient::from_env();
    let token = client_info.get_access_token("collection").await?;

    if MOMO_BREAKER.is_open() {
        return Err("MTN MoMo is currently marked unavailable (circuit open after repeated failures) - not attempting this request.".to_string());
    }

    let client = resilient_client()?;
    let url = format!("{}/collection/v1_0/requesttopay/{}", client_info.base_url, reference_id);
    let resp = match client.get(&url)
        .header("Authorization", format!("Bearer {}", token))
        .header("X-Target-Environment", &client_info.target_environment)
        .header("Ocp-Apim-Subscription-Key", &client_info.subscription_key_collection)
        .send()
        .await
    {
        Ok(r) => { MOMO_BREAKER.record_success(); r }
        Err(e) => { MOMO_BREAKER.record_failure(); return Err(format!("MoMo status check failed: {}", e)); }
    };

    let data: serde_json::Value = resp.json().await
        .map_err(|e| format!("MoMo status response parsing failed: {}", e))?;

    Ok(MomoStatus {
        status: data.get("status").and_then(|v| v.as_str()).unwrap_or("UNKNOWN").to_string(),
        financial_transaction_id: data.get("financialTransactionId").and_then(|v| v.as_str()).map(|s| s.to_string()),
        reason: data.get("reason").and_then(|v| v.as_str()).map(|s| s.to_string()),
        raw: data,
    })
}

pub async fn execute_transfer(req: TransferRequest) -> Result<TransferResponse, String> {
    let client_info = MomoClient::from_env();
    let token = client_info.get_access_token("disbursement").await?;
    let reference_id = Uuid::new_v4().to_string();
    let phone = client_info.normalize_phone(&req.phone_number);

    let payload = serde_json::json!({
        "amount":     format!("{:.2}", req.amount),
        "currency":   req.currency,
        "externalId": req.external_id,
        "payee": {
            "partyIdType": "MSISDN",
            "partyId":     phone,
        },
        "payeeNote":  req.payee_note,
    });

    if MOMO_BREAKER.is_open() {
        return Err("MTN MoMo is currently marked unavailable (circuit open after repeated failures) - not attempting this request.".to_string());
    }

    let client = resilient_client()?;
    let url = format!("{}/disbursement/v1_0/transfer", client_info.base_url);
    let resp = match client.post(&url)
        .header("Authorization", format!("Bearer {}", token))
        .header("X-Reference-Id", &reference_id)
        .header("X-Target-Environment", &client_info.target_environment)
        .header("Ocp-Apim-Subscription-Key", &client_info.subscription_key_disbursement)
        .header("Content-Type", "application/json")
        .json(&payload)
        .send()
        .await
    {
        Ok(r) => { MOMO_BREAKER.record_success(); r }
        Err(e) => { MOMO_BREAKER.record_failure(); return Err(format!("MoMo transfer failed: {}", e)); }
    };

    let success = resp.status().is_success();
    let raw = serde_json::json!({ "http_status": resp.status().as_u16() });

    Ok(TransferResponse { success, reference_id, raw })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalize_phone_strips_leading_plus_only() {
        let client = MomoClient::from_env();
        assert_eq!(client.normalize_phone("+256772123456"), "256772123456");
        assert_eq!(client.normalize_phone("256772123456"), "256772123456");
    }
}
