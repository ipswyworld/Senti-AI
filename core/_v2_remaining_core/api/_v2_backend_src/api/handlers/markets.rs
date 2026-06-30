// backend/src/api/handlers/markets.rs
// Senti Markets v3 reverse proxy handlers

use axum::{
    extract::{Path, Request},
    http::{StatusCode, HeaderMap, Method},
    response::IntoResponse,
};
use reqwest::Client;
use crate::error::AppError;

async fn forward_request(
    method: Method,
    url: &str,
    headers: HeaderMap,
    body_bytes: axum::body::Bytes,
) -> Result<impl IntoResponse, AppError> {
    let client = Client::new();
    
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

    let method = req.method().clone();
    let headers = req.headers().clone();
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

pub async fn proxy_prices(
    Path(symbol): Path<String>,
    req: Request,
) -> Result<impl IntoResponse, AppError> {
    let query = req.uri().query().map(|q| format!("?{}", q)).unwrap_or_default();
    let url = format!("http://localhost:8315/prices/{}{}", symbol, query);
    proxy_to(&url, req).await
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
