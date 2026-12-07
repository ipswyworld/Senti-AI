// backend/src/api/handlers/markets.rs
// Senti Markets v3 reverse proxy handlers

use axum::{
    extract::{Path, Request, State},
    http::{StatusCode, HeaderMap, Method},
    response::{IntoResponse, Response},
    body::Body,
};
use reqwest::Client;
use crate::error::AppError;
use crate::AppState;

async fn forward_request(
    method: Method,
    url: &str,
    headers: HeaderMap,
    body_bytes: axum::body::Bytes,
) -> Result<impl IntoResponse, AppError> {
    // Proxies to the internal Python markets engine (port 8315) — needs a bound timeout so a
    // stuck downstream worker can't hang the caller's request thread indefinitely.
    let client = Client::builder()
        .timeout(std::time::Duration::from_secs(15))
        .build()
        .map_err(|e| AppError::Internal(format!("failed to build markets proxy HTTP client: {}", e)))?;

    // Build request
    let mut req_builder = client.request(method, url);
    
    // Copy headers (excluding Host, content-length, etc.)
    for (key, val) in headers.iter() {
        if key != "host" && key != "content-length" {
            req_builder = req_builder.header(key.as_str(), val.as_bytes());
        }
    }
    
    // Send body
    if !body_bytes.is_empty() {
        req_builder = req_builder.body(body_bytes);
    }
    
    let resp = req_builder.send().await
        .map_err(|e| AppError::Internal(e.to_string()))?;
        
    let status = StatusCode::from_u16(resp.status().as_u16())
        .unwrap_or(StatusCode::INTERNAL_SERVER_ERROR);
        
    let mut resp_headers = HeaderMap::new();
    for (key, val) in resp.headers().iter() {
        resp_headers.insert(key.clone(), val.clone());
    }
    
    let bytes = resp.bytes().await
        .map_err(|e| AppError::Internal(e.to_string()))?;
        
    Ok((status, resp_headers, bytes))
}

async fn proxy_to(url: &str, req: Request) -> Result<impl IntoResponse, AppError> {
    let base = std::env::var("MARKETS_ENGINE_URL").unwrap_or_else(|_| "http://localhost:8315".to_string());
    let url = url.replace("http://localhost:8315", &base);

    // Every client header used to be copied downstream, including any x-tenant-id / x-senti-user-id the client chose.
    // The caller now comes from the verified RlsContext (market data is not tenant-scoped; this is attribution).
    let ctx = req.extensions().get::<crate::middleware::rls_context::RlsContext>().cloned()
        .ok_or_else(|| AppError::Auth("missing request context".to_string()))?;
    let method = req.method().clone();
    let mut headers = req.headers().clone();
    crate::api::handlers::business::bind_caller(&mut headers, &ctx);
    let body_bytes = axum::body::to_bytes(req.into_body(), 50 * 1024 * 1024).await
        .map_err(|e| AppError::Validation(e.to_string()))?;

    forward_request(method, &url, headers, body_bytes).await
}

// ── INSTRUMENTS ──────────────────────────────────────────────

pub async fn proxy_instrument_search(req: Request) -> Result<impl IntoResponse, AppError> {
    let query = req.uri().query().map(|q| format!("?{}", q)).unwrap_or_default();
    let url = format!("http://localhost:8315/instruments/search{}", query);
    proxy_to(&url, req).await
}

pub async fn proxy_instrument_detail(
    Path(symbol): Path<String>,
    req: Request,
) -> Result<impl IntoResponse, AppError> {
    let query = req.uri().query().map(|q| format!("?{}", q)).unwrap_or_default();
    let url = format!("http://localhost:8315/instruments/{}{}", symbol, query);
    proxy_to(&url, req).await
}

// ── PRICES ───────────────────────────────────────────────────

// Track A4 real gap closed: this proxy previously hit the Python markets
// engine on every call, even for the same symbol requested repeatedly a
// few seconds apart by many concurrent chat/dashboard users. Now wraps
// the same short-TTL cache-aside pattern already proven in
// admin.rs's get_dashboard/get_system_health (check cache -> on miss,
// proxy through -> cache the JSON body on a successful response).
// Deliberately scoped to plain "latest quote" lookups (no query string) -
// a query string usually means a historical/range request, which isn't
// safe to cache under one flat per-symbol key.
pub async fn proxy_prices(
    Path(symbol): Path<String>,
    State(state): State<AppState>,
    req: Request,
) -> Result<impl IntoResponse, AppError> {
    let query = req.uri().query().map(|q| format!("?{}", q)).unwrap_or_default();
    let cache_key = crate::cache::redis_cache::market_quote_key(&symbol);

    if query.is_empty() {
        if let Some(cached) = state.cache.get::<serde_json::Value>(&cache_key).await {
            return Ok((StatusCode::OK, axum::Json(cached)).into_response());
        }
    }

    let url = format!("http://localhost:8315/prices/{}{}", symbol, query);
    let resp: Response = proxy_to(&url, req).await?.into_response();

    if query.is_empty() && resp.status() == StatusCode::OK {
        let (parts, body) = resp.into_parts();
        let bytes = axum::body::to_bytes(body, 10 * 1024 * 1024)
            .await
            .map_err(|e| AppError::Internal(e.to_string()))?;
        if let Ok(value) = serde_json::from_slice::<serde_json::Value>(&bytes) {
            state.cache.set(&cache_key, &value, crate::cache::redis_cache::MARKET_QUOTE_TTL).await;
        }
        return Ok(Response::from_parts(parts, Body::from(bytes)).into_response());
    }

    Ok(resp)
}

pub async fn proxy_multi_latest(req: Request) -> Result<impl IntoResponse, AppError> {
    proxy_to("http://localhost:8315/prices/multi-latest", req).await
}

// ── TECHNICAL ANALYSIS ────────────────────────────────────────

pub async fn proxy_technical(
    Path(symbol): Path<String>,
    req: Request,
) -> Result<impl IntoResponse, AppError> {
    let query = req.uri().query().map(|q| format!("?{}", q)).unwrap_or_default();
    let url = format!("http://localhost:8315/analysis/technical/{}{}", symbol, query);
    proxy_to(&url, req).await
}

pub async fn proxy_regime(
    Path(symbol): Path<String>,
    req: Request,
) -> Result<impl IntoResponse, AppError> {
    let query = req.uri().query().map(|q| format!("?{}", q)).unwrap_or_default();
    let url = format!("http://localhost:8315/analysis/regime/{}{}", symbol, query);
    proxy_to(&url, req).await
}

// ── STRATEGY ─────────────────────────────────────────────────

pub async fn proxy_backtest(req: Request) -> Result<impl IntoResponse, AppError> {
    proxy_to("http://localhost:8315/strategy/backtest", req).await
}

pub async fn proxy_strategy_generate(req: Request) -> Result<impl IntoResponse, AppError> {
    proxy_to("http://localhost:8315/strategy/generate", req).await
}

// ── INTELLIGENCE ──────────────────────────────────────────────

pub async fn proxy_news(req: Request) -> Result<impl IntoResponse, AppError> {
    let query = req.uri().query().map(|q| format!("?{}", q)).unwrap_or_default();
    let url = format!("http://localhost:8315/intelligence/news{}", query);
    proxy_to(&url, req).await
}

pub async fn proxy_macro(req: Request) -> Result<impl IntoResponse, AppError> {
    let query = req.uri().query().map(|q| format!("?{}", q)).unwrap_or_default();
    let url = format!("http://localhost:8315/intelligence/macro{}", query);
    proxy_to(&url, req).await
}

pub async fn proxy_fundamentals(
    Path(symbol): Path<String>,
    req: Request,
) -> Result<impl IntoResponse, AppError> {
    let url = format!("http://localhost:8315/intelligence/fundamentals/{}", symbol);
    proxy_to(&url, req).await
}

// ── CALENDAR ──────────────────────────────────────────────────

pub async fn proxy_earnings_cal(req: Request) -> Result<impl IntoResponse, AppError> {
    let query = req.uri().query().map(|q| format!("?{}", q)).unwrap_or_default();
    let url = format!("http://localhost:8315/calendar/earnings{}", query);
    proxy_to(&url, req).await
}

pub async fn proxy_economic_cal(req: Request) -> Result<impl IntoResponse, AppError> {
    let url = "http://localhost:8315/calendar/economic";
    proxy_to(url, req).await
}

// ── SCREENER ──────────────────────────────────────────────────

pub async fn proxy_screener(req: Request) -> Result<impl IntoResponse, AppError> {
    proxy_to("http://localhost:8315/screener/scan", req).await
}

// ── TRADE PLAN ───────────────────────────────────────────────

pub async fn proxy_trade_plan(req: Request) -> Result<impl IntoResponse, AppError> {
    proxy_to("http://localhost:8315/tradeplanner/generate", req).await
}

// ── KNOWLEDGE BASE ────────────────────────────────────────────

pub async fn proxy_knowledge_search(req: Request) -> Result<impl IntoResponse, AppError> {
    let query = req.uri().query().map(|q| format!("?{}", q)).unwrap_or_default();
    let url = format!("http://localhost:8315/knowledge/search{}", query);
    proxy_to(&url, req).await
}

pub async fn proxy_knowledge_get(
    Path(key): Path<String>,
    req: Request,
) -> Result<impl IntoResponse, AppError> {
    let url = format!("http://localhost:8315/knowledge/{}", key);
    proxy_to(&url, req).await
}

// ── SENTI AI INTEGRATION ─────────────────────────────────────

pub async fn proxy_ai_analyze(req: Request) -> Result<impl IntoResponse, AppError> {
    proxy_to("http://localhost:8315/ai/analyze", req).await
}
