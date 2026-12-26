// core/src/mcp_client/loader.rs
// Loads active MCP tool schemas for a user/tenant at conversation start

use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use uuid::Uuid;
use deadpool_redis::redis;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct McpTool {
    pub connection_id: Uuid,
    pub server_name:   String,
    pub server_url:    String,
    pub tool_name:     String,
    pub description:   String,
    pub input_schema:  serde_json::Value,
    pub auth_type:     String,
    /// Sealed (secret.rs); opened only when a request is sent.
    pub access_token:  Option<String>,
}

/// Load all active MCP tools available for a user/tenant.
/// Called once at the start of each conversation.
/// Results cached in Redis for 5 minutes.
pub async fn load_mcp_tools(
    user_hash: &str,
    tenant_id: Option<&str>,
    pg:        &PgPool,
    redis:     &deadpool_redis::Pool,
) -> Vec<McpTool> {
    let cache_key = format!("mcptools:{}:{}", user_hash, tenant_id.unwrap_or(""));

    // Redis cache
    if let Ok(mut conn) = redis.get().await {
        if let Ok(Some(cached)) = redis::cmd("GET")
            .arg(&cache_key)
            .query_async::<_, Option<String>>(&mut conn).await {
            if let Ok(tools) = serde_json::from_str::<Vec<McpTool>>(&cached) {
                return tools;
            }
        }
    }

    // Load from DB
    let connections = sqlx::query(
        r#"SELECT connection_id, server_name, server_url, auth_type,
                  access_token, discovered_tools
           FROM mcp_connections
           WHERE (user_hash = $1 OR tenant_id = $2)
             AND is_active = TRUE"#,
    )
    .bind(user_hash)
    .bind(tenant_id)
    .fetch_all(pg)
    .await
    .unwrap_or_default();

    let mut all_tools = vec![];
    for row in connections {
        use sqlx::Row;
        let connection_id: Uuid = row.get("connection_id");
        let server_name: String = row.get("server_name");
        let server_url: String = row.get("server_url");
        let auth_type: String = row.get("auth_type");
        let access_token: Option<String> = row.get("access_token");
        let discovered_tools: serde_json::Value = row.get("discovered_tools");

        // Track 2 Wave 1.8: exclude anything explicitly disabled via
        // `mcp_tool_permissions` — previously every discovered tool on an
        // active connection was unconditionally available, with no way to
        // turn off one problematic tool without disabling the whole
        // connection.
        let disabled = super::permissions::disabled_tools(connection_id, pg)
            .await
            .unwrap_or_default();

        let tools = discovered_tools
            .as_array()
            .cloned()
            .unwrap_or_default();

        for tool_schema in tools {
            if let (Some(name), Some(desc)) = (
                tool_schema["name"].as_str(),
                tool_schema["description"].as_str()
            ) {
                if disabled.iter().any(|d| d == name) {
                    continue;
                }
                all_tools.push(McpTool {
                    connection_id,
                    server_name:   server_name.clone(),
                    server_url:    server_url.clone(),
                    tool_name:     format!("mcp__{}__{}", server_name.to_lowercase().replace(" ", "_"), name),
                    description:   format!("[{}] {}", server_name, desc),
                    input_schema:  tool_schema["inputSchema"].clone(),
                    auth_type:     auth_type.clone(),
                    access_token:  access_token.clone(),
                });
            }
        }
    }

    // Cache for 5 min
    if let Ok(mut redis_conn) = redis.get().await {
        if let Ok(json) = serde_json::to_string(&all_tools) {
            let _: () = redis::cmd("SETEX")
                .arg(&cache_key).arg(300).arg(json)
                .query_async(&mut redis_conn).await.unwrap_or(());
        }
    }

    all_tools
}
