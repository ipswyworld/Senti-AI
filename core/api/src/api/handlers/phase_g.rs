// backend/src/api/handlers/phase_g.rs
// Phase G reverse proxy handlers for bank statement import and ERP engines

use axum::{
    extract::Path,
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
    // A-60: the bank-import worker trusts the `user_hash` it is given and the ERP service trusts `tenant_id`, so a
    // logged-in user could import into, or read and sync, someone else's data. Both are pinned to the verified caller.
    let ctx = req.extensions().get::<crate::middleware::rls_context::RlsContext>().cloned()
        .ok_or_else(|| AppError::Auth("missing request context".to_string()))?;
    let method = req.method().clone();
    let headers = req.headers().clone();
    let content_type = headers.get(axum::http::header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok()).unwrap_or("").to_string();
    let body_bytes = axum::body::to_bytes(req.into_body(), 50 * 1024 * 1024).await
        .map_err(|e| AppError::Validation(e.to_string()))?;
    if ctx.role == "staff" {
        return forward_request(method, url, headers, body_bytes).await;
    }
    let (field, value) = if url.contains(":8317/") {
        ("user_hash", ctx.user_id.clone())
    } else {
        if ctx.tenant_id.is_empty() || ctx.tenant_id == "personal" || ctx.tenant_id.starts_with("personal:") {
            return Err(AppError::Forbidden("ERP connections need a business or institutional workspace".to_string()));
        }
        ("tenant_id", ctx.tenant_id.clone())
    };
    let (url, body_bytes) = super::business::pin_field(url, &content_type, body_bytes, field, &value)
        .map_err(AppError::Forbidden)?;
    forward_request(method, &url, headers, body_bytes).await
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
