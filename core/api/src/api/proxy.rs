// backend/src/api/proxy.rs
// All routes called by the SDKs but missing from routes.rs
// These are proxy handlers - they forward to the correct Python microservice

use axum::{
    extract::{Path, Query},
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    Json,
};
use reqwest::Client;
use serde_json::Value;
use std::collections::HashMap;
use std::sync::LazyLock;

// Audit A-34 (Part M4): these were compiled-in Docker hostnames, so a
// natively-run gateway could not reach a locally-run downstream service.
// Each is now overridable by an env var of the same name; the default is the
// previous hostname, so container deployments behave exactly as before.
fn downstream_url(var: &str, default: &str) -> String {
    std::env::var(var)
        .ok()
        .map(|v| v.trim().trim_end_matches('/').to_string())
        .filter(|v| !v.is_empty())
        .unwrap_or_else(|| default.to_string())
}

static FEE_ENGINE_URL: LazyLock<String> = LazyLock::new(|| downstream_url("FEE_ENGINE_URL", "http://fee_engine:8300"));
static CURRENCY_URL: LazyLock<String> = LazyLock::new(|| downstream_url("CURRENCY_URL", "http://currency_worker:8311"));
static MPESA_URL: LazyLock<String> = LazyLock::new(|| downstream_url("MPESA_URL", "http://mpesa_worker:8312"));
static SUBSCRIPTIONS_URL: LazyLock<String> = LazyLock::new(|| downstream_url("SUBSCRIPTIONS_URL", "http://subscriptions_worker:8313"));
static MARKETS_URL: LazyLock<String> = LazyLock::new(|| downstream_url("MARKETS_URL", "http://markets_worker:8315"));
static BUSINESS_ENGINE_URL: LazyLock<String> = LazyLock::new(|| downstream_url("BUSINESS_ENGINE_URL", "http://business_engine:8320"));

/// A-60: the business engine trusts the `tenant_id` in the body. Pin it to the verified caller's workspace (staff are
/// forwarded as sent; tenant-less callers have no business workspace).
fn pin_business_tenant(ctx: &crate::middleware::rls_context::RlsContext, mut body: Value) -> Result<Value, Response> {
    if ctx.role == "staff" {
        return Ok(body);
    }
    if ctx.tenant_id.is_empty() || ctx.tenant_id == "personal" {
        return Err((StatusCode::FORBIDDEN, Json(serde_json::json!({
            "error": "forbidden", "message": "Business features need a business or institutional workspace"})))
            .into_response());
    }
    match body.as_object_mut() {
        Some(obj) => { obj.insert("tenant_id".to_string(), Value::String(ctx.tenant_id.clone())); Ok(body) }
        None => Err((StatusCode::BAD_REQUEST, Json(serde_json::json!({
            "error": "validation", "message": "request body must be a JSON object"}))).into_response()),
    }
}

/// Generic proxy: forward JSON body to a downstream service.
async fn proxy_post(
    downstream_url: &str,
    path:           &str,
    body:           Value,
    headers:        &HeaderMap,
) -> Response {
    let client = Client::new();
    let url    = format!("{}{}", downstream_url, path);

    let mut req = client.post(&url).json(&body);

    // Forward auth headers if present
    if let Some(auth) = headers.get("Authorization") {
        req = req.header("Authorization", auth);
    }
    if let Some(tid) = headers.get("X-Tenant-Id") {
        req = req.header("X-Tenant-Id", tid);
    }

    match req.send().await {
        Ok(resp) => {
            let status = StatusCode::from_u16(resp.status().as_u16())
                .unwrap_or(StatusCode::INTERNAL_SERVER_ERROR);
            let body: Value = resp.json().await.unwrap_or(Value::Null);
            (status, Json(body)).into_response()
        }
        Err(e) => {
            tracing::error!("Proxy error -> {}: {:?}", url, e);
            (
                StatusCode::BAD_GATEWAY,
                Json(serde_json::json!({"error":"downstream_unavailable","service":downstream_url})),
            ).into_response()
        }
    }
}

async fn proxy_get(
    downstream_url: &str,
    path:           &str,
    query:          &HashMap<String, String>,
    headers:        &HeaderMap,
) -> Response {
    let client = Client::new();
    let url    = format!("{}{}", downstream_url, path);
    let mut req = client.get(&url).query(query);

    if let Some(auth) = headers.get("Authorization") {
        req = req.header("Authorization", auth);
    }

    match req.send().await {
        Ok(resp) => {
            let status = StatusCode::from_u16(resp.status().as_u16())
                .unwrap_or(StatusCode::INTERNAL_SERVER_ERROR);
            let body: Value = resp.json().await.unwrap_or(Value::Null);
            (status, Json(body)).into_response()
        }
        Err(e) => {
            tracing::error!("Proxy GET error -> {}: {:?}", url, e);
            (StatusCode::BAD_GATEWAY,
             Json(serde_json::json!({"error":"downstream_unavailable"}))).into_response()
        }
    }
}

// -- FEE ENGINE ROUTES -----------------------------------------
// These were in OpenAPI + SDK but missing from routes.rs

pub async fn proxy_fee_paye(
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> Response {
    proxy_post(&FEE_ENGINE_URL, "/api/v2/fee/paye", body, &headers).await
}

pub async fn proxy_fee_emi(
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> Response {
    proxy_post(&FEE_ENGINE_URL, "/api/v2/fee/emi", body, &headers).await
}

pub async fn proxy_fee_par(
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> Response {
    proxy_post(&FEE_ENGINE_URL, "/api/v2/fee/par", body, &headers).await
}

pub async fn proxy_fee_vat(
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> Response {
    proxy_post(&FEE_ENGINE_URL, "/api/v2/fee/vat", body, &headers).await
}

pub async fn proxy_fee_tot(
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> Response {
    proxy_post(&FEE_ENGINE_URL, "/api/v2/fee/tot", body, &headers).await
}

pub async fn proxy_fee_nhif(
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> Response {
    proxy_post(&FEE_ENGINE_URL, "/api/v2/fee/nhif", body, &headers).await
}

pub async fn proxy_fee_nssf(
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> Response {
    proxy_post(&FEE_ENGINE_URL, "/api/v2/fee/nssf", body, &headers).await
}

pub async fn proxy_fee_housing_levy(
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> Response {
    proxy_post(&FEE_ENGINE_URL, "/api/v2/fee/housing-levy", body, &headers).await
}

pub async fn proxy_fee_payroll(
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> Response {
    proxy_post(&FEE_ENGINE_URL, "/api/v2/fee/payroll", body, &headers).await
}

pub async fn proxy_fee_capital_adequacy(
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> Response {
    proxy_post(&BUSINESS_ENGINE_URL, "/api/v2/capital-adequacy/calculate", body, &headers).await
}

// -- CURRENCY ROUTES -------------------------------------------

pub async fn proxy_currency_convert(
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> Response {
    proxy_post(&CURRENCY_URL, "/convert", body, &headers).await
}

pub async fn proxy_currency_rates(
    headers: HeaderMap,
    Query(query): Query<HashMap<String, String>>,
) -> Response {
    proxy_get(&CURRENCY_URL, "/rates", &query, &headers).await
}

pub async fn proxy_currency_supported(
    headers: HeaderMap,
) -> Response {
    proxy_get(&CURRENCY_URL, "/currencies", &HashMap::new(), &headers).await
}

// -- MPESA / PAYMENT ROUTES -----------------------------------

pub async fn proxy_mpesa_stk_push(
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> Response {
    proxy_post(&MPESA_URL, "/api/v2/mpesa/stk-push", body, &headers).await
}

pub async fn proxy_mpesa_b2c(
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> Response {
    proxy_post(&MPESA_URL, "/api/v2/mpesa/b2c", body, &headers).await
}

pub async fn proxy_mpesa_status(
    Path(checkout_id): Path<String>,
    headers:           HeaderMap,
) -> Response {
    proxy_get(
        &MPESA_URL,
        &format!("/api/v2/mpesa/status/{}", checkout_id),
        &HashMap::new(),
        &headers,
    ).await
}

// -- MARKETS ROUTES --------------------------------------------

pub async fn proxy_markets_prices(
    Path(symbol):    Path<String>,
    Query(query):    Query<HashMap<String, String>>,
    headers:         HeaderMap,
) -> Response {
    proxy_get(
        &MARKETS_URL,
        &format!("/prices/{}", symbol),
        &query, &headers,
    ).await
}

pub async fn proxy_markets_technical(
    Path(symbol):    Path<String>,
    Query(query):    Query<HashMap<String, String>>,
    headers:         HeaderMap,
) -> Response {
    proxy_get(
        &MARKETS_URL,
        &format!("/analysis/technical/{}", symbol),
        &query, &headers,
    ).await
}

pub async fn proxy_markets_news(
    Query(query): Query<HashMap<String, String>>,
    headers:      HeaderMap,
) -> Response {
    proxy_get(&MARKETS_URL, "/intelligence/news", &query, &headers).await
}

pub async fn proxy_markets_backtest(
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> Response {
    proxy_post(&MARKETS_URL, "/strategy/backtest", body, &headers).await
}

pub async fn proxy_markets_screener(
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> Response {
    proxy_post(&MARKETS_URL, "/screener/scan", body, &headers).await
}

pub async fn proxy_markets_trade_plan(
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> Response {
    proxy_post(&MARKETS_URL, "/tradeplanner/generate", body, &headers).await
}

pub async fn proxy_markets_ai_analyze(
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> Response {
    proxy_post(&MARKETS_URL, "/ai/analyze", body, &headers).await
}

// -- BUSINESS ENGINE ROUTES ------------------------------------

pub async fn proxy_business_pos_sale(
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> Response {
    proxy_post(&BUSINESS_ENGINE_URL, "/api/v2/pos/sale", body, &headers).await
}

pub async fn proxy_business_payroll(
    axum::Extension(ctx): axum::Extension<crate::middleware::rls_context::RlsContext>,
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> Response {
    match pin_business_tenant(&ctx, body) {
        Ok(body) => proxy_post(&BUSINESS_ENGINE_URL, "/api/v2/payroll/run", body, &headers).await,
        Err(resp) => resp,
    }
}

pub async fn proxy_business_gl_trial_balance(
    Query(query): Query<HashMap<String, String>>,
    headers:      HeaderMap,
) -> Response {
    proxy_get(&BUSINESS_ENGINE_URL, "/api/v2/gl/trial-balance", &query, &headers).await
}

pub async fn proxy_business_expense_claims(
    axum::Extension(ctx): axum::Extension<crate::middleware::rls_context::RlsContext>,
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> Response {
    match pin_business_tenant(&ctx, body) {
        Ok(body) => proxy_post(&BUSINESS_ENGINE_URL, "/api/v2/expense-claims", body, &headers).await,
        Err(resp) => resp,
    }
}

pub async fn proxy_business_payment_links(
    axum::Extension(ctx): axum::Extension<crate::middleware::rls_context::RlsContext>,
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> Response {
    match pin_business_tenant(&ctx, body) {
        Ok(body) => proxy_post(&BUSINESS_ENGINE_URL, "/api/v2/payment-links", body, &headers).await,
        Err(resp) => resp,
    }
}
