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

    let method = req.method().clone();
    let headers = req.headers().clone();
    let body_bytes = axum::body::to_bytes(req.into_body(), 50 * 1024 * 1024).await
        .map_err(|e| AppError::Validation(e.to_string()))?;
    
    forward_request(method, &url, headers, body_bytes).await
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
