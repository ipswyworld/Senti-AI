// backend/src/api/handlers/security.rs
// Security and validation proxy handlers - forwards requests to validation-service via mTLS

use axum::{
    extract::{Request, State},
    http::{StatusCode, HeaderMap, Method},
    response::IntoResponse,
    Json,
};
use reqwest::Client;
use sqlx::Row;
use uuid::Uuid;
use crate::AppState;
use crate::error::AppError;

fn get_mtls_client() -> Result<Client, AppError> {
    use std::fs;
    
    // Check production paths first, fallback to local project paths
    let cert_path = if fs::metadata("/etc/senti/pki/certs/senti-control-plane/tls.crt").is_ok() {
        "/etc/senti/pki/certs/senti-control-plane/tls.crt"
    } else {
        "pki/certs/senti-control-plane/tls.crt"
    };

    let key_path = if fs::metadata("/etc/senti/pki/certs/senti-control-plane/tls.key").is_ok() {
        "/etc/senti/pki/certs/senti-control-plane/tls.key"
    } else {
        "pki/certs/senti-control-plane/tls.key"
    };

    let ca_path = if fs::metadata("/etc/senti/pki/ca/ca.crt").is_ok() {
        "/etc/senti/pki/ca/ca.crt"
    } else {
        "pki/ca/ca.crt"
    };

    // Load cert and key bytes
    let cert_pem = fs::read(cert_path)
        .map_err(|e| AppError::Internal(format!("Failed to read control plane cert: {}", e)))?;
    let key_pem = fs::read(key_path)
        .map_err(|e| AppError::Internal(format!("Failed to read control plane key: {}", e)))?;
    let ca_pem = fs::read(ca_path)
        .map_err(|e| AppError::Internal(format!("Failed to read root CA: {}", e)))?;

    // Combine cert and key for identity
    let mut identity_bytes = Vec::new();
    identity_bytes.extend_from_slice(&cert_pem);
    identity_bytes.extend_from_slice(&key_pem);

    let identity = reqwest::Identity::from_pem(&identity_bytes)
        .map_err(|e| AppError::Internal(format!("Failed to create mTLS identity: {}", e)))?;

    let ca_cert = reqwest::Certificate::from_pem(&ca_pem)
        .map_err(|e| AppError::Internal(format!("Failed to create root CA cert: {}", e)))?;

    let client = Client::builder()
        .identity(identity)
        .add_root_certificate(ca_cert)
        .danger_accept_invalid_certs(true) // Accept self-signed / local domain names
        .build()
        .map_err(|e| AppError::Internal(format!("Failed to build reqwest client: {}", e)))?;

    Ok(client)
}

async fn forward_request_mtls(
    method: Method,
    url: &str,
    headers: HeaderMap,
    body_bytes: axum::body::Bytes,
) -> Result<impl IntoResponse, AppError> {
    let client = get_mtls_client()?;
    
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

pub async fn proxy_sanitize_text(
    axum::Extension(ctx): axum::Extension<crate::middleware::rls_context::RlsContext>,
    req: Request,
) -> Result<impl IntoResponse, AppError> {
    let method = req.method().clone();
    let mut headers = req.headers().clone();
    crate::api::handlers::business::bind_caller(&mut headers, &ctx);
    let body_bytes = axum::body::to_bytes(req.into_body(), 10 * 1024 * 1024).await
        .map_err(|e| AppError::Validation(e.to_string()))?;
    
    forward_request_mtls(method, "https://localhost:8321/api/v1/validation/sanitize", headers, body_bytes).await
}

pub async fn proxy_sanitize_batch(
    axum::Extension(ctx): axum::Extension<crate::middleware::rls_context::RlsContext>,
    req: Request,
) -> Result<impl IntoResponse, AppError> {
    let method = req.method().clone();
    let mut headers = req.headers().clone();
    crate::api::handlers::business::bind_caller(&mut headers, &ctx);
    let body_bytes = axum::body::to_bytes(req.into_body(), 10 * 1024 * 1024).await
        .map_err(|e| AppError::Validation(e.to_string()))?;
    
    forward_request_mtls(method, "https://localhost:8321/api/v1/validation/sanitize/batch", headers, body_bytes).await
}

pub async fn list_security_events(
    State(state): State<AppState>,
    axum::extract::Query(params): axum::extract::Query<std::collections::HashMap<String, String>>,
) -> Result<impl IntoResponse, AppError> {
    let tenant_id = match params.get("tenant_id") {
        Some(t) => t.clone(),
        None => return Err(AppError::Validation("tenant_id is required".into())),
    };

    let limit = params
        .get("limit")
        .and_then(|l| l.parse::<i64>().ok())
        .unwrap_or(50);

    let rows = if let Some(event_type) = params.get("event_type") {
        sqlx::query(
            "SELECT event_id, tenant_id, user_id, event_type, severity, source_ip, user_agent, endpoint, method, payload_hash, details, trace_id, created_at FROM security_events WHERE tenant_id = $1 AND event_type = $2 ORDER BY created_at DESC LIMIT $3"
        )
        .bind(&tenant_id)
        .bind(event_type)
        .bind(limit)
        .fetch_all(&state.pg)
        .await
    } else {
        sqlx::query(
            "SELECT event_id, tenant_id, user_id, event_type, severity, source_ip, user_agent, endpoint, method, payload_hash, details, trace_id, created_at FROM security_events WHERE tenant_id = $1 ORDER BY created_at DESC LIMIT $2"
        )
        .bind(&tenant_id)
        .bind(limit)
        .fetch_all(&state.pg)
        .await
    };

    match rows {
        Ok(r) => {
            let events = r.iter().map(|row| {
                let event_id: Uuid = row.get("event_id");
                let tenant_id: Option<String> = row.get("tenant_id");
                let user_id: Option<String> = row.get("user_id");
                let event_type: String = row.get("event_type");
                let severity: String = row.get("severity");
                let source_ip: Option<String> = row.get("source_ip");
                let user_agent: Option<String> = row.get("user_agent");
                let endpoint: Option<String> = row.get("endpoint");
                let method: Option<String> = row.get("method");
                let payload_hash: Option<String> = row.get("payload_hash");
                let details: serde_json::Value = row.get("details");
                let trace_id: Option<String> = row.get("trace_id");
                let created_at: chrono::DateTime<chrono::Utc> = row.get("created_at");

                serde_json::json!({
                    "event_id": event_id,
                    "tenant_id": tenant_id,
                    "user_id": user_id,
                    "event_type": event_type,
                    "severity": severity,
                    "source_ip": source_ip,
                    "user_agent": user_agent,
                    "endpoint": endpoint,
                    "method": method,
                    "payload_hash": payload_hash,
                    "details": details,
                    "trace_id": trace_id,
                    "created_at": created_at,
                })
            }).collect::<Vec<_>>();

            Ok((StatusCode::OK, Json(serde_json::json!({ "events": events }))))
        }
        Err(e) => {
            tracing::error!("Failed to fetch security events: {:?}", e);
            Err(AppError::Internal("Failed to fetch security events".into()))
        }
    }
}
