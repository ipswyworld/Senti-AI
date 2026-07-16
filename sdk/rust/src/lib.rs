use reqwest::Client;
use serde::{Deserialize, Serialize};
use hmac::{Hmac, Mac};
use sha2::Sha256;
use std::time::{SystemTime, UNIX_EPOCH};

pub const DEFAULT_BASE_URL: &str = "https://api.senti.ai/v2";

#[derive(Debug, thiserror::Error)]
pub enum SentiError {
    #[error("API error {status}: [{code}] {message}")]
    Api { status: u16, code: String, message: String },
    #[error("Network error: {0}")]
    Network(#[from] reqwest::Error),
    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),
    #[error("Invalid client configuration: {0}")]
    Config(String),
}

#[derive(Debug, Deserialize)]
pub struct PAYEResult {
    pub gross_salary:   f64,
    pub taxable_income: f64,
    pub paye_tax:       f64,
    pub nssf:           f64,
    pub sha:            f64,
    pub housing_levy:   f64,
    pub net_salary:     f64,
    pub effective_rate: f64,
    pub tax_band:       String,
}

#[derive(Debug, Deserialize)]
pub struct EMIResult {
    pub principal:      f64,
    pub monthly_rate:   f64,
    pub emi:            f64,
    pub total_payment:  f64,
    pub total_interest: f64,
}

#[derive(Debug, Deserialize)]
pub struct CurrencyResult {
    pub from:      String,
    pub to:        String,
    pub amount:    f64,
    pub converted: f64,
    pub rate:      f64,
    pub source:    String,
}

#[derive(Debug, Deserialize)]
pub struct PARResult {
    pub par_30:      f64,
    pub par_60:      f64,
    pub par_90:      f64,
    pub sasra_limit: f64,
    pub status:      String,
    pub remediation: String,
}

#[derive(Debug, Deserialize)]
struct ApiResponse<T> { data: T }

pub struct SentiClient {
    http:     Client,
    api_key:  String,
    base_url: String,
}

impl SentiClient {
    pub fn new(api_key: impl Into<String>) -> Result<Self, SentiError> {
        let api_key = api_key.into();
        if api_key.is_empty() {
            return Err(SentiError::Config("API key required".to_string()));
        }
        Ok(Self {
            http:     Client::builder().timeout(std::time::Duration::from_secs(30)).build()?,
            api_key,
            base_url: DEFAULT_BASE_URL.to_string(),
        })
    }

    pub fn with_base_url(mut self, url: impl Into<String>) -> Self {
        self.base_url = url.into();
        self
    }

    async fn post<T: for<'de> Deserialize<'de>>(
        &self,
        path: &str,
        body: impl Serialize,
    ) -> Result<T, SentiError> {
        let resp = self.http
            .post(format!("{}{}", self.base_url, path))
            .bearer_auth(&self.api_key)
            .header("X-Senti-SDK", "rust/2.0.0")
            .json(&body)
            .send().await?;

        if !resp.status().is_success() {
            let status = resp.status().as_u16();
            let err: serde_json::Value = resp.json().await.unwrap_or_default();
            return Err(SentiError::Api {
                status,
                code:    err["code"].as_str().unwrap_or("API_ERROR").to_string(),
                message: err["message"].as_str().unwrap_or("").to_string(),
            });
        }
        let wrapper: ApiResponse<T> = resp.json().await?;
        Ok(wrapper.data)
    }

    pub async fn paye(&self, gross_salary: f64) -> Result<PAYEResult, SentiError> {
        self.post("/financial/paye", serde_json::json!({"gross_salary": gross_salary})).await
    }

    pub async fn emi(&self, principal: f64, annual_rate: f64, months: u32) -> Result<EMIResult, SentiError> {
        self.post("/financial/emi", serde_json::json!({
            "principal": principal,
            "annual_rate": annual_rate,
            "months": months,
        })).await
    }

    pub async fn par(&self, overdue: f64, portfolio: f64) -> Result<PARResult, SentiError> {
        self.post("/financial/par", serde_json::json!({
            "overdue_amount": overdue,
            "total_portfolio": portfolio,
        })).await
    }

    pub async fn convert(&self, amount: f64, from: &str, to: &str) -> Result<CurrencyResult, SentiError> {
        self.post("/currency/convert", serde_json::json!({
            "amount": amount,
            "from_ccy": from,
            "to_ccy": to,
        })).await
    }

    pub async fn query(&self, message: &str) -> Result<serde_json::Value, SentiError> {
        self.post("/personal/process", serde_json::json!({"query": message})).await
    }

    pub fn verify_webhook(payload: &str, signature: &str, secret: &str) -> bool {
        type HmacSha256 = Hmac<Sha256>;
        let parts: std::collections::HashMap<&str, &str> = signature.split(',')
            .filter_map(|p| {
                let mut kv = p.splitn(2, '=');
                Some((kv.next()?, kv.next()?))
            })
            .collect();
        let ts  = parts.get("t").and_then(|t| t.parse::<i64>().ok()).unwrap_or(0);
        let exp = match parts.get("v1") {
            Some(s) => *s,
            None => return false,
        };
        // Fail closed (reject the signature) rather than panic if the
        // system clock is somehow before the Unix epoch — this is a
        // security verification function, so any unexpected condition
        // should resolve to "not verified", never a crash.
        let now = match SystemTime::now().duration_since(UNIX_EPOCH) {
            Ok(d) => d.as_secs() as i64,
            Err(_) => return false,
        };
        if (now - ts).abs() > 300 {
            return false;
        }
        // HMAC-SHA256 accepts a key of any length (short keys are
        // zero-padded, long keys are hashed down internally per the HMAC
        // spec), so `new_from_slice` cannot actually fail here — but
        // still fail closed rather than panic if that invariant is ever
        // violated by a future dependency change.
        let mut mac = match HmacSha256::new_from_slice(secret.as_bytes()) {
            Ok(m) => m,
            Err(_) => return false,
        };
        mac.update(format!("{}.{}", ts, payload).as_bytes());
        let computed = hex::encode(mac.finalize().into_bytes());
        use subtle::ConstantTimeEq;
        exp.as_bytes().ct_eq(computed.as_bytes()).into()
    }
}
