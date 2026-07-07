// swarms/control_plane/src/routes_agents.rs
// Route registration — add to main router

use axum::routing::{get, post};
use axum::Router;
use crate::api::agents_api::*;
use std::sync::Arc;
use crate::boot::SentiAgentSystem;

pub fn agent_control_routes() -> Router<Arc<SentiAgentSystem>> {
    Router::new()
        .route("/api/v2/agents",              get(list_agents))
        .route("/api/v2/agents/departments",  get(list_departments))
        .route("/api/v2/agents/:key",         get(get_agent))
        .route("/api/v2/swarms/status",       get(swarm_status))
        .route("/api/v2/missions",            get(list_active_missions))
        .route("/api/v2/missions/dispatch",   post(dispatch_mission))
        .route("/api/v2/missions/:id/complete", post(complete_mission))
}
