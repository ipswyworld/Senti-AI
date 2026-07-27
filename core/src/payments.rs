// core/src/payments.rs
// Safaricom M-Pesa Daraja client in Rust

use serde::{Deserialize, Serialize};
use base64::{Engine as _, engine::general_purpose::STANDARD};
use std::time::Duration;
use senti_chronos::Chronos;
use crate::resilience::{resilient_client, CircuitBreaker};

// One breaker shared across stk_push/b2c/status - all three hit the same upstream (Safaricom
// Daraja), so a sustained outage affects all three similarly. 5 consecutive failures opens it
// for 60s, short-circuiting further calls instead of hitting a known-down provider on every
// incoming request.
static MPESA_BREAKER: CircuitBreaker = CircuitBreaker::new(5, Duration::from_secs(60));

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct STKPushRequest {
    pub phone_number:   String,
    pub amount:         i64,
    pub account_ref:    String,
    pub description:    String,
    pub callback_url:   Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct B2CRequest {
    pub phone_number:   String,
    pub amount:         i64,
    pub occasion:       String,
    pub remarks:        String,
    pub initiator_name: Option<String>,
    pub security_cred:  Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StatusRequest {
    pub transaction_id: String,
    pub identifier_type: Option<i32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct STKPushResponse {
    pub success:       bool,
    pub checkout_id:   Option<String>,
    pub merchant_id:   Option<String>,
    pub response_desc: Option<String>,
    pub customer_msg:  Option<String>,
    pub raw:           serde_json::Value,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct B2CResponse {
    pub success:         bool,
    pub conversation_id: Option<String>,
    pub originator_id:   Option<String>,
    pub raw:             serde_json::Value,
}

struct MpesaClient {
    consumer_key:    String,
    consumer_secret: String,
    shortcode:       String,
    passkey:         String,
    callback_url:    String,
    env:             String,
    base_url:        String,
}

impl MpesaClient {
    fn from_env() -> Self {
        let consumer_key    = std::env::var("MPESA_CONSUMER_KEY").unwrap_or_default();
        let consumer_secret = std::env::var("MPESA_CONSUMER_SECRET").unwrap_or_default();
        let shortcode       = std::env::var("MPESA_SHORTCODE").unwrap_or_else(|_| "174379".to_string());
        let passkey         = std::env::var("MPESA_PASSKEY").unwrap_or_default();
        let callback_url    = std::env::var("MPESA_CALLBACK_URL").unwrap_or_else(|_| "http://localhost:8000/mpesa/callback".to_string());
        let env             = std::env::var("MPESA_ENV").unwrap_or_else(|_| "sandbox".to_string());

        let base_url = if env == "production" {
            "https://api.safaricom.co.ke".to_string()
        } else {
            "https://sandbox.safaricom.co.ke".to_string()
        };

        MpesaClient {
            consumer_key,
            consumer_secret,
            shortcode,
            passkey,
            callback_url,
            env,
            base_url,
        }
    }

    async fn get_access_token(&self) -> Result<String, String> {
        let raw_creds = format!("{}:{}", self.consumer_key, self.consumer_secret);
        let credentials = STANDARD.encode(raw_creds.as_bytes());

        if MPESA_BREAKER.is_open() {
            return Err("M-Pesa Daraja is currently marked unavailable (circuit open after repeated failures) - not attempting this request.".to_string());
        }

        let client = resilient_client()?;

        let url = format!("{}/oauth/v1/generate?grant_type=client_credentials", self.base_url);
        let resp = match client.get(&url)
            .header("Authorization", format!("Basic {}", credentials))
            .send()
            .await
        {
            Ok(r) => { MPESA_BREAKER.record_success(); r }
            Err(e) => { MPESA_BREAKER.record_failure(); return Err(format!("Token request failed: {}", e)); }
        };

        if !resp.status().is_success() {
            return Err(format!("Token request rejected: {}", resp.status()));
        }

        let body: serde_json::Value = resp.json()
            .await
            .map_err(|e| format!("Token parsing failed: {}", e))?;

        body.get("access_token")
            .and_then(|t| t.as_str())
            .map(|s| s.to_string())
            .ok_or_else(|| "Token missing in response".to_string())
    }

    fn get_password_and_timestamp(&self) -> (String, String) {
        let ts = Chronos.convert_timezone(Chronos.utc_now(), "Africa/Nairobi")
            .map(|dt| dt.format("%Y%m%d%H%M%S").to_string())
            .unwrap_or_else(|_| Chronos.utc_now().format("%Y%m%d%H%M%S").to_string());
        let combined = format!("{}{}{}", self.shortcode, self.passkey, ts);
        let pw = STANDARD.encode(combined.as_bytes());
        (pw, ts)
    }
}

pub async fn execute_stk_push(req: STKPushRequest) -> Result<STKPushResponse, String> {
    let client_info = MpesaClient::from_env();
    let token = client_info.get_access_token().await?;
    let (password, ts) = client_info.get_password_and_timestamp();

    // Normalize phone number
    let mut phone = req.phone_number.replace("+", "");
    if phone.starts_with('0') {
        phone = format!("254{}", &phone[1..]);
    }

    let payload = serde_json::json!({
        "BusinessShortCode": client_info.shortcode,
        "Password":          password,
        "Timestamp":         ts,
        "TransactionType":   "CustomerPayBillOnline",
        "Amount":            req.amount,
        "PartyA":            phone,
        "PartyB":            client_info.shortcode,
        "PhoneNumber":       phone,
        "CallBackURL":       req.callback_url.unwrap_or(client_info.callback_url),
        "AccountReference":  req.account_ref.chars().take(12).collect::<String>(),
        "TransactionDesc":   req.description.chars().take(20).collect::<String>(),
    });

    if MPESA_BREAKER.is_open() {
        return Err("M-Pesa Daraja is currently marked unavailable (circuit open after repeated failures) - not attempting this request.".to_string());
    }

    let client = resilient_client()?;
    let url = format!("{}/mpesa/stkpush/v1/processrequest", client_info.base_url);
    let resp = match client.post(&url)
        .header("Authorization", format!("Bearer {}", token))
        .header("Content-Type", "application/json")
        .json(&payload)
        .send()
        .await
    {
        Ok(r) => { MPESA_BREAKER.record_success(); r }
        Err(e) => { MPESA_BREAKER.record_failure(); return Err(format!("STK push request failed: {}", e)); }
    };

    let data: serde_json::Value = resp.json()
        .await
        .map_err(|e| format!("STK response parsing failed: {}", e))?;

    let response_code = data.get("ResponseCode").and_then(|v| v.as_str()).unwrap_or("");
    let checkout_id = data.get("CheckoutRequestID").and_then(|v| v.as_str()).map(|s| s.to_string());
    let merchant_id = data.get("MerchantRequestID").and_then(|v| v.as_str()).map(|s| s.to_string());
    let response_desc = data.get("ResponseDescription").and_then(|v| v.as_str()).map(|s| s.to_string());
    let customer_msg = data.get("CustomerMessage").and_then(|v| v.as_str()).map(|s| s.to_string());

    Ok(STKPushResponse {
        success: response_code == "0",
        checkout_id,
        merchant_id,
        response_desc,
        customer_msg,
        raw: data,
    })
}

pub async fn execute_b2c(req: B2CRequest) -> Result<B2CResponse, String> {
    let client_info = MpesaClient::from_env();
    let token = client_info.get_access_token().await?;

    let mut phone = req.phone_number.replace("+", "");
    if phone.starts_with('0') {
        phone = format!("254{}", &phone[1..]);
    }

    let payload = serde_json::json!({
        "InitiatorName":      req.initiator_name.unwrap_or_else(|| "SentiAPI".to_string()),
        "SecurityCredential": req.security_cred.unwrap_or_default(),
        "CommandID":          "BusinessPayment",
        "Amount":             req.amount,
        "PartyA":             client_info.shortcode,
        "PartyB":             phone,
        "Remarks":            req.remarks.chars().take(100).collect::<String>(),
        "QueueTimeOutURL":    format!("{}/timeout", client_info.callback_url),
        "ResultURL":          format!("{}/b2c", client_info.callback_url),
        "Occasion":           req.occasion.chars().take(100).collect::<String>(),
    });

    if MPESA_BREAKER.is_open() {
        return Err("M-Pesa Daraja is currently marked unavailable (circuit open after repeated failures) - not attempting this request.".to_string());
    }

    let client = resilient_client()?;
    let url = format!("{}/mpesa/b2c/v1/paymentrequest", client_info.base_url);
    let resp = match client.post(&url)
        .header("Authorization", format!("Bearer {}", token))
        .header("Content-Type", "application/json")
        .json(&payload)
        .send()
        .await
    {
        Ok(r) => { MPESA_BREAKER.record_success(); r }
        Err(e) => { MPESA_BREAKER.record_failure(); return Err(format!("B2C payout request failed: {}", e)); }
    };

    let data: serde_json::Value = resp.json()
        .await
        .map_err(|e| format!("B2C response parsing failed: {}", e))?;

    let response_code = data.get("ResponseCode").and_then(|v| v.as_str()).unwrap_or("");
    let conversation_id = data.get("ConversationID").and_then(|v| v.as_str()).map(|s| s.to_string());
    let originator_id = data.get("OriginatorConversationID").and_then(|v| v.as_str()).map(|s| s.to_string());

    Ok(B2CResponse {
        success: response_code == "0",
        conversation_id,
        originator_id,
        raw: data,
    })
}

pub async fn execute_status(req: StatusRequest) -> Result<serde_json::Value, String> {
    let client_info = MpesaClient::from_env();
    let token = client_info.get_access_token().await?;

    let payload = serde_json::json!({
        "Initiator":              "SentiAPI",
        "SecurityCredential":     "",
        "CommandID":              "TransactionStatusQuery",
        "TransactionID":          req.transaction_id,
        "PartyA":                 client_info.shortcode,
        "IdentifierType":         req.identifier_type.unwrap_or(4),
        "ResultURL":              format!("{}/status", client_info.callback_url),
        "QueueTimeOutURL":        format!("{}/timeout", client_info.callback_url),
        "Remarks":                "Status check",
        "Occasion":               "",
    });

    if MPESA_BREAKER.is_open() {
        return Err("M-Pesa Daraja is currently marked unavailable (circuit open after repeated failures) - not attempting this request.".to_string());
    }

    let client = resilient_client()?;
    let url = format!("{}/mpesa/transactionstatus/v1/query", client_info.base_url);
    let resp = match client.post(&url)
        .header("Authorization", format!("Bearer {}", token))
        .header("Content-Type", "application/json")
        .json(&payload)
        .send()
        .await
    {
        Ok(r) => { MPESA_BREAKER.record_success(); r }
        Err(e) => { MPESA_BREAKER.record_failure(); return Err(format!("Status check request failed: {}", e)); }
    };

    let data: serde_json::Value = resp.json()
        .await
        .map_err(|e| format!("Status response parsing failed: {}", e))?;

    Ok(data)
}
