// backend/src/api/handlers/business.rs
// Phase 2 reverse proxy handlers for SentiBusiness Engine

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
    let base = std::env::var("BUSINESS_ENGINE_URL").unwrap_or_else(|_| "http://localhost:8320".to_string());
    let url = url.replace("http://localhost:8320", &base);

    // A-60 (cross-tenant): the business engine does not authenticate; it trusts the `tenant_id` it is given. This
    // proxy used to forward the caller's query and body untouched, so any logged-in user could read or write ANOTHER
    // business's ledger, payroll or invoices by sending that business's tenant_id. The gateway has already verified
    // the token (RlsContext); every request is now pinned to the caller's own workspace before it is forwarded.
    let ctx = req.extensions().get::<crate::middleware::rls_context::RlsContext>().cloned()
        .ok_or_else(|| AppError::Auth("missing request context".to_string()))?;

    let method = req.method().clone();
    let mut headers = req.headers().clone();
    let content_type = headers.get(axum::http::header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok()).unwrap_or("").to_string();
    let body_bytes = axum::body::to_bytes(req.into_body(), 50 * 1024 * 1024).await
        .map_err(|e| AppError::Validation(e.to_string()))?;

    // The engine records who drafted, issued or paid something from this header; never trust a client-sent one.
    headers.remove("x-senti-user-id");
    if let Ok(v) = axum::http::HeaderValue::from_str(&ctx.user_id) {
        headers.insert("x-senti-user-id", v);
    }
    // Staff operate across workspaces from the Control Centre: forwarded as sent.
    if ctx.role == "staff" {
        return forward_request(method, &url, headers, body_bytes).await;
    }
    if ctx.tenant_id.is_empty() || ctx.tenant_id == "personal" || ctx.tenant_id.starts_with("personal:") {
        return Err(AppError::Forbidden("Business features need a business or institutional workspace".to_string()));
    }
    let (url, body_bytes) = pin_field(&url, &content_type, body_bytes, "tenant_id", &ctx.tenant_id)
        .map_err(AppError::Forbidden)?;
    if let Ok(v) = axum::http::HeaderValue::from_str(&ctx.tenant_id) {
        headers.insert("x-senti-tenant-id", v);
    }
    forward_request(method, &url, headers, body_bytes).await
}

/// Pins `field` to `value` in a request bound for a service that trusts it (business engine, ERP, docgen, bank
/// import): any `field` in the query string is replaced, a JSON object body (or each object in a JSON array body)
/// gets `field` set, and a multipart body naming a different value is refused. Shared by the proxy modules.
/// Headers a downstream service may read as "who is calling". Never taken from the client.
pub(crate) const CALLER_HEADERS: &[&str] = &["x-tenant-id", "x-senti-tenant-id", "x-senti-user-id", "x-senti-role"];

/// Replaces any client-sent caller headers with the verified caller from RlsContext, for pass-through proxies to
/// services that are not tenant-scoped (fee calculators, currency, markets, sanitizer). The downstream may use them
/// for usage attribution and rate limits; a client can no longer claim to be another tenant or user.
pub(crate) fn bind_caller(headers: &mut axum::http::HeaderMap, ctx: &crate::middleware::rls_context::RlsContext) {
    for h in CALLER_HEADERS {
        headers.remove(*h);
    }
    for (name, value) in [
        ("x-senti-user-id", ctx.user_id.as_str()),
        ("x-senti-role", ctx.role.as_str()),
        ("x-tenant-id", ctx.tenant_id.as_str()),
        ("x-senti-tenant-id", ctx.tenant_id.as_str()),
    ] {
        if value.is_empty() {
            continue;
        }
        if let Ok(v) = axum::http::HeaderValue::from_str(value) {
            headers.insert(name, v);
        }
    }
}

pub(crate) fn pin_field(
    url: &str,
    content_type: &str,
    body: axum::body::Bytes,
    field: &str,
    tenant: &str,
) -> Result<(String, axum::body::Bytes), String> {
    let mut parsed = reqwest::Url::parse(url).map_err(|e| format!("bad upstream url: {e}"))?;
    let kept: Vec<(String, String)> = parsed.query_pairs()
        .filter(|(k, _)| k != field)
        .map(|(k, v)| (k.into_owned(), v.into_owned()))
        .collect();
    {
        let mut q = parsed.query_pairs_mut();
        q.clear();
        for (k, v) in &kept {
            q.append_pair(k, v);
        }
        q.append_pair(field, tenant);
    }

    let ct = content_type.to_ascii_lowercase();
    let body = if body.is_empty() {
        body
    } else if ct.starts_with("application/json") {
        let mut value: serde_json::Value = serde_json::from_slice(&body).map_err(|_| "request body is not valid JSON".to_string())?;
        let set = |v: &mut serde_json::Value| {
            if let Some(obj) = v.as_object_mut() {
                obj.insert(field.to_string(), serde_json::Value::String(tenant.to_string()));
            }
        };
        match &mut value {
            serde_json::Value::Array(items) => items.iter_mut().for_each(set),
            other => set(other),
        }
        axum::body::Bytes::from(serde_json::to_vec(&value).map_err(|e| e.to_string())?)
    } else if ct.starts_with("multipart/form-data") {
        if let Some(claimed) = multipart_field(&body, field) {
            if claimed != tenant {
                return Err(format!("{field} does not match your account"));
            }
        }
        body
    } else {
        body
    };
    Ok((parsed.to_string(), body))
}

/// The text value of a simple multipart form field, if present (enough to check a tenant_id field).
fn multipart_field(body: &[u8], name: &str) -> Option<String> {
    let text = String::from_utf8_lossy(body);
    let marker = format!("name=\"{name}\"");
    let at = text.find(&marker)?;
    let rest = &text[at + marker.len()..];
    let start = rest.find("\r\n\r\n").map(|i| i + 4).or_else(|| rest.find("\n\n").map(|i| i + 2))?;
    let value = &rest[start..];
    let end = value.find("\r\n").or_else(|| value.find('\n')).unwrap_or(value.len());
    Some(value[..end].trim().to_string())
}

#[cfg(test)]
mod tenant_scope_tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn bind_caller_replaces_client_claims_with_the_verified_caller() {
        let mut h = axum::http::HeaderMap::new();
        h.insert("x-tenant-id", "victim".parse().unwrap());
        h.insert("x-senti-user-id", "someone-else".parse().unwrap());
        h.insert("authorization", "Bearer t".parse().unwrap());
        let ctx = crate::middleware::rls_context::RlsContext {
            tenant_id: "me-tenant".into(), user_id: "me".into(), role: "business".into(), branch_id: None,
        };
        bind_caller(&mut h, &ctx);
        assert_eq!(h.get("x-tenant-id").unwrap(), "me-tenant");
        assert_eq!(h.get("x-senti-tenant-id").unwrap(), "me-tenant");
        assert_eq!(h.get("x-senti-user-id").unwrap(), "me");
        assert_eq!(h.get("authorization").unwrap(), "Bearer t", "unrelated headers are kept");
        assert_eq!(h.get_all("x-tenant-id").iter().count(), 1);
    }

    #[test]
    fn bind_caller_drops_a_client_tenant_when_the_caller_has_none() {
        let mut h = axum::http::HeaderMap::new();
        h.insert("x-tenant-id", "victim".parse().unwrap());
        let ctx = crate::middleware::rls_context::RlsContext {
            tenant_id: String::new(), user_id: "me".into(), role: "personal".into(), branch_id: None,
        };
        bind_caller(&mut h, &ctx);
        assert!(h.get("x-tenant-id").is_none());
    }

    #[test]
    fn query_tenant_is_replaced_not_appended_twice() {
        let (u, _) = pin_field("http://x/gl/balance-sheet?tenant_id=victim&period=2026-01", "", axum::body::Bytes::new(), "tenant_id", "me").unwrap();
        assert!(u.contains("tenant_id=me") && !u.contains("victim") && u.contains("period=2026-01"), "{u}");
        assert_eq!(u.matches("tenant_id=").count(), 1);
    }

    #[test]
    fn json_object_and_array_bodies_are_pinned() {
        let (_, b) = pin_field("http://x/gl/journal", "application/json", axum::body::Bytes::from(r#"{"tenant_id":"victim","amount":5}"#), "tenant_id", "me").unwrap();
        let v: serde_json::Value = serde_json::from_slice(&b).unwrap();
        assert_eq!((v["tenant_id"].as_str(), v["amount"].as_i64()), (Some("me"), Some(5)));
        let (_, b) = pin_field("http://x/y", "application/json; charset=utf-8", axum::body::Bytes::from(r#"[{"a":1},{"tenant_id":"victim"}]"#), "tenant_id", "me").unwrap();
        let v: serde_json::Value = serde_json::from_slice(&b).unwrap();
        assert!(v.as_array().unwrap().iter().all(|o| o["tenant_id"] == "me"));
    }

    #[test]
    fn json_body_without_tenant_gets_one() {
        let (_, b) = pin_field("http://x/y", "application/json", axum::body::Bytes::from(r#"{"name":"n"}"#), "tenant_id", "me").unwrap();
        assert_eq!(serde_json::from_slice::<serde_json::Value>(&b).unwrap()["tenant_id"], "me");
    }

    #[test]
    fn invalid_json_is_refused_rather_than_forwarded_unscoped() {
        assert!(pin_field("http://x/y", "application/json", axum::body::Bytes::from("{oops"), "tenant_id", "me").is_err());
    }

    #[test]
    fn multipart_with_another_tenant_is_refused() {
        let body = "--B\r\nContent-Disposition: form-data; name=\"tenant_id\"\r\n\r\nvictim\r\n--B--\r\n";
        assert!(pin_field("http://x/up", "multipart/form-data; boundary=B", axum::body::Bytes::from(body), "tenant_id", "me").is_err());
        let ok = "--B\r\nContent-Disposition: form-data; name=\"tenant_id\"\r\n\r\nme\r\n--B--\r\n";
        assert!(pin_field("http://x/up", "multipart/form-data; boundary=B", axum::body::Bytes::from(ok), "tenant_id", "me").is_ok());
    }
}

// ── GL ────────────────────────────────────────────────────────

pub async fn proxy_gl_provision(req: Request) -> Result<impl IntoResponse, AppError> {
    proxy_to("http://localhost:8320/gl/provision", req).await
}

pub async fn proxy_gl_journal(req: Request) -> Result<impl IntoResponse, AppError> {
    proxy_to("http://localhost:8320/gl/journal", req).await
}

pub async fn proxy_gl_trial_balance(req: Request) -> Result<impl IntoResponse, AppError> {
    let query = req.uri().query().map(|q| format!("?{}", q)).unwrap_or_default();
    let url = format!("http://localhost:8320/gl/trial-balance{}", query);
    proxy_to(&url, req).await
}

pub async fn proxy_gl_income_statement(req: Request) -> Result<impl IntoResponse, AppError> {
    let query = req.uri().query().map(|q| format!("?{}", q)).unwrap_or_default();
    let url = format!("http://localhost:8320/gl/income-statement{}", query);
    proxy_to(&url, req).await
}

pub async fn proxy_gl_balance_sheet(req: Request) -> Result<impl IntoResponse, AppError> {
    let query = req.uri().query().map(|q| format!("?{}", q)).unwrap_or_default();
    let url = format!("http://localhost:8320/gl/balance-sheet{}", query);
    proxy_to(&url, req).await
}

// ── POS ───────────────────────────────────────────────────────

pub async fn proxy_pos_open_session(req: Request) -> Result<impl IntoResponse, AppError> {
    proxy_to("http://localhost:8320/pos/sessions/open", req).await
}

pub async fn proxy_pos_close_session(
    Path(id): Path<String>,
    req: Request,
) -> Result<impl IntoResponse, AppError> {
    let url = format!("http://localhost:8320/pos/sessions/{}/close", id);
    proxy_to(&url, req).await
}

pub async fn proxy_pos_sale(req: Request) -> Result<impl IntoResponse, AppError> {
    proxy_to("http://localhost:8320/pos/sale", req).await
}

pub async fn proxy_pos_refund(req: Request) -> Result<impl IntoResponse, AppError> {
    proxy_to("http://localhost:8320/pos/refund", req).await
}

pub async fn proxy_fnb_open_table(
    Path(id): Path<String>,
    req: Request,
) -> Result<impl IntoResponse, AppError> {
    let url = format!("http://localhost:8320/pos/fnb/tables/{}/open", id);
    proxy_to(&url, req).await
}

pub async fn proxy_fnb_add_items(
    Path(id): Path<String>,
    req: Request,
) -> Result<impl IntoResponse, AppError> {
    let url = format!("http://localhost:8320/pos/fnb/orders/{}/items", id);
    proxy_to(&url, req).await
}

pub async fn proxy_fnb_settle(
    Path(id): Path<String>,
    req: Request,
) -> Result<impl IntoResponse, AppError> {
    let url = format!("http://localhost:8320/pos/fnb/orders/{}/settle", id);
    proxy_to(&url, req).await
}

pub async fn proxy_svc_book(req: Request) -> Result<impl IntoResponse, AppError> {
    proxy_to("http://localhost:8320/pos/services/appointments", req).await
}

pub async fn proxy_svc_checkout(
    Path(id): Path<String>,
    req: Request,
) -> Result<impl IntoResponse, AppError> {
    let url = format!("http://localhost:8320/pos/services/appointments/{}/checkout", id);
    proxy_to(&url, req).await
}

pub async fn proxy_sacco_deposit(req: Request) -> Result<impl IntoResponse, AppError> {
    proxy_to("http://localhost:8320/pos/sacco/deposit", req).await
}

pub async fn proxy_sacco_repayment(req: Request) -> Result<impl IntoResponse, AppError> {
    proxy_to("http://localhost:8320/pos/sacco/loan-repayment", req).await
}

// ── PAYROLL ───────────────────────────────────────────────────

pub async fn proxy_payroll_create(req: Request) -> Result<impl IntoResponse, AppError> {
    proxy_to("http://localhost:8320/payroll/runs", req).await
}

pub async fn proxy_payroll_list(req: Request) -> Result<impl IntoResponse, AppError> {
    let query = req.uri().query().map(|q| format!("?{}", q)).unwrap_or_default();
    let url = format!("http://localhost:8320/payroll/runs{}", query);
    proxy_to(&url, req).await
}

pub async fn proxy_payroll_approve(
    Path(id): Path<String>,
    req: Request,
) -> Result<impl IntoResponse, AppError> {
    let url = format!("http://localhost:8320/payroll/runs/{}/approve", id);
    proxy_to(&url, req).await
}

pub async fn proxy_payroll_slips(
    Path(id): Path<String>,
    req: Request,
) -> Result<impl IntoResponse, AppError> {
    let url = format!("http://localhost:8320/payroll/runs/{}/slips", id);
    proxy_to(&url, req).await
}

// ── TREASURY ──────────────────────────────────────────────────

pub async fn proxy_treasury_position(req: Request) -> Result<impl IntoResponse, AppError> {
    let query = req.uri().query().map(|q| format!("?{}", q)).unwrap_or_default();
    let url = format!("http://localhost:8320/treasury/position{}", query);
    proxy_to(&url, req).await
}

pub async fn proxy_treasury_receipt(req: Request) -> Result<impl IntoResponse, AppError> {
    proxy_to("http://localhost:8320/treasury/receipt", req).await
}

pub async fn proxy_treasury_transfer(req: Request) -> Result<impl IntoResponse, AppError> {
    proxy_to("http://localhost:8320/treasury/transfer", req).await
}

pub async fn proxy_treasury_forecast(req: Request) -> Result<impl IntoResponse, AppError> {
    let query = req.uri().query().map(|q| format!("?{}", q)).unwrap_or_default();
    let url = format!("http://localhost:8320/treasury/forecast{}", query);
    proxy_to(&url, req).await
}

// ── CREDIT ────────────────────────────────────────────────────

pub async fn proxy_credit_score(
    Path(id): Path<String>,
    req: Request,
) -> Result<impl IntoResponse, AppError> {
    let url = format!("http://localhost:8320/credit/score/{}", id);
    proxy_to(&url, req).await
}

pub async fn proxy_credit_limit(
    Path(id): Path<String>,
    req: Request,
) -> Result<impl IntoResponse, AppError> {
    let url = format!("http://localhost:8320/credit/limit/{}", id);
    proxy_to(&url, req).await
}

pub async fn proxy_credit_check(
    Path(id): Path<String>,
    req: Request,
) -> Result<impl IntoResponse, AppError> {
    let query = req.uri().query().map(|q| format!("?{}", q)).unwrap_or_default();
    let url = format!("http://localhost:8320/credit/check/{}{}", id, query);
    proxy_to(&url, req).await
}


// ── PHARMACY ──────────────────────────────────────────────────

pub async fn proxy_pharmacy_add_drug(req: Request) -> Result<impl IntoResponse, AppError> {
    proxy_to("http://localhost:8320/pharmacy/drugs", req).await
}

pub async fn proxy_pharmacy_receive_stock(req: Request) -> Result<impl IntoResponse, AppError> {
    proxy_to("http://localhost:8320/pharmacy/stock/receive", req).await
}

pub async fn proxy_pharmacy_expiry_alerts(req: Request) -> Result<impl IntoResponse, AppError> {
    let query = req.uri().query().map(|q| format!("?{}", q)).unwrap_or_default();
    let url = format!("http://localhost:8320/pharmacy/expiry-alerts{}", query);
    proxy_to(&url, req).await
}

pub async fn proxy_pharmacy_create_rx(req: Request) -> Result<impl IntoResponse, AppError> {
    proxy_to("http://localhost:8320/pharmacy/prescriptions", req).await
}

pub async fn proxy_pharmacy_validate_rx(
    Path(id): Path<String>,
    req: Request,
) -> Result<impl IntoResponse, AppError> {
    let query = req.uri().query().map(|q| format!("?{}", q)).unwrap_or_default();
    let url = format!("http://localhost:8320/pharmacy/prescriptions/{}/validate{}", id, query);
    proxy_to(&url, req).await
}

pub async fn proxy_pharmacy_dispense(req: Request) -> Result<impl IntoResponse, AppError> {
    proxy_to("http://localhost:8320/pharmacy/dispense", req).await
}


// ── CLINIC ────────────────────────────────────────────────────

pub async fn proxy_clinic_register(req: Request) -> Result<impl IntoResponse, AppError> {
    proxy_to("http://localhost:8320/clinic/patients", req).await
}

pub async fn proxy_clinic_search_patients(req: Request) -> Result<impl IntoResponse, AppError> {
    let query = req.uri().query().map(|q| format!("?{}", q)).unwrap_or_default();
    let url = format!("http://localhost:8320/clinic/patients/search{}", query);
    proxy_to(&url, req).await
}

pub async fn proxy_clinic_patient_history(
    Path(id): Path<String>,
    req: Request,
) -> Result<impl IntoResponse, AppError> {
    let query = req.uri().query().map(|q| format!("?{}", q)).unwrap_or_default();
    let url = format!("http://localhost:8320/clinic/patients/{}/history{}", id, query);
    proxy_to(&url, req).await
}

pub async fn proxy_clinic_open_visit(req: Request) -> Result<impl IntoResponse, AppError> {
    proxy_to("http://localhost:8320/clinic/visits", req).await
}

pub async fn proxy_clinic_vitals(
    Path(id): Path<String>,
    req: Request,
) -> Result<impl IntoResponse, AppError> {
    let url = format!("http://localhost:8320/clinic/visits/{}/vitals", id);
    proxy_to(&url, req).await
}

pub async fn proxy_clinic_consultation(
    Path(id): Path<String>,
    req: Request,
) -> Result<impl IntoResponse, AppError> {
    let url = format!("http://localhost:8320/clinic/visits/{}/consultation", id);
    proxy_to(&url, req).await
}

pub async fn proxy_clinic_request_labs(
    Path(id): Path<String>,
    req: Request,
) -> Result<impl IntoResponse, AppError> {
    let url = format!("http://localhost:8320/clinic/visits/{}/labs", id);
    proxy_to(&url, req).await
}

pub async fn proxy_clinic_lab_result(
    Path(id): Path<String>,
    req: Request,
) -> Result<impl IntoResponse, AppError> {
    let url = format!("http://localhost:8320/clinic/labs/{}/results", id);
    proxy_to(&url, req).await
}

pub async fn proxy_clinic_prescription(
    Path(id): Path<String>,
    req: Request,
) -> Result<impl IntoResponse, AppError> {
    let url = format!("http://localhost:8320/clinic/visits/{}/prescription", id);
    proxy_to(&url, req).await
}

pub async fn proxy_clinic_discharge(
    Path(id): Path<String>,
    req: Request,
) -> Result<impl IntoResponse, AppError> {
    let url = format!("http://localhost:8320/clinic/visits/{}/discharge", id);
    proxy_to(&url, req).await
}


// ── EXPENSE CLAIMS ────────────────────────────────────────────

pub async fn proxy_expense_create(req: Request) -> Result<impl IntoResponse, AppError> {
    proxy_to("http://localhost:8320/business/expense/claims", req).await
}

pub async fn proxy_expense_submit(
    Path(id): Path<String>,
    req: Request,
) -> Result<impl IntoResponse, AppError> {
    let url = format!("http://localhost:8320/business/expense/claims/{}/submit", id);
    proxy_to(&url, req).await
}

pub async fn proxy_expense_approve(
    Path(id): Path<String>,
    req: Request,
) -> Result<impl IntoResponse, AppError> {
    let url = format!("http://localhost:8320/business/expense/claims/{}/approve", id);
    proxy_to(&url, req).await
}

pub async fn proxy_expense_list(req: Request) -> Result<impl IntoResponse, AppError> {
    let query = req.uri().query().map(|q| format!("?{}", q)).unwrap_or_default();
    let url = format!("http://localhost:8320/business/expense/claims{}", query);
    proxy_to(&url, req).await
}

// ── OCR ───────────────────────────────────────────────────────

pub async fn proxy_ocr_process(req: Request) -> Result<impl IntoResponse, AppError> {
    proxy_to("http://localhost:8320/business/ocr/process", req).await
}

// ── BUDGETS ───────────────────────────────────────────────────

pub async fn proxy_budget_create(req: Request) -> Result<impl IntoResponse, AppError> {
    proxy_to("http://localhost:8320/business/budgets", req).await
}

pub async fn proxy_budget_activate(
    Path(id): Path<String>,
    req: Request,
) -> Result<impl IntoResponse, AppError> {
    let url = format!("http://localhost:8320/business/budgets/{}/activate", id);
    proxy_to(&url, req).await
}

pub async fn proxy_budget_vs_actual(
    Path(id): Path<String>,
    req: Request,
) -> Result<impl IntoResponse, AppError> {
    let query = req.uri().query().map(|q| format!("?{}", q)).unwrap_or_default();
    let url = format!("http://localhost:8320/business/budgets/{}/vs-actual{}", id, query);
    proxy_to(&url, req).await
}

// ── SUPPLIERS ─────────────────────────────────────────────────

pub async fn proxy_supplier_create(req: Request) -> Result<impl IntoResponse, AppError> {
    proxy_to("http://localhost:8320/business/suppliers", req).await
}

pub async fn proxy_supplier_invoice_create(req: Request) -> Result<impl IntoResponse, AppError> {
    proxy_to("http://localhost:8320/business/suppliers/invoices", req).await
}

pub async fn proxy_supplier_invoice_approve(
    Path(id): Path<String>,
    req: Request,
) -> Result<impl IntoResponse, AppError> {
    let url = format!("http://localhost:8320/business/suppliers/invoices/{}/approve", id);
    proxy_to(&url, req).await
}

pub async fn proxy_supplier_ap_aging(req: Request) -> Result<impl IntoResponse, AppError> {
    let query = req.uri().query().map(|q| format!("?{}", q)).unwrap_or_default();
    let url = format!("http://localhost:8320/business/suppliers/ap-aging{}", query);
    proxy_to(&url, req).await
}

// ── PAYMENT LINKS ─────────────────────────────────────────────

pub async fn proxy_payment_link_create(req: Request) -> Result<impl IntoResponse, AppError> {
    proxy_to("http://localhost:8320/business/payment-links", req).await
}

pub async fn proxy_payment_link_get(
    Path(code): Path<String>,
    req: Request,
) -> Result<impl IntoResponse, AppError> {
    let url = format!("http://localhost:8320/business/payment-links/{}", code);
    proxy_to(&url, req).await
}

pub async fn proxy_payment_link_list(req: Request) -> Result<impl IntoResponse, AppError> {
    let query = req.uri().query().map(|q| format!("?{}", q)).unwrap_or_default();
    let url = format!("http://localhost:8320/business/payment-links{}", query);
    proxy_to(&url, req).await
}

pub async fn proxy_payment_link_deactivate(
    Path(id): Path<String>,
    req: Request,
) -> Result<impl IntoResponse, AppError> {
    let query = req.uri().query().map(|q| format!("?{}", q)).unwrap_or_default();
    let url = format!("http://localhost:8320/business/payment-links/{}{}", id, query);
    proxy_to(&url, req).await
}

pub async fn proxy_payment_link_create_txn(
    Path(id): Path<String>,
    req: Request,
) -> Result<impl IntoResponse, AppError> {
    let url = format!("http://localhost:8320/business/payment-links/{}/transactions", id);
    proxy_to(&url, req).await
}

pub async fn proxy_payment_link_complete_txn(
    Path(id): Path<String>,
    req: Request,
) -> Result<impl IntoResponse, AppError> {
    let url = format!("http://localhost:8320/business/payment-links/transactions/{}/complete", id);
    proxy_to(&url, req).await
}

// ── SANDBOX ───────────────────────────────────────────────────

pub async fn proxy_sandbox_create(req: Request) -> Result<impl IntoResponse, AppError> {
    proxy_to("http://localhost:8320/business/sandbox", req).await
}

pub async fn proxy_sandbox_get(req: Request) -> Result<impl IntoResponse, AppError> {
    let query = req.uri().query().map(|q| format!("?{}", q)).unwrap_or_default();
    let url = format!("http://localhost:8320/business/sandbox{}", query);
    proxy_to(&url, req).await
}

pub async fn proxy_sandbox_reset(req: Request) -> Result<impl IntoResponse, AppError> {
    proxy_to("http://localhost:8320/business/sandbox/reset", req).await
}

// ── WEBHOOK SIMULATOR ─────────────────────────────────────────

pub async fn proxy_webhook_sim_create(req: Request) -> Result<impl IntoResponse, AppError> {
    proxy_to("http://localhost:8320/business/webhooks/simulator/events", req).await
}

pub async fn proxy_webhook_sim_deliver(
    Path(id): Path<String>,
    req: Request,
) -> Result<impl IntoResponse, AppError> {
    let url = format!("http://localhost:8320/business/webhooks/simulator/events/{}/deliver", id);
    proxy_to(&url, req).await
}

pub async fn proxy_webhook_sim_list(req: Request) -> Result<impl IntoResponse, AppError> {
    let query = req.uri().query().map(|q| format!("?{}", q)).unwrap_or_default();
    let url = format!("http://localhost:8320/business/webhooks/simulator/events{}", query);
    proxy_to(&url, req).await
}

// ── SESSION AUDIT ─────────────────────────────────────────────

pub async fn proxy_session_audit_log(req: Request) -> Result<impl IntoResponse, AppError> {
    proxy_to("http://localhost:8320/business/sessions/audit", req).await
}

pub async fn proxy_session_audit_get(req: Request) -> Result<impl IntoResponse, AppError> {
    let query = req.uri().query().map(|q| format!("?{}", q)).unwrap_or_default();
    let url = format!("http://localhost:8320/business/sessions/audit{}", query);
    proxy_to(&url, req).await
}

// ── DATA LINEAGE ──────────────────────────────────────────────

pub async fn proxy_data_lineage_record(req: Request) -> Result<impl IntoResponse, AppError> {
    proxy_to("http://localhost:8320/business/data-lineage", req).await
}

pub async fn proxy_data_lineage_trace(
    Path(id): Path<String>,
    req: Request,
) -> Result<impl IntoResponse, AppError> {
    let query = req.uri().query().map(|q| format!("?{}", q)).unwrap_or_default();
    let url = format!("http://localhost:8320/business/data-lineage/{}{}", id, query);
    proxy_to(&url, req).await
}

// ── A-45: SALES INVOICES, RECEIPTS, KRA VAT EXPORT ───────────────
// All go through proxy_to, so tenant_id is pinned to the caller's workspace and x-senti-user-id to the caller.
// Who may do what (issue, void, export) is enforced by middleware/require_workspace_role.rs before these run.

fn with_query(path: &str, req: &Request) -> String {
    let query = req.uri().query().map(|q| format!("?{}", q)).unwrap_or_default();
    format!("http://localhost:8320{}{}", path, query)
}

pub async fn proxy_invoice_create(req: Request) -> Result<impl IntoResponse, AppError> {
    proxy_to("http://localhost:8320/business/invoices", req).await
}

pub async fn proxy_invoice_list(req: Request) -> Result<impl IntoResponse, AppError> {
    let url = with_query("/business/invoices", &req);
    proxy_to(&url, req).await
}

pub async fn proxy_invoice_ar_aging(req: Request) -> Result<impl IntoResponse, AppError> {
    let url = with_query("/business/invoices/ar-aging", &req);
    proxy_to(&url, req).await
}

pub async fn proxy_invoice_get(Path(id): Path<uuid::Uuid>, req: Request) -> Result<impl IntoResponse, AppError> {
    let url = with_query(&format!("/business/invoices/{id}"), &req);
    proxy_to(&url, req).await
}

pub async fn proxy_invoice_issue(Path(id): Path<uuid::Uuid>, req: Request) -> Result<impl IntoResponse, AppError> {
    proxy_to(&format!("http://localhost:8320/business/invoices/{id}/issue"), req).await
}

pub async fn proxy_invoice_payment(Path(id): Path<uuid::Uuid>, req: Request) -> Result<impl IntoResponse, AppError> {
    proxy_to(&format!("http://localhost:8320/business/invoices/{id}/payments"), req).await
}

pub async fn proxy_invoice_void(Path(id): Path<uuid::Uuid>, req: Request) -> Result<impl IntoResponse, AppError> {
    proxy_to(&format!("http://localhost:8320/business/invoices/{id}/void"), req).await
}

pub async fn proxy_receipt_send(req: Request) -> Result<impl IntoResponse, AppError> {
    proxy_to("http://localhost:8320/business/receipts/send", req).await
}

pub async fn proxy_receipt_list(req: Request) -> Result<impl IntoResponse, AppError> {
    let url = with_query("/business/receipts", &req);
    proxy_to(&url, req).await
}

pub async fn proxy_kra_vat_summary(req: Request) -> Result<impl IntoResponse, AppError> {
    let url = with_query("/business/kra/vat-summary", &req);
    proxy_to(&url, req).await
}

pub async fn proxy_kra_vat_export(req: Request) -> Result<impl IntoResponse, AppError> {
    let url = with_query("/business/kra/vat-export", &req);
    proxy_to(&url, req).await
}
