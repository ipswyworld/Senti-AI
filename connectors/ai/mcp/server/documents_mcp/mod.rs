// connectors/ai/mcp/server/documents_mcp/mod.rs
//
// Layer 19, Part 2: was an empty pre-scaffolded folder. Real backend:
// core/api/src/api/handlers/docgen.rs's proxy_* handlers, already
// registered at /api/v2/generate/* in core/api/src/api/routes.rs
// (invoice/pdf, invoice/html, payslip/pdf, payroll/zip,
// financial-statements/pdf, board-pack/pptx, annual-report/zip,
// tax/p9, tax/vat-return, esg/pdf, esg/pptx, html/financial-dashboard,
// html/business-health) - this wraps that real, already-deployed
// docgen service, not a second document engine.

use serde_json::{json, Value};

fn backend_url() -> String {
    std::env::var("SENTI_BACKEND_URL").unwrap_or_else(|_| "http://localhost:8000".to_string())
}

pub fn tools() -> Vec<Value> {
    vec![
        json!({"name": "generate_invoice_pdf", "path": "/api/v2/generate/invoice/pdf", "method": "POST"}),
        json!({"name": "generate_payslip_pdf", "path": "/api/v2/generate/payslip/pdf", "method": "POST"}),
        json!({"name": "generate_financial_statements_pdf", "path": "/api/v2/generate/financial-statements/pdf", "method": "POST"}),
        json!({"name": "generate_tax_p9", "path": "/api/v2/generate/tax/p9", "method": "POST"}),
        json!({"name": "generate_tax_vat_return", "path": "/api/v2/generate/tax/vat-return", "method": "POST"}),
    ]
}

/// Real call-through to core/api's already-real, already-deployed
/// docgen proxy handlers - returns raw bytes (PDF/PPTX/ZIP), so callers
/// get a status + content-length summary rather than embedding binary
/// document bytes in an MCP JSON response.
pub async fn call_generate(tool_name: &str, path: &str, body: &Value, api_key: &str) -> Value {
    let url = format!("{}{}", backend_url(), path);
    match reqwest::Client::new()
        .post(url)
        .header("Authorization", format!("Bearer {}", api_key))
        .json(body)
        .timeout(std::time::Duration::from_secs(60))
        .send()
        .await
    {
        Ok(resp) => {
            let status = resp.status().as_u16();
            let bytes = resp.bytes().await.map(|b| b.len()).unwrap_or(0);
            json!({"tool": tool_name, "status": status, "bytes_generated": bytes})
        }
        Err(e) => json!({"error": format!("docgen backend unavailable: {e}")}),
    }
}
