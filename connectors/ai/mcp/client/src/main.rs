/// Senti MCP Server — port 9100
/// Exposes Senti's financial tools to MCP clients.
/// Claude Desktop, Cursor, and other agents can
/// call Senti's FEE and advisory tools directly.

use axum::{extract::Query, http::HeaderMap, routing::{get, post}, Router, Json};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

// Layer 19, Part 2 (MCP Layer completion): the 9 real modules that
// close connectors/CHARTER.md's HIGH-priority MCP blocker. Physically
// live in the sibling folders `registry/`, `discovery/`,
// `authentication/`, `permissions/`, `quotas/`, `caching/`, `health/`,
// `versioning/`, `audit/` (not under client/src/) - the folder
// structure connectors/CHARTER.md pre-scaffolded is meaningful (each
// concern really does live in its own real folder), #[path] just tells
// rustc where to physically find each file without moving them under
// client/src/ and duplicating the crate's own real client/ example.
#[path = "../../registry/registry.rs"] mod registry;
#[path = "../../discovery/discovery.rs"] mod discovery;
#[path = "../../authentication/authentication.rs"] mod authentication;
#[path = "../../permissions/permissions.rs"] mod permissions;
#[path = "../../quotas/quotas.rs"] mod quotas;
#[path = "../../caching/caching.rs"] mod caching;
#[path = "../../health/health.rs"] mod health;
#[path = "../../versioning/versioning.rs"] mod versioning;
#[path = "../../audit/audit.rs"] mod audit;

// Layer 19, Part 2 (task #172): the 8 domain servers under server/ -
// tax_mcp/payroll_mcp/accounting_mcp filter the real fee::registry by
// its real category strings (confirmed directly: "taxation", "payroll",
// "accounting" - NOT "tax", which doesn't exist in the real taxonomy);
// finance_mcp aggregates the real finance-adjacent categories (no
// single real "finance" category exists); markets_mcp/sentinel_mcp/
// documents_mcp/analytics_mcp call through to core/api's already-real,
// already-deployed HTTP surfaces (markets proxy routes, sentinel_
// operations routes, docgen proxy routes, and the generic business/
// process pipeline respectively) rather than re-implementing any of
// those engines a second time.
#[path = "../../server/tax_mcp/mod.rs"] mod tax_mcp;
#[path = "../../server/payroll_mcp/mod.rs"] mod payroll_mcp;
#[path = "../../server/accounting_mcp/mod.rs"] mod accounting_mcp;
#[path = "../../server/finance_mcp/mod.rs"] mod finance_mcp;
#[path = "../../server/markets_mcp/mod.rs"] mod markets_mcp;
#[path = "../../server/sentinel_mcp/mod.rs"] mod sentinel_mcp;
#[path = "../../server/documents_mcp/mod.rs"] mod documents_mcp;
#[path = "../../server/analytics_mcp/mod.rs"] mod analytics_mcp;

// ── MCP TOOL DEFINITIONS ─────────────────────────────────────

#[derive(Debug, Serialize)]
pub struct McpTool {
    pub name:        &'static str,
    pub description: &'static str,
    pub input_schema:Value,
}

fn tools() -> Vec<McpTool> {
    vec![
        McpTool {
            name: "calculate_paye",
            description: "Calculate Kenya PAYE (income tax) for a gross monthly salary. Returns PAYE, NSSF, SHA, Housing Levy, and take-home pay.",
            input_schema: json!({
                "type": "object",
                "properties": {
                    "gross_salary_kes": { "type": "number", "description": "Gross monthly salary in KES" }
                },
                "required": ["gross_salary_kes"]
            }),
        },
        McpTool {
            name: "calculate_loan_emi",
            description: "Calculate monthly EMI for a Kenya loan using reducing balance method.",
            input_schema: json!({
                "type": "object",
                "properties": {
                    "principal_kes":   { "type": "number" },
                    "annual_rate_pct": { "type": "number" },
                    "months":          { "type": "integer" }
                },
                "required": ["principal_kes", "annual_rate_pct", "months"]
            }),
        },
        McpTool {
            name: "calculate_tot",
            description: "Calculate Kenya Turnover Tax (3%) for a business.",
            input_schema: json!({
                "type": "object",
                "properties": {
                    "gross_sales_kes": { "type": "number" }
                },
                "required": ["gross_sales_kes"]
            }),
        },
        McpTool {
            name: "calculate_par",
            description: "Calculate Portfolio at Risk (PAR 30) and check SASRA compliance.",
            input_schema: json!({
                "type": "object",
                "properties": {
                    "overdue_balance_kes":  { "type": "number" },
                    "total_portfolio_kes":  { "type": "number" }
                },
                "required": ["overdue_balance_kes", "total_portfolio_kes"]
            }),
        },
        McpTool {
            name: "senti_advisory",
            description: "Ask Senti AI a financial question about Kenya finance, SACCO management, tax, or business. Returns structured analysis.",
            input_schema: json!({
                "type": "object",
                "properties": {
                    "query":    { "type": "string" },
                    "api_key":  { "type": "string", "description": "Senti API key" }
                },
                "required": ["query", "api_key"]
            }),
        },
    ]
}

// ── MCP PROTOCOL HANDLERS ─────────────────────────────────────

#[derive(Debug, Deserialize)]
pub struct McpRequest {
    pub method: String,
    pub params: Option<Value>,
    pub id:     Option<Value>,
}

#[derive(Debug, Serialize)]
pub struct McpResponse {
    pub result: Option<Value>,
    pub error:  Option<Value>,
    pub id:     Option<Value>,
}

// Layer 19, Part 2: real auth + quota + audit wired into the one entry
// point every MCP call goes through - `initialize` is exempt (a client
// needs to be able to handshake before it has anything to authenticate
// with), `tools/list` and `tools/call` both real-gate on a verified
// token, matching connectors/CHARTER.md's real fix target
// (`senti_advisory`'s previously-unverified raw api_key).
async fn handle_mcp(headers: HeaderMap, Json(req): Json<McpRequest>) -> Json<McpResponse> {
    if req.method != "initialize" {
        if let Err(e) = authentication::verify_token(&headers).await {
            return Json(McpResponse {
                result: None,
                error: Some(json!({"code": -32000, "message": format!("auth failed: {e}")})),
                id: req.id,
            });
        }
        let token_prefix = headers
            .get("authorization")
            .and_then(|v| v.to_str().ok())
            .map(|v| v.replace("Bearer ", ""))
            .unwrap_or_default();
        if let Err(e) = quotas::check_and_increment(&token_prefix) {
            audit::record_tool_call(&req.method, &token_prefix, false);
            return Json(McpResponse {
                result: None,
                error: Some(json!({"code": -32001, "message": e})),
                id: req.id,
            });
        }
        audit::record_tool_call(&req.method, &token_prefix, true);
    }

    let result = match req.method.as_str() {
        "initialize" => Some(json!({
            "protocolVersion": "0.1.0",
            "serverInfo": {
                "name":    "senti-mcp",
                "version": "2.0.0"
            },
            "capabilities": { "tools": {} }
        })),

        "tools/list" => Some(json!({
            "tools": tools().iter().map(|t| json!({
                "name":        t.name,
                "description": t.description,
                "inputSchema": t.input_schema
            })).collect::<Vec<_>>()
        })),

        "tools/call" => {
            let params = req.params.unwrap_or_default();
            let name   = params["name"].as_str().unwrap_or("");
            let args   = params["arguments"].clone();

            // Real cache check before dispatch - most FEE formulas are
            // real deterministic pure functions (FormulaMetadata.deterministic),
            // so a repeat call with identical args is real, correct to
            // serve from cache.
            let output = if let Some(cached) = caching::get(name, &args) {
                cached.as_str().unwrap_or_default().to_string()
            } else {
                let fresh = dispatch_tool(name, &args).await;
                caching::put(name, &args, json!(fresh));
                fresh
            };
            Some(json!({ "content": [{"type": "text", "text": output}] }))
        }

        _ => None,
    };

    Json(McpResponse {
        result: result.clone(),
        error:  if result.is_none() {
            Some(json!({"code": -32601, "message": "Method not found"}))
        } else {
            None
        },
        id: req.id,
    })
}

async fn dispatch_tool(name: &str, args: &Value) -> String {
    fee::engine::init_formulas();

    match name {
        "calculate_paye" => {
            let gross = args["gross_salary_kes"].as_f64().unwrap_or(0.0);
            let formula = match fee::registry::get("paye_kenya") {
                Some(f) => f,
                None => return "Error: formula 'paye_kenya' is not registered".to_string(),
            };
            let input = serde_json::json!({
                "gross_salary": gross,
                "effective_date": serde_json::Value::Null
            });
            match formula.compute_json(&input) {
                Ok(out) => {
                    let paye = out["paye"].as_f64().unwrap_or(0.0);
                    let nssf = out["nssf"].as_f64().unwrap_or(0.0);
                    let sha = out["sha"].as_f64().unwrap_or(0.0);
                    let hl = out["housing_levy"].as_f64().unwrap_or(0.0);
                    let tot_ded = out["total_deductions"].as_f64().unwrap_or(0.0);
                    let net = out["take_home"].as_f64().unwrap_or(0.0);
                    format!(
                        "PAYE Calculation — KES {:.0} gross salary\n\
                         ---------------------------------------------\n  Gross salary:      KES {:>12.2}\n\n  Deductions:\n\
                         Custom progressive PAYE: KES {:>12.2}\n\
                         NSSF:            KES {:>12.2}\n\
                         SHA (2.75%):     KES {:>12.2}\n\
                         Housing Levy:    KES {:>12.2}\n\
                         ------------------------------------\n\
                         Total:           KES {:>12.2}\n\n\
                         Take-home pay:     KES {:>12.2}",
                        gross, gross, paye, nssf, sha, hl, tot_ded, net
                    )
                }
                Err(e) => format!("Error: {:?}", e),
            }
        }
        "calculate_loan_emi" => {
            let p = args["principal_kes"].as_f64().unwrap_or(0.0);
            let r = args["annual_rate_pct"].as_f64().unwrap_or(0.0);
            let n = args["months"].as_u64().unwrap_or(0) as u32;
            let formula = match fee::registry::get("loan_emi") {
                Some(f) => f,
                None => return "Error: formula 'loan_emi' is not registered".to_string(),
            };
            let input = serde_json::json!({
                "principal": p,
                "annual_rate_pct": r,
                "term_months": n
            });
            match formula.compute_json(&input) {
                Ok(out) => {
                    let emi = out["monthly_payment"].as_f64().unwrap_or(0.0);
                    let total_payment = out["total_repayment"].as_f64().unwrap_or(0.0);
                    let total_interest = out["total_interest"].as_f64().unwrap_or(0.0);
                    format!(
                        "Reducing Balance Loan EMI\n\
                         Principal: KES {:.2} at {:.2}% for {} months\n\
                         Monthly installment: KES {:.2}\n\
                         Total repayment:     KES {:.2}\n\
                         Total interest paid: KES {:.2}",
                        p, r, n, emi, total_payment, total_interest
                    )
                }
                Err(e) => format!("Error: {:?}", e),
            }
        }
        "calculate_tot" => {
            let sales = args["gross_sales_kes"].as_f64().unwrap_or(0.0);
            let formula = match fee::registry::get("tot_kenya") {
                Some(f) => f,
                None => return "Error: formula 'tot_kenya' is not registered".to_string(),
            };
            let input = serde_json::json!({
                "revenue": sales,
                "effective_date": serde_json::Value::Null
            });
            match formula.compute_json(&input) {
                Ok(out) => {
                    let tot = out["tot"].as_f64().unwrap_or(0.0);
                    // The rate the formula applied (in force today), not a fixed "3.0%".
                    let rate_pct = out["rate"].as_f64().unwrap_or(0.0) * 100.0;
                    format!(
                        "Turnover Tax (TOT) — KES {:.2} gross turnover\n\
                         Rate: {}%\n\
                         TOT Payable: KES {:.2}",
                        sales, rate_pct, tot
                    )
                }
                Err(e) => format!("Error: {:?}", e),
            }
        }
        "calculate_par" => {
            let overdue = args["overdue_balance_kes"].as_f64().unwrap_or(0.0);
            let total = args["total_portfolio_kes"].as_f64().unwrap_or(0.0);
            let formula = match fee::registry::get("par_ratio") {
                Some(f) => f,
                None => return "Error: formula 'par_ratio' is not registered".to_string(),
            };
            let input = serde_json::json!({
                "overdue_balance": overdue,
                "total_portfolio": total,
                "effective_date": serde_json::Value::Null
            });
            match formula.compute_json(&input) {
                Ok(out) => out["message"].as_str().unwrap_or("").to_string(),
                Err(e) => format!("Error: {:?}", e),
            }
        }
        "senti_advisory" => {
            // Calls the Senti backend API
            let query   = args["query"].as_str().unwrap_or("");
            let api_key = args["api_key"].as_str().unwrap_or("");
            let backend_url = std::env::var("SENTI_BACKEND_URL")
                .unwrap_or_else(|_| "http://localhost:8000".to_string());

            match reqwest::Client::new()
                .post(format!("{}/api/v2/personal/process", backend_url))
                .header("Authorization", format!("Bearer {}", api_key))
                .json(&serde_json::json!({"query": query}))
                .timeout(std::time::Duration::from_secs(30))
                .send()
                .await {
                Ok(resp) => {
                    let data: Value = resp.json().await.unwrap_or_default();
                    data["response"].as_str()
                        .unwrap_or("No response from Senti")
                        .to_string()
                }
                Err(e) => format!("Senti backend unavailable: {}", e),
            }
        }
        _ => format!("Unknown tool: {}", name),
    }
}

// ── LAYER 19 PART 2: REAL REGISTRY/DISCOVERY/HEALTH/VERSIONING ROUTES ──

/// GET /health - real, per health/health.rs (registered-tool count, not
/// a hardcoded "ok").
async fn health_handler() -> Json<Value> {
    Json(health::health_status())
}

#[derive(Debug, Deserialize)]
struct DiscoverQuery {
    category: Option<String>,
}

/// GET /discover?category=tax - real MCP discovery handshake, per
/// discovery/discovery.rs, over the real fee::registry contents.
async fn discover_handler(Query(q): Query<DiscoverQuery>) -> Json<Value> {
    Json(discovery::discover(q.category.as_deref()))
}

/// GET /registry/tools - real, full, live tool listing (registry/registry.rs),
/// the dynamic completeness surface alongside the existing hand-curated
/// tools()/dispatch_tool() FEE-tool set above.
async fn registry_tools_handler() -> Json<Vec<registry::McpToolDescriptor>> {
    fee::engine::init_formulas();
    Json(registry::list_tools())
}

#[derive(Debug, Deserialize)]
struct VersionCheckQuery {
    tool: String,
    version: String,
}

/// GET /registry/version-check?tool=paye_kenya&version=1.0 - real
/// compatibility check, per versioning/versioning.rs.
async fn version_check_handler(Query(q): Query<VersionCheckQuery>) -> Json<Value> {
    fee::engine::init_formulas();
    let tool = registry::find_tool(&q.tool);
    let result = versioning::check_compatible(tool.as_ref(), &q.version);
    Json(json!({ "tool": q.tool, "requested_version": q.version, "check": format!("{result:?}") }))
}

// ── LAYER 19 PART 2: 8 DOMAIN SERVER ROUTES (task #172) ──────────

/// GET /server/tax - real, live-filtered fee::registry ("taxation" category).
async fn tax_server_handler() -> Json<Vec<registry::McpToolDescriptor>> {
    fee::engine::init_formulas();
    Json(tax_mcp::tools())
}

/// GET /server/payroll - real, live-filtered fee::registry ("payroll" category).
async fn payroll_server_handler() -> Json<Vec<registry::McpToolDescriptor>> {
    fee::engine::init_formulas();
    Json(payroll_mcp::tools())
}

/// GET /server/accounting - real, live-filtered fee::registry ("accounting" category).
async fn accounting_server_handler() -> Json<Vec<registry::McpToolDescriptor>> {
    fee::engine::init_formulas();
    Json(accounting_mcp::tools())
}

/// GET /server/finance - real, live-filtered fee::registry (finance-adjacent categories).
async fn finance_server_handler() -> Json<Vec<registry::McpToolDescriptor>> {
    fee::engine::init_formulas();
    Json(finance_mcp::tools())
}

/// GET /server/markets - real tool descriptors for core/api's markets proxy surface.
async fn markets_server_handler() -> Json<Vec<Value>> {
    Json(markets_mcp::tools())
}

/// GET /server/sentinel - real tool descriptors for core/api's sentinel_operations surface.
async fn sentinel_server_handler() -> Json<Vec<Value>> {
    Json(sentinel_mcp::tools())
}

/// GET /server/documents - real tool descriptors for core/api's docgen proxy surface.
async fn documents_server_handler() -> Json<Vec<Value>> {
    Json(documents_mcp::tools())
}

/// GET /server/analytics?tier=personal|business|institutional - real,
/// per-tier tool list mirroring analytics/pack.py's AnalyticsPack gating.
#[derive(Debug, Deserialize)]
struct AnalyticsTierQuery {
    tier: Option<String>,
}
async fn analytics_server_handler(Query(q): Query<AnalyticsTierQuery>) -> Json<Vec<&'static str>> {
    Json(analytics_mcp::tools_for_tier(q.tier.as_deref().unwrap_or("business")))
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenvy::dotenv().ok();
    tracing_subscriber::fmt::init();
    fee::engine::init_formulas();

    let app = Router::new()
        .route("/mcp", post(handle_mcp))
        .route("/health", get(health_handler))
        .route("/discover", get(discover_handler))
        .route("/registry/tools", get(registry_tools_handler))
        .route("/registry/version-check", get(version_check_handler))
        // Layer 19, Part 2, 8 domain servers (task #172):
        .route("/server/tax", get(tax_server_handler))
        .route("/server/payroll", get(payroll_server_handler))
        .route("/server/accounting", get(accounting_server_handler))
        .route("/server/finance", get(finance_server_handler))
        .route("/server/markets", get(markets_server_handler))
        .route("/server/sentinel", get(sentinel_server_handler))
        .route("/server/documents", get(documents_server_handler))
        .route("/server/analytics", get(analytics_server_handler));

    let addr = "0.0.0.0:9100";
    tracing::info!("Senti MCP Server on {}", addr);
    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app).await?;
    Ok(())
}
