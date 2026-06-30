/// Senti MCP Server — port 9100
/// Exposes Senti's financial tools to MCP clients.
/// Claude Desktop, Cursor, and other agents can
/// call Senti's FEE and advisory tools directly.

use axum::{Router, routing::post, Json};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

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

async fn handle_mcp(Json(req): Json<McpRequest>) -> Json<McpResponse> {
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
            let args   = &params["arguments"];

            let output = dispatch_tool(name, args).await;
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
    use senti_core::fee::{paye, emi, tot, par, rates};

    let rate_set = rates::current();

    match name {
        "calculate_paye" => {
            let gross = args["gross_salary_kes"].as_f64().unwrap_or(0.0);
            let result = paye::calculate(gross, rate_set);
            paye::format_result(&result)
        }
        "calculate_loan_emi" => {
            let p = args["principal_kes"].as_f64().unwrap_or(0.0);
            let r = args["annual_rate_pct"].as_f64().unwrap_or(0.0);
            let n = args["months"].as_u64().unwrap_or(0) as u32;
            let result = emi::calculate(p, r, n);
            emi::format_result(&result)
        }
        "calculate_tot" => {
            let sales  = args["gross_sales_kes"].as_f64().unwrap_or(0.0);
            let result = tot::calculate(sales, rate_set.tot_rate);
            tot::format_result(&result)
        }
        "calculate_par" => {
            let overdue = args["overdue_balance_kes"].as_f64().unwrap_or(0.0);
            let total   = args["total_portfolio_kes"].as_f64().unwrap_or(0.0);
            let result  = par::calculate(overdue, total, rate_set.par_30_limit);
            result.message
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

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenvy::dotenv().ok();
    tracing_subscriber::fmt::init();

    let app = Router::new()
        .route("/mcp", post(handle_mcp));

    let addr = "0.0.0.0:9100";
    tracing::info!("Senti MCP Server on {}", addr);
    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app).await?;
    Ok(())
}
