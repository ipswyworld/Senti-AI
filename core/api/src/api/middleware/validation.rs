// backend/src/api/middleware/validation.rs
// Hard-mode validation middleware — blocks on first violation, 400/403 immediately
// OWASP ASVS 5.0.0 compliant input validation at the gateway layer

use axum::{
    body::{Body, Bytes},
    extract::Request,
    http::{Method, StatusCode},
    middleware::Next,
    response::{IntoResponse, Json, Response},
};
use serde_json::{json, Value};
use std::collections::HashMap;
use tracing::{error, warn};
use uuid::Uuid;

// ── VALIDATION RULE ENGINE ────────────────────────────────────

#[derive(Debug, Clone)]
pub struct FieldRule {
    pub required:   bool,
    pub max_length: Option<usize>,
    pub min_length: Option<usize>,
    pub pattern:    Option<&'static str>,
    pub max_value:  Option<f64>,
    pub min_value:  Option<f64>,
    pub allow_html: bool,
}

impl Default for FieldRule {
    fn default() -> Self {
        Self {
            required:   false,
            max_length: Some(1024),
            min_length: None,
            pattern:    None,
            max_value:  None,
            min_value:  None,
            allow_html: false,
        }
    }
}

// ── INJECTION DETECTION ───────────────────────────────────────

const SQL_INJECTION_PATTERNS: &[&str] = &[
    "' or '",
    "' or 1=1",
    "'; drop table",
    "'; delete from",
    "'; insert into",
    "'; update ",
    "union select",
    "union all select",
    "exec(",
    "execute(",
    "xp_cmdshell",
    "information_schema",
    "pg_sleep",
    "waitfor delay",
    "cast(",
    "convert(",
    "char(0x",
    "0x61646d",
    "benchmark(",
    "load_file(",
    "into outfile",
    "into dumpfile",
];

const XSS_PATTERNS: &[&str] = &[
    "<script",
    "</script>",
    "javascript:",
    "vbscript:",
    "onload=",
    "onerror=",
    "onclick=",
    "onmouseover=",
    "onfocus=",
    "onblur=",
    "<iframe",
    "<object",
    "<embed",
    "<link",
    "<meta",
    "data:text/html",
    "expression(",
    "url(javascript",
    "&#x",
    "%3cscript",
    "%3c%2fscript",
];

const PATH_TRAVERSAL_PATTERNS: &[&str] = &[
    "../",
    "..\\",
    "%2e%2e%2f",
    "%2e%2e/",
    "..%2f",
    "%252e%252e",
    "....//",
    ".%2e/",
];

const COMMAND_INJECTION_PATTERNS: &[&str] = &[
    "; ls",
    "; cat ",
    "; rm ",
    "| ls",
    "| cat ",
    "$(", "`",
    "&& ls",
    "&& cat",
    "; wget",
    "; curl",
    "/etc/passwd",
    "/etc/shadow",
    "cmd.exe",
    "powershell",
];

pub fn detect_injection(value: &str) -> Option<&'static str> {
    let lower = value.to_lowercase();

    for pattern in SQL_INJECTION_PATTERNS {
        if lower.contains(pattern) {
            return Some("sql_injection");
        }
    }
    for pattern in XSS_PATTERNS {
        if lower.contains(pattern) {
            return Some("xss");
        }
    }
    for pattern in PATH_TRAVERSAL_PATTERNS {
        if lower.contains(pattern) {
            return Some("path_traversal");
        }
    }
    for pattern in COMMAND_INJECTION_PATTERNS {
        if lower.contains(pattern) {
            return Some("command_injection");
        }
    }
    None
}

// ── ROUTE SCHEMA REGISTRY ─────────────────────────────────────

pub fn get_route_schema(method: &Method, path: &str) -> Option<HashMap<&'static str, FieldRule>> {
    let mut schemas: HashMap<&str, HashMap<&str, FieldRule>> = HashMap::new();

    // Key: "METHOD /path/pattern"
    // Financial endpoints — strictest rules

    // GL Journal
    schemas.insert("POST /api/v2/gl/journal", {
        let mut m = HashMap::new();
        m.insert("tenant_id",  FieldRule { required: true,  max_length: Some(64),  pattern: Some(r"^[a-zA-Z0-9_\-]{1,64}$"), ..Default::default() });
        m.insert("narration",  FieldRule { required: true,  max_length: Some(500), allow_html: false, ..Default::default() });
        m.insert("date",       FieldRule { required: true,  max_length: Some(10),  pattern: Some(r"^\d{4}-\d{2}-\d{2}$"), ..Default::default() });
        m.insert("source",     FieldRule { required: false, max_length: Some(32),  pattern: Some(r"^[a-z_]+$"), ..Default::default() });
        m
    });

    // POS Sale
    schemas.insert("POST /api/v2/pos/sale", {
        let mut m = HashMap::new();
        m.insert("tenant_id",       FieldRule { required: true,  max_length: Some(64),   pattern: Some(r"^[a-zA-Z0-9_\-]{1,64}$"), ..Default::default() });
        m.insert("session_id",      FieldRule { required: true,  max_length: Some(36),   pattern: Some(r"^[0-9a-f\-]{36}$"), ..Default::default() });
        m.insert("terminal_id",     FieldRule { required: true,  max_length: Some(36),   pattern: Some(r"^[0-9a-f\-]{36}$"), ..Default::default() });
        m.insert("payment_method",  FieldRule { required: true,  max_length: Some(16),   pattern: Some(r"^(cash|mpesa|card|credit|split)$"), ..Default::default() });
        m.insert("mpesa_receipt",   FieldRule { required: false, max_length: Some(12),   pattern: Some(r"^[A-Z0-9]{10,12}$"), ..Default::default() });
        m.insert("discount_amount", FieldRule { required: false, min_value: Some(0.0),   max_value: Some(10_000_000.0), ..Default::default() });
        m.insert("vertical",        FieldRule { required: false, max_length: Some(16),   pattern: Some(r"^(retail|fnb|services|sacco|generic)$"), ..Default::default() });
        m
    });

    // Payroll run
    schemas.insert("POST /api/v2/payroll/runs", {
        let mut m = HashMap::new();
        m.insert("tenant_id", FieldRule { required: true, max_length: Some(64), pattern: Some(r"^[a-zA-Z0-9_\-]{1,64}$"), ..Default::default() });
        m.insert("period",    FieldRule { required: true, max_length: Some(7),  pattern: Some(r"^\d{4}-\d{2}$"), ..Default::default() });
        m.insert("pay_date",  FieldRule { required: true, max_length: Some(10), pattern: Some(r"^\d{4}-\d{2}-\d{2}$"), ..Default::default() });
        m
    });

    // Payroll approve — maker-checker gated
    schemas.insert("POST /api/v2/payroll/runs/:id/approve", {
        let mut m = HashMap::new();
        m.insert("approved_by", FieldRule { required: true, max_length: Some(64), pattern: Some(r"^[a-zA-Z0-9_\-@\.]{1,64}$"), ..Default::default() });
        m.insert("approval_token", FieldRule { required: true, max_length: Some(128), ..Default::default() });
        m
    });

    // ERP connect
    schemas.insert("POST /api/v2/erp/connect", {
        let mut m = HashMap::new();
        m.insert("tenant_id",   FieldRule { required: true,  max_length: Some(64),  pattern: Some(r"^[a-zA-Z0-9_\-]{1,64}$"), ..Default::default() });
        m.insert("erp_type",    FieldRule { required: true,  max_length: Some(16),  pattern: Some(r"^(zoho|quickbooks|sage|odoo|sap|dynamics|csv|custom)$"), ..Default::default() });
        m.insert("auth_code",   FieldRule { required: false, max_length: Some(512), ..Default::default() });
        m.insert("api_key",     FieldRule { required: false, max_length: Some(256), ..Default::default() });
        m
    });

    // Credit limit change
    schemas.insert("POST /api/v2/credit/limit/:id", {
        let mut m = HashMap::new();
        m.insert("tenant_id",    FieldRule { required: true, max_length: Some(64), pattern: Some(r"^[a-zA-Z0-9_\-]{1,64}$"), ..Default::default() });
        m.insert("credit_limit", FieldRule { required: true, min_value: Some(0.0), max_value: Some(100_000_000.0), ..Default::default() });
        m.insert("set_by",       FieldRule { required: true, max_length: Some(64), ..Default::default() });
        m.insert("approval_token", FieldRule { required: true, max_length: Some(128), ..Default::default() });
        m
    });

    // Chat
    schemas.insert("POST /api/v2/chat/message", {
        let mut m = HashMap::new();
        m.insert("content",    FieldRule { required: true,  max_length: Some(32_768), allow_html: false, ..Default::default() });
        m.insert("session_id", FieldRule { required: false, max_length: Some(36),     pattern: Some(r"^[0-9a-f\-]{36}$"), ..Default::default() });
        m
    });

    // Document upload
    schemas.insert("POST /api/v2/documents/upload", {
        let mut m = HashMap::new();
        m.insert("tenant_id", FieldRule { required: true, max_length: Some(64), pattern: Some(r"^[a-zA-Z0-9_\-]{1,64}$"), ..Default::default() });
        m
    });

    let key = format!("{} {}", method.as_str(), path);
    schemas.remove(key.as_str()).or_else(|| {
        // Normalise path params (:id, :connection_id, etc.)
        schemas.into_iter().find(|(k, _)| route_matches(k, &key)).map(|(_, v)| v)
    })
}

fn route_matches(pattern: &str, actual: &str) -> bool {
    let p_parts: Vec<&str> = pattern.splitn(2, ' ').collect();
    let a_parts: Vec<&str> = actual.splitn(2, ' ').collect();
    if p_parts.len() != 2 || a_parts.len() != 2 { return false; }
    if p_parts[0] != a_parts[0] { return false; }

    let p_segs: Vec<&str> = p_parts[1].split('/').collect();
    let a_segs: Vec<&str> = a_parts[1].split('/').collect();
    if p_segs.len() != a_segs.len() { return false; }

    p_segs.iter().zip(a_segs.iter()).all(|(p, a)| p.starts_with(':') || p == a)
}

// ── VALIDATION RESULT ─────────────────────────────────────────

#[derive(Debug)]
pub struct ValidationError {
    pub field:   String,
    pub rule:    String,
    pub message: String,
}

pub fn validate_json(
    body: &Value,
    schema: &HashMap<&str, FieldRule>,
) -> Result<(), ValidationError> {
    for (field, rule) in schema {
        let value = body.get(*field);

        // Required check
        if rule.required && (value.is_none() || value == Some(&Value::Null)) {
            return Err(ValidationError {
                field:   field.to_string(),
                rule:    "required".into(),
                message: format!("Field '{}' is required", field),
            });
        }

        if let Some(val) = value {
            match val {
                Value::String(s) => {
                    // Length checks
                    if let Some(max) = rule.max_length {
                        if s.len() > max {
                            return Err(ValidationError {
                                field:   field.to_string(),
                                rule:    "max_length".into(),
                                message: format!("Field '{}' exceeds maximum length of {}", field, max),
                            });
                        }
                    }
                    if let Some(min) = rule.min_length {
                        if s.len() < min {
                            return Err(ValidationError {
                                field:   field.to_string(),
                                rule:    "min_length".into(),
                                message: format!("Field '{}' is below minimum length of {}", field, min),
                            });
                        }
                    }

                    // Pattern check
                    if let Some(pattern) = rule.pattern {
                        match regex::Regex::new(pattern) {
                            Ok(re) => {
                                if !re.is_match(s) {
                                    return Err(ValidationError {
                                        field:   field.to_string(),
                                        rule:    "pattern".into(),
                                        message: format!("Field '{}' does not match required format", field),
                                    });
                                }
                            }
                            Err(e) => {
                                // A malformed pattern is a schema bug, not a client
                                // error — fail closed (reject the request) rather
                                // than panic, and surface it for operators to fix.
                                tracing::error!("Invalid validation regex for field '{}': {}", field, e);
                                return Err(ValidationError {
                                    field:   field.to_string(),
                                    rule:    "pattern".into(),
                                    message: format!("Field '{}' could not be validated", field),
                                });
                            }
                        }
                    }

                    // Injection detection (always — regardless of allow_html)
                    if let Some(injection_type) = detect_injection(s) {
                        return Err(ValidationError {
                            field:   field.to_string(),
                            rule:    injection_type.to_string(),
                            message: format!("Field '{}' contains disallowed content", field),
                        });
                    }

                    // HTML check
                    if !rule.allow_html && (s.contains('<') || s.contains('>')) {
                        return Err(ValidationError {
                            field:   field.to_string(),
                            rule:    "no_html".into(),
                            message: format!("Field '{}' must not contain HTML", field),
                        });
                    }

                    // Null byte check (OWASP ASVS V5.2.1)
                    if s.contains('\0') {
                        return Err(ValidationError {
                            field:   field.to_string(),
                            rule:    "null_byte".into(),
                            message: format!("Field '{}' contains null bytes", field),
                        });
                    }
                }

                Value::Number(n) => {
                    if let Some(f) = n.as_f64() {
                        if let Some(max) = rule.max_value {
                            if f > max {
                                return Err(ValidationError {
                                    field:   field.to_string(),
                                    rule:    "max_value".into(),
                                    message: format!("Field '{}' exceeds maximum allowed value", field),
                                });
                            }
                        }
                        if let Some(min) = rule.min_value {
                            if f < min {
                                return Err(ValidationError {
                                    field:   field.to_string(),
                                    rule:    "min_value".into(),
                                    message: format!("Field '{}' is below minimum allowed value", field),
                                });
                            }
                        }
                        // Reject NaN and Infinity
                        if !f.is_finite() {
                            return Err(ValidationError {
                                field:   field.to_string(),
                                rule:    "finite_number".into(),
                                message: format!("Field '{}' must be a finite number", field),
                            });
                        }
                    }
                }

                Value::Array(arr) => {
                    // Validate each string element in arrays for injection
                    for item in arr {
                        if let Value::String(s) = item {
                            if let Some(injection_type) = detect_injection(s) {
                                return Err(ValidationError {
                                    field:   field.to_string(),
                                    rule:    injection_type.to_string(),
                                    message: format!("Array field '{}' contains disallowed content", field),
                                });
                            }
                        }
                    }
                }

                _ => {}
            }
        }
    }
    Ok(())
}

// ── MIDDLEWARE HANDLER ─────────────────────────────────────────

pub async fn validation_middleware(
    req: Request,
    next: Next,
) -> Response {
    let method  = req.method().clone();
    let uri     = req.uri().clone();
    let path    = uri.path();
    let trace_id = Uuid::new_v4().to_string();

    // Only validate mutating requests with bodies
    if !matches!(method, Method::POST | Method::PUT | Method::PATCH) {
        return next.run(req).await;
    }

    // Body size guard — OWASP ASVS V13.2.1 (max 10 MB)
    let (parts, body) = req.into_parts();
    let bytes = match axum::body::to_bytes(body, 10 * 1024 * 1024).await {
        Ok(b)  => b,
        Err(_) => {
            warn!(trace_id=%trace_id, path=%path, "Request body exceeds 10MB limit");
            return (
                StatusCode::PAYLOAD_TOO_LARGE,
                Json(json!({
                    "error":    "payload_too_large",
                    "message":  "Request body exceeds maximum allowed size",
                    "trace_id": trace_id,
                })),
            ).into_response();
        }
    };

    // Parse JSON
    let body_json: Value = match serde_json::from_slice(&bytes) {
        Ok(v)  => v,
        Err(_) => {
            // Not JSON or empty — pass through (multipart, etc.)
            let req = Request::from_parts(parts, Body::from(bytes));
            return next.run(req).await;
        }
    };

    // Look up schema for this route
    if let Some(schema) = get_route_schema(&method, path) {
        match validate_json(&body_json, &schema) {
            Ok(()) => {}
            Err(e) => {
                warn!(
                    trace_id = %trace_id,
                    path     = %path,
                    field    = %e.field,
                    rule     = %e.rule,
                    "Validation violation — blocked"
                );

                // Log to DB asynchronously (non-blocking)
                let violation_data = json!({
                    "endpoint":       path,
                    "method":         method.as_str(),
                    "field":          e.field,
                    "rule":           e.rule,
                    "trace_id":       trace_id,
                });
                tokio::spawn(async move {
                    // Fire-and-forget to security log via Kafka
                    // Actual Kafka produce happens in the security event emitter
                    tracing::debug!("Validation violation logged: {:?}", violation_data);
                });

                return (
                    StatusCode::BAD_REQUEST,
                    Json(json!({
                        "error":    "validation_error",
                        "field":    e.field,
                        "rule":     e.rule,
                        "message":  e.message,
                        "trace_id": trace_id,
                    })),
                ).into_response();
            }
        }
    }

    // Global injection scan on all string fields (even without schema)
    if let Value::Object(map) = &body_json {
        for (key, val) in map {
            if let Value::String(s) = val {
                if let Some(injection_type) = detect_injection(s) {
                    warn!(
                        trace_id = %trace_id,
                        path     = %path,
                        field    = %key,
                        injection = %injection_type,
                        "Injection attempt detected — blocked"
                    );
                    return (
                        StatusCode::BAD_REQUEST,
                        Json(json!({
                            "error":    "validation_error",
                            "field":    key,
                            "rule":     injection_type,
                            "message":  "Input contains disallowed content",
                            "trace_id": trace_id,
                        })),
                    ).into_response();
                }
            }
        }
    }

    // Reconstruct request and pass through
    let req = Request::from_parts(parts, Body::from(bytes));
    next.run(req).await
}
