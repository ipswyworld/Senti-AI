// backend/src/api/handlers/docgen.rs
// Phase 2 reverse proxy handlers for Senti Document Generation (DocGen) Engine

use axum::{
    extract::Request,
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
    let method = req.method().clone();
    let headers = req.headers().clone();
    let body_bytes = axum::body::to_bytes(req.into_body(), 100 * 1024 * 1024).await
        .map_err(|e| AppError::Validation(e.to_string()))?;
    
    forward_request(method, url, headers, body_bytes).await
}

pub async fn proxy_invoice_pdf(req: Request) -> Result<impl IntoResponse, AppError> {
    proxy_to("http://localhost:8319/generate/invoice/pdf", req).await
}

pub async fn proxy_invoice_html(req: Request) -> Result<impl IntoResponse, AppError> {
    proxy_to("http://localhost:8319/generate/invoice/html", req).await
}

pub async fn proxy_payslip_pdf(req: Request) -> Result<impl IntoResponse, AppError> {
    proxy_to("http://localhost:8319/generate/payslip/pdf", req).await
}

pub async fn proxy_payroll_zip(req: Request) -> Result<impl IntoResponse, AppError> {
    proxy_to("http://localhost:8319/generate/payroll/zip", req).await
}

pub async fn proxy_financial_statements_pdf(req: Request) -> Result<impl IntoResponse, AppError> {
    proxy_to("http://localhost:8319/generate/financial-statements/pdf", req).await
}

pub async fn proxy_board_pack_pptx(req: Request) -> Result<impl IntoResponse, AppError> {
    proxy_to("http://localhost:8319/generate/board-pack/pptx", req).await
}

pub async fn proxy_annual_report_zip(req: Request) -> Result<impl IntoResponse, AppError> {
    proxy_to("http://localhost:8319/generate/annual-report/zip", req).await
}

pub async fn proxy_p9_certificate(req: Request) -> Result<impl IntoResponse, AppError> {
    proxy_to("http://localhost:8319/generate/tax/p9", req).await
}

pub async fn proxy_vat_return_pdf(req: Request) -> Result<impl IntoResponse, AppError> {
    proxy_to("http://localhost:8319/generate/tax/vat-return", req).await
}


// ── ESG + HTML REPORTS ────────────────────────────────────────

pub async fn proxy_esg_pdf(req: Request) -> Result<impl IntoResponse, AppError> {
    proxy_to("http://localhost:8319/generate/esg/pdf", req).await
}

pub async fn proxy_esg_pptx(req: Request) -> Result<impl IntoResponse, AppError> {
    proxy_to("http://localhost:8319/generate/esg/pptx", req).await
}

pub async fn proxy_financial_dashboard_html(req: Request) -> Result<impl IntoResponse, AppError> {
    proxy_to("http://localhost:8319/generate/html/financial-dashboard", req).await
}

pub async fn proxy_business_health_html(req: Request) -> Result<impl IntoResponse, AppError> {
    proxy_to("http://localhost:8319/generate/html/business-health", req).await
}
