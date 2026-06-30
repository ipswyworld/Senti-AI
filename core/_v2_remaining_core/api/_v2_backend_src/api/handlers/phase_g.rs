// backend/src/api/handlers/phase_g.rs
// Phase G reverse proxy handlers for bank statement import and ERP engines

use axum::{
    extract::{Path, State},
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

async fn proxy_to(url: &str, req: axum::extract::Request) -> Result<impl IntoResponse, AppError> {
    let method = req.method().clone();
    let headers = req.headers().clone();
    let body_bytes = axum::body::to_bytes(req.into_body(), 50 * 1024 * 1024).await
        .map_err(|e| AppError::Validation(e.to_string()))?;
    
    forward_request(method, url, headers, body_bytes).await
}

pub async fn proxy_bank_import(req: axum::extract::Request) -> Result<impl IntoResponse, AppError> {
    let query = req.uri().query().map(|q| format!("?{}", q)).unwrap_or_default();
    let url = format!("http://localhost:8317/bank/import{}", query);
    proxy_to(&url, req).await
}

pub async fn proxy_erp_auth_url(req: axum::extract::Request) -> Result<impl IntoResponse, AppError> {
    let query = req.uri().query().map(|q| format!("?{}", q)).unwrap_or_default();
    let url = format!("http://localhost:8318/erp/auth-url{}", query);
    proxy_to(&url, req).await
}

pub async fn proxy_erp_connect(req: axum::extract::Request) -> Result<impl IntoResponse, AppError> {
    let url = "http://localhost:8318/erp/connect";
    proxy_to(url, req).await
}

pub async fn proxy_erp_connections(req: axum::extract::Request) -> Result<impl IntoResponse, AppError> {
    let query = req.uri().query().map(|q| format!("?{}", q)).unwrap_or_default();
    let url = format!("http://localhost:8318/erp/connections{}", query);
    proxy_to(&url, req).await
}

pub async fn proxy_erp_sync(
    Path(id): Path<String>,
    req: axum::extract::Request,
) -> Result<impl IntoResponse, AppError> {
    let query = req.uri().query().map(|q| format!("?{}", q)).unwrap_or_default();
    let url = format!("http://localhost:8318/erp/sync/{}{}", id, query);
    proxy_to(&url, req).await
}

pub async fn proxy_erp_health(
    Path(id): Path<String>,
    req: axum::extract::Request,
) -> Result<impl IntoResponse, AppError> {
    let url = format!("http://localhost:8318/erp/connections/{}/health", id);
    proxy_to(&url, req).await
}

pub async fn proxy_erp_conflicts(req: axum::extract::Request) -> Result<impl IntoResponse, AppError> {
    let query = req.uri().query().map(|q| format!("?{}", q)).unwrap_or_default();
    let url = format!("http://localhost:8318/erp/conflicts{}", query);
    proxy_to(&url, req).await
}

pub async fn proxy_erp_resolve(
    Path(id): Path<String>,
    req: axum::extract::Request,
) -> Result<impl IntoResponse, AppError> {
    let url = format!("http://localhost:8318/erp/conflicts/{}/resolve", id);
    proxy_to(&url, req).await
}

pub async fn proxy_erp_canonical(
    Path(entity): Path<String>,
    req: axum::extract::Request,
) -> Result<impl IntoResponse, AppError> {
    let query = req.uri().query().map(|q| format!("?{}", q)).unwrap_or_default();
    let url = format!("http://localhost:8318/erp/canonical/{}{}", entity, query);
    proxy_to(&url, req).await
}

pub async fn proxy_erp_templates(req: axum::extract::Request) -> Result<impl IntoResponse, AppError> {
    let query = req.uri().query().map(|q| format!("?{}", q)).unwrap_or_default();
    let url = format!("http://localhost:8318/erp/templates{}", query);
    proxy_to(&url, req).await
}
