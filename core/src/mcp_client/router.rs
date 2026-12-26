// core/src/mcp_client/router.rs
// Routes a tool call to the correct external MCP server

use super::loader::McpTool;
use uuid::Uuid;

#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct McpToolCallResult {
    pub tool_name:   String,
    pub server_name: String,
    pub output:      serde_json::Value,
    pub latency_ms:  u64,
    pub success:     bool,
    pub error:       Option<String>,
}

/// Route a tool call to the correct external MCP server.
/// Called during the AI pipeline when it decides to use an MCP tool.
pub async fn call_mcp_tool(
    tool: &McpTool,
    arguments: serde_json::Value,
    pg: &sqlx::PgPool,
    conversation_id: Uuid,
    user_hash: &str,
) -> McpToolCallResult {
    let start = std::time::Instant::now();
    let tool_actual_name = tool.tool_name
        .split("__")
        .last()
        .unwrap_or(&tool.tool_name)
        .to_string();

    // O-6: nothing leaves unless the connection's data contract allows these fields.
    let terms = match super::contract::check(tool.connection_id, &arguments, pg).await {
        Ok(t) => t,
        Err(reason) => {
            return McpToolCallResult {
                tool_name:   tool.tool_name.clone(),
                server_name: tool.server_name.clone(),
                output:      serde_json::Value::Null,
                latency_ms:  start.elapsed().as_millis() as u64,
                success:     false,
                error:       Some(reason),
            };
        }
    };

    // Build JSON-RPC 2.0 request
    let mut rpc_request = serde_json::json!({
        "jsonrpc": "2.0",
        "method":  "tools/call",
        "id":      1,
        "params": {
            "name":      tool_actual_name,
            "arguments": arguments,
        }
    });
    if let Some(terms) = terms {
        rpc_request["params"]["_meta"] = serde_json::json!({ "ai.senti/data-contract": terms });
    }

    let ready = async {
        let client = super::egress::client_for(&tool.server_url, std::time::Duration::from_secs(30)).await?;
        let token = super::secret::open(tool.access_token.as_deref()).await.map_err(|e| e.to_string())?;
        Ok::<_, String>((client, token))
    };
    let (client, token) = match ready.await {
        Ok(v) => v,
        Err(reason) => {
            return McpToolCallResult {
                tool_name:   tool.tool_name.clone(),
                server_name: tool.server_name.clone(),
                output:      serde_json::Value::Null,
                latency_ms:  start.elapsed().as_millis() as u64,
                success:     false,
                error:       Some(reason),
            };
        }
    };

    // Build auth header
    let mut headers = reqwest::header::HeaderMap::new();
    headers.insert(
        reqwest::header::CONTENT_TYPE,
        "application/json".parse().expect("static content-type literal is always a valid HeaderValue"),
    );
    if let Some(token) = token {
        if let Ok(val) = format!("Bearer {}", token).parse() {
            headers.insert(reqwest::header::AUTHORIZATION, val);
        }
    }

    let result = client
        .post(&tool.server_url)
        .headers(headers)
        .json(&rpc_request)
        .send()
        .await;

    let latency_ms = start.elapsed().as_millis() as u64;

    let (output, success, error) = match result {
        Ok(resp) => {
            match resp.json::<serde_json::Value>().await {
                Ok(data) => {
                    let content = data["result"]["content"]
                        .as_array()
                        .and_then(|arr| arr.first())
                        .and_then(|c| c["text"].as_str())
                        .map(|s| serde_json::json!({"text": s}))
                        .unwrap_or(data["result"].clone());
                    (content, true, None)
                }
                Err(e) => (serde_json::json!({}), false, Some(e.to_string())),
            }
        }
        Err(e) => (serde_json::json!({}), false, Some(e.to_string())),
    };

    // Log the tool call
    let _ = sqlx::query(
        r#"INSERT INTO ai_tool_calls
           (conversation_id, user_hash, tool_source, tool_name, inputs, outputs, latency_ms, success, error_message)
           VALUES ($1, $2, 'mcp', $3, $4, $5, $6, $7, $8)"#,
    )
    .bind(conversation_id)
    .bind(user_hash)
    .bind(&tool.tool_name)
    .bind(&arguments)
    .bind(&output)
    .bind(latency_ms as i32)
    .bind(success)
    .bind(error.as_deref())
    .execute(pg)
    .await;

    McpToolCallResult {
        tool_name:   tool.tool_name.clone(),
        server_name: tool.server_name.clone(),
        output,
        latency_ms,
        success,
        error,
    }
}
