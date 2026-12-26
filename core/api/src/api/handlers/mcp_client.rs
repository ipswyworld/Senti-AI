// backend/src/api/handlers/mcp_client.rs

use axum::{
    extract::State,
    Json,
};
use crate::{AppState, error::AppError};
use crate::auth::extractor::AuthUser;

#[derive(Debug, serde::Deserialize)]
pub struct CallToolInput {
    pub server_name: String,
    pub tool_name:   String,
    pub arguments:   serde_json::Value,
}

pub async fn list_available_tools(
    State(state): State<AppState>,
    auth:         AuthUser,
) -> Result<Json<Vec<crate::mcp_client::loader::McpTool>>, AppError> {
    let mut tools = crate::mcp_client::loader::load_mcp_tools(
        &auth.user_hash,
        auth.tenant_id.as_deref(),
        &state.pg,
        &state.redis,
    ).await;
    // This list used to carry each connection's token to every member of the workspace.
    for tool in &mut tools {
        tool.access_token = None;
    }
    Ok(Json(tools))
}

pub async fn call_tool_direct(
    State(state): State<AppState>,
    auth:         AuthUser,
    Json(input):  Json<CallToolInput>,
) -> Result<Json<crate::mcp_client::router::McpToolCallResult>, AppError> {
    // 1. Load active tools to locate the target tool config
    let tools = crate::mcp_client::loader::load_mcp_tools(
        &auth.user_hash,
        auth.tenant_id.as_deref(),
        &state.pg,
        &state.redis,
    ).await;

    let tool = tools.into_iter().find(|t| t.tool_name == input.tool_name && t.server_name == input.server_name)
        .ok_or_else(|| AppError::NotFound(format!("MCP tool '{}' not found or inactive", input.tool_name)))?;

    // 2. Call the tool
    let result = crate::mcp_client::router::call_mcp_tool(
        &tool,
        input.arguments,
        &state.pg,
        uuid::Uuid::new_v4(),
        &auth.user_hash,
    ).await;

    Ok(Json(result))
}
