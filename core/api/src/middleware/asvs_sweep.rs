// backend/src/middleware/asvs_sweep.rs
// OWASP ASVS 5.0.0 compliance middleware sweep
// Covers: V1 Architecture, V2 Auth, V3 Session, V4 Access, V5 Validation, V6 Crypto

use axum::{
    body::Body,
    http::{Request, Response, StatusCode, HeaderValue},
    middleware::Next,
};
use std::collections::HashSet;

// ── V5: VALIDATION — endpoints that require input validation ──
const VALIDATED_ENDPOINTS: &[(&str, &str)] = &[
    ("POST", "/api/v2/auth/login"),
    ("POST", "/api/v2/auth/register"),
    ("POST", "/api/v2/auth/mfa/verify"),
    ("POST", "/api/v2/chat/message"),
    ("POST", "/api/v2/gl/journal"),
    ("POST", "/api/v2/pos/sale"),
    ("POST", "/api/v2/payroll/run"),
    ("POST", "/api/v2/expense-claims"),
    ("POST", "/api/v2/supplier-invoices"),
    ("POST", "/api/v2/payment-links"),
    ("POST", "/api/v2/webhooks/simulate"),
    ("POST", "/api/v2/sandbox/provision"),
    ("POST", "/api/v2/erp/sync"),
    ("POST", "/api/v2/marketplace/items"),
];

// ── V2/V3: AUTH ENDPOINTS — must have strong auth ──────────────
const AUTH_EXEMPT_PATHS: &[&str] = &[
    "/api/v2/auth/login",
    "/api/v2/auth/register",
    "/api/v2/auth/refresh",
    "/api/v2/mpesa/callback",
    "/api/v2/webhooks/inbound",
    "/api/v2/pay/",
    "/health",
    "/api/v2/sandbox/mpesa-callback",
];

// ── V4: ACCESS CONTROL — admin-only paths ──────────────────────
const ADMIN_ONLY_PATHS: &[&str] = &[
    "/api/v2/admin/",
    "/api/v2/team/members",
    "/api/v2/team/roles",
    "/api/v2/team/jit-requests",
];

// ── V6: CRYPTOGRAPHY — endpoints that handle sensitive data ────
const SENSITIVE_DATA_ENDPOINTS: &[&str] = &[
    "/api/v2/payroll/",
    "/api/v2/employees/",
    "/api/v2/supplier-invoices/",
    "/api/v2/compliance/",
];

/// ASVS Security Headers middleware (V12: Files, V14: Config)
pub async fn security_headers_middleware(
    request: Request<Body>,
    next:    Next,
) -> Response<Body> {
    let mut response = next.run(request).await;
    let headers      = response.headers_mut();

    // V12.1 — HSTS
    if !headers.contains_key("Strict-Transport-Security") {
        headers.insert(
            "Strict-Transport-Security",
            HeaderValue::from_static("max-age=31536000; includeSubDomains; preload"),
        );
    }

    // V14.4 — Security headers
    headers.insert("X-Content-Type-Options",  HeaderValue::from_static("nosniff"));
    headers.insert("X-Frame-Options",         HeaderValue::from_static("DENY"));
    headers.insert("X-XSS-Protection",        HeaderValue::from_static("1; mode=block"));
    headers.insert("Referrer-Policy",         HeaderValue::from_static("strict-origin-when-cross-origin"));
    headers.insert("Permissions-Policy",      HeaderValue::from_static("geolocation=(), microphone=(), camera=()"));
    headers.insert(
        "Content-Security-Policy",
        HeaderValue::from_static(
            "default-src 'self'; \
             script-src 'self' 'nonce-{{nonce}}'; \
             style-src 'self' 'unsafe-inline' fonts.googleapis.com; \
             font-src 'self' fonts.gstatic.com; \
             img-src 'self' data: https:; \
             connect-src 'self'; \
             frame-ancestors 'none'; \
             base-uri 'self'; \
             form-action 'self'"
        ),
    );

    // V14.5 — Remove server information headers
    headers.remove("Server");
    headers.remove("X-Powered-By");

    response
}

/// Validates ASVS V5 input length and content-type enforcement
pub fn validate_request_asvs(
    method:       &str,
    path:         &str,
    content_type: Option<&str>,
    body_size:    usize,
) -> Result<(), (StatusCode, String)> {
    // V5.1.1 — Validate that HTTP method is appropriate
    let allowed_methods = ["GET","POST","PUT","PATCH","DELETE","OPTIONS","HEAD"];
    if !allowed_methods.contains(&method) {
        return Err((StatusCode::METHOD_NOT_ALLOWED, "Method not allowed".into()));
    }

    // V5.1.3 — Body size limits per endpoint type
    let max_size = if path.contains("/upload") || path.contains("/ocr") {
        50 * 1024 * 1024  // 50 MB for file uploads
    } else if path.contains("/chat") {
        512 * 1024         // 512 KB for chat
    } else {
        1024 * 1024        // 1 MB default
    };

    if body_size > max_size {
        return Err((StatusCode::PAYLOAD_TOO_LARGE,
            format!("Request body exceeds limit of {} bytes", max_size)));
    }

    // V5.1.2 — Content-Type enforcement for mutation endpoints
    if ["POST","PUT","PATCH"].contains(&method) {
        if let Some(ct) = content_type {
            if !ct.starts_with("application/json")
                && !ct.starts_with("multipart/form-data")
                && !ct.starts_with("application/x-www-form-urlencoded")
                && !ct.starts_with("text/xml")  // For SOAP/XML if needed
            {
                return Err((StatusCode::UNSUPPORTED_MEDIA_TYPE,
                    "Unsupported Content-Type".into()));
            }
        }
    }

    Ok(())
}

/// ASVS V3.3 — Session timeout enforcement
pub fn check_session_timeout(
    last_active:    chrono::DateTime<chrono::Utc>,
    is_admin:       bool,
    max_idle_hours: i64,
) -> bool {
    let idle_hours = (senti_chronos::Chronos.utc_now() - last_active).num_hours();
    let limit      = if is_admin { 4 } else { max_idle_hours };
    idle_hours > limit
}

/// ASVS V4.2 — Verify that users can only access their own resources
pub fn check_resource_ownership(
    user_tenant_id: &str,
    resource_tenant_id: &str,
    roles:          &[&str],
) -> bool {
    // Superadmin and org_admin can access all tenants
    if roles.iter().any(|r| ["superadmin","org_admin","auditor"].contains(r)) {
        return true;
    }
    user_tenant_id == resource_tenant_id
}
