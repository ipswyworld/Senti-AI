// backend/src/api/agent.rs
// Internal endpoints for Go agent communication
// Protected by X-Agent-Token — never exposed via public Nginx

use axum::{
    extract::{Query, State},
    http::{HeaderMap, StatusCode},
    response::IntoResponse,
    Json,
};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::{collections::HashMap, sync::Arc};
use tokio::sync::RwLock;
use chrono::{DateTime, Utc};
use uuid::Uuid;
use crate::AppState;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NodeRegistration {
    pub node_id: String,
    pub role:    String,
    pub os:      String,
    pub arch:    String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NodeHeartbeat {
    pub node_id:      String,
    pub role:         String,
    pub cpu_percent:  f64,
    pub mem_percent:  f64,
    pub disk_percent: f64,
    pub mem_used:     u64,
    pub mem_total:    u64,
    pub services:     Vec<ServiceStatus>,
    pub timestamp:    DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServiceStatus {
    pub name:       String,
    pub port:       i32,
    pub healthy:    bool,
    pub latency_ms: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PendingCommand {
    pub command_id: String,
    pub node_id:    String,
    pub action:     String,
    pub params:     HashMap<String, String>,
    pub issued_at:  DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CommandResult {
    pub command_id: String,
    pub node_id:    String,
    pub success:    bool,
    pub output:     String,
    pub error:      Option<String>,
}

/// In-memory node registry — in production back with Redis or DB
pub struct NodeRegistry {
    pub nodes:    RwLock<HashMap<String, NodeHeartbeat>>,
    pub commands: RwLock<HashMap<String, Vec<PendingCommand>>>,  // node_id → pending
    pub results:  RwLock<Vec<CommandResult>>,
}

impl NodeRegistry {
    pub fn new() -> Self {
        Self {
            nodes:    RwLock::new(HashMap::new()),
            commands: RwLock::new(HashMap::new()),
            results:  RwLock::new(Vec::new()),
        }
    }
}

pub type RegistryState = Arc<NodeRegistry>;

fn verify_agent_token(headers: &HeaderMap) -> bool {
    let expected = std::env::var("AGENT_TOKEN").unwrap_or_default();
    if expected.is_empty() {
        let is_dev = std::env::var("RUN_MODE").map(|v| v == "development").unwrap_or(false);
        if is_dev {
            return true;
        }
        tracing::error!("AGENT_TOKEN is empty in non-development environment — failing closed");
        return false;
    }

    headers
        .get("X-Agent-Token")
        .and_then(|v| v.to_str().ok())
        .map(|t| constant_time_eq(t.as_bytes(), expected.as_bytes()))
        .unwrap_or(false)
}

fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() { return false; }
    a.iter().zip(b.iter()).fold(0u8, |acc, (x, y)| acc | (x ^ y)) == 0
}

pub async fn register_node(
    State(state):  State<AppState>,
    headers:       HeaderMap,
    Json(reg):     Json<NodeRegistration>,
) -> impl axum::response::IntoResponse {
    let registry = &state.agent_registry;
    if !verify_agent_token(&headers) {
        return (StatusCode::UNAUTHORIZED, Json(json!({"error":"unauthorized"}))).into_response();
    }

    let heartbeat = NodeHeartbeat {
        node_id:      reg.node_id.clone(),
        role:         reg.role,
        cpu_percent:  0.0,
        mem_percent:  0.0,
        disk_percent: 0.0,
        mem_used:     0,
        mem_total:    0,
        services:     vec![],
        timestamp:    senti_chronos::Chronos.utc_now(),
    };

    registry.nodes.write().await.insert(reg.node_id.clone(), heartbeat);
    tracing::info!(node_id = %reg.node_id, "Node registered");

    (StatusCode::OK, Json(json!({"registered": true, "node_id": reg.node_id}))).into_response()
}

pub async fn receive_heartbeat(
    State(state): State<AppState>,
    headers:      HeaderMap,
    Json(beat):   Json<NodeHeartbeat>,
) -> impl axum::response::IntoResponse {
    let registry = &state.agent_registry;
    if !verify_agent_token(&headers) {
        return (StatusCode::UNAUTHORIZED, Json(json!({"error":"unauthorized"}))).into_response();
    }

    registry.nodes.write().await.insert(beat.node_id.clone(), beat);
    (StatusCode::OK, Json(json!({"received": true}))).into_response()
}

pub async fn get_pending_commands(
    State(state):  State<AppState>,
    headers:       HeaderMap,
    Query(params): Query<HashMap<String, String>>,
) -> impl axum::response::IntoResponse {
    let registry = &state.agent_registry;
    if !verify_agent_token(&headers) {
        return (StatusCode::UNAUTHORIZED, Json(json!({"error":"unauthorized"}))).into_response();
    }

    let node_id = params.get("node_id").cloned().unwrap_or_default();
    let mut commands = registry.commands.write().await;
    let pending = commands.remove(&node_id).unwrap_or_default();

    (StatusCode::OK, Json(pending)).into_response()
}

pub async fn receive_command_result(
    State(state): State<AppState>,
    headers:      HeaderMap,
    Json(result): Json<CommandResult>,
) -> impl axum::response::IntoResponse {
    let registry = &state.agent_registry;
    if !verify_agent_token(&headers) {
        return (StatusCode::UNAUTHORIZED, Json(json!({"error":"unauthorized"}))).into_response();
    }

    tracing::info!(
        command_id = %result.command_id,
        node_id    = %result.node_id,
        success    = %result.success,
        "Command result received"
    );

    registry.results.write().await.push(result);
    (StatusCode::OK, Json(json!({"received": true}))).into_response()
}

/// Dispatch a command to a specific node (called by superadmin UI)
pub async fn dispatch_command(
    State(state): State<AppState>,
    claims:       crate::auth::Claims,
    Json(body):   Json<Value>,
) -> impl axum::response::IntoResponse {
    let registry = &state.agent_registry;
    let node_id = body["node_id"].as_str().unwrap_or("").to_string();
    let action  = body["action"].as_str().unwrap_or("").to_string();

    if node_id.is_empty() || action.is_empty() {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({"error":"node_id and action required"})),
        ).into_response();
    }

    let params: HashMap<String, String> = body["params"]
        .as_object()
        .map(|m| m.iter().filter_map(|(k, v)| {
            v.as_str().map(|s| (k.clone(), s.to_string()))
        }).collect())
        .unwrap_or_default();

    let cmd = PendingCommand {
        command_id: Uuid::new_v4().to_string(),
        node_id:    node_id.clone(),
        action,
        params,
        issued_at:  senti_chronos::Chronos.utc_now(),
    };

    let command_id = cmd.command_id.clone();
    // Who queued a command for infrastructure: from the verified token, never from the request body.
    tracing::warn!(
        issued_by = %claims.sub, node = %cmd.node_id, action = %cmd.action, command_id = %command_id,
        "node command queued"
    );
    registry.commands.write().await
        .entry(node_id)
        .or_default()
        .push(cmd);

    (StatusCode::OK, Json(json!({"command_id": command_id, "status": "queued"}))).into_response()
}

/// Get all registered nodes with their latest health — for the superadmin UI
pub async fn list_nodes(
    State(state): State<AppState>,
) -> impl axum::response::IntoResponse {
    let registry = &state.agent_registry;
    let nodes = registry.nodes.read().await;
    let now   = senti_chronos::Chronos.utc_now();

    let node_list: Vec<Value> = nodes.values().map(|n| {
        let age_secs = (now - n.timestamp).num_seconds();
        let online   = age_secs < 60; // offline if no heartbeat for 60s

        json!({
            "node_id":      n.node_id,
            "role":         n.role,
            "online":       online,
            "last_seen_s":  age_secs,
            "cpu_percent":  n.cpu_percent,
            "mem_percent":  n.mem_percent,
            "disk_percent": n.disk_percent,
            "services":     n.services,
            "timestamp":    n.timestamp,
        })
    }).collect();

    let body = json!({
        "nodes": node_list,
        "total": node_list.len(),
    });

    // Real push for #214: NodeRegistry.tsx previously only learned about
    // node/service changes on its next 15s poll tick.
    super::ws::hub::publish_staff(super::ws::hub::UserEvent {
        event:   "nodes".to_string(),
        payload: body.clone(),
    });

    (StatusCode::OK, Json(body)).into_response()
}
