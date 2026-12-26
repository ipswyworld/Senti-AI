// swarms/control_plane/src/api/agents_api.rs

use axum::{extract::{Path, Query, State}, http::StatusCode, response::IntoResponse, Json};
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::sync::Arc;
use uuid::Uuid;
use crate::boot::SentiAgentSystem;
use senti_agent_registry::definition::AgentCategory;

#[derive(Serialize)]
pub struct AgentSummary {
    pub key:          String,
    pub display_name: String,
    pub category:     String,
    pub department:   String,
    pub lifecycle:    String,
    pub status:       String,       // resident|idle|spawned|inactive
    pub is_active:    bool,
}

#[derive(Deserialize)]
pub struct ListAgentsQuery {
    pub category:   Option<String>,
    pub department: Option<String>,
    pub q:          Option<String>,
}

/// GET /api/v2/agents — full registry listing with live residency status
pub async fn list_agents(
    State(system): State<Arc<SentiAgentSystem>>,
    Query(q): Query<ListAgentsQuery>,
) -> impl IntoResponse {
    let mut defs = system.registry.all();

    if let Some(cat) = &q.category {
        defs.retain(|d| format!("{:?}", d.category).eq_ignore_ascii_case(cat));
    }
    if let Some(dept) = &q.department {
        defs.retain(|d| d.department.eq_ignore_ascii_case(dept));
    }
    if let Some(query) = &q.q {
        let ql = query.to_lowercase();
        defs.retain(|d| d.key.to_lowercase().contains(&ql) || d.display_name.to_lowercase().contains(&ql));
    }

    let summaries: Vec<AgentSummary> = defs.iter().map(|d| {
        let status = match d.category {
            // W23: "resident" = hydrated (it has been used); "idle" = known, hydrated on first use.
            AgentCategory::Team     => if system.team_swarm.get(&d.key).is_some() { "resident" }
                                       else if system.team_swarm.knows(&d.key) { "idle" } else { "inactive" },
            AgentCategory::Platform => if system.platform_swarm.get(&d.key).is_some() { "resident" }
                                       else if system.platform_swarm.knows(&d.key) { "idle" } else { "inactive" },
            AgentCategory::Customer => "idle", // spawned per-mission; see /missions for active instances
        };
        AgentSummary {
            key:          d.key.clone(),
            display_name: d.display_name.clone(),
            category:     format!("{:?}", d.category),
            department:   d.department.clone(),
            lifecycle:    format!("{:?}", d.lifecycle),
            status:       status.to_string(),
            is_active:    d.is_active,
        }
    }).collect();

    (StatusCode::OK, Json(json!({
        "agents": summaries,
        "total":  summaries.len(),
        "by_category": {
            "team":     system.registry.count_by_category(AgentCategory::Team),
            "platform": system.registry.count_by_category(AgentCategory::Platform),
            "customer": system.registry.count_by_category(AgentCategory::Customer),
        }
    }))).into_response()
}

/// GET /api/v2/agents/:key — full definition + live state for one agent
pub async fn get_agent(
    State(system): State<Arc<SentiAgentSystem>>,
    Path(key): Path<String>,
) -> impl IntoResponse {
    let def = match system.registry.get(&key) {
        Some(d) => d,
        None => return (StatusCode::NOT_FOUND, Json(json!({"error":"agent_not_found"}))).into_response(),
    };

    let (status, health) = match def.category {
        AgentCategory::Team => match system.team_swarm.get(&key) {
            Some(handle) => {
                let agent = handle.lock().await;
                ("resident", agent.health_snapshot())
            }
            None if system.team_swarm.knows(&key) => ("idle", json!({"note": "hydrated on first use (W23)"})),
            None => ("inactive", json!({})),
        },
        AgentCategory::Platform => match system.platform_swarm.get(&key) {
            Some(handle) => {
                let agent = handle.lock().await;
                ("resident", agent.health_snapshot())
            }
            None if system.platform_swarm.knows(&key) => ("idle", json!({"note": "hydrated on first use (W23)"})),
            None => ("inactive", json!({})),
        },
        AgentCategory::Customer => ("idle", json!({"note":"spawned per mission — see active mission instances"})),
    };

    (StatusCode::OK, Json(json!({
        "definition": def,
        "status":     status,
        "health":     health,
    }))).into_response()
}

/// GET /api/v2/swarms/status — Team/Platform residency + active Customer swarms
pub async fn swarm_status(
    State(system): State<Arc<SentiAgentSystem>>,
) -> impl IntoResponse {
    let team_count      = system.team_swarm.agents.len();
    let platform_count  = system.platform_swarm.agents.len();
    let active_missions = system.active_customer_swarms.len();

    let total_customer_agents_spawned: usize = system.active_customer_swarms
        .iter()
        .map(|entry| entry.value().agents.len())
        .sum();

    (StatusCode::OK, Json(json!({
        "team_swarm": {
            "status": "on_demand",          // W23: hydrated on first use, then cached
            "resident_agents": team_count,  // hydrated so far
            "known_agents": system.team_swarm.definitions.len(),
            "expected_agents": system.registry.count_by_category(AgentCategory::Team),
        },
        "platform_swarm": {
            "status": "on_demand",          // W23: hydrated on first use, then cached
            "resident_agents": platform_count,  // hydrated so far
            "known_agents": system.platform_swarm.definitions.len(),
            "expected_agents": system.registry.count_by_category(AgentCategory::Platform),
        },
        "customer_swarms": {
            "status": "mission_based",
            "active_missions": active_missions,
            "total_agents_spawned": total_customer_agents_spawned,
        }
    }))).into_response()
}

/// GET /api/v2/missions — currently active customer swarm instances
pub async fn list_active_missions(
    State(system): State<Arc<SentiAgentSystem>>,
) -> impl IntoResponse {
    let missions: Vec<_> = system.active_customer_swarms.iter().map(|entry| {
        let inst = entry.value();
        json!({
            "mission_id": inst.mission_id,
            "tenant_id":  inst.tenant_id,
            "agent_keys": inst.agents.iter().map(|a| a.key().clone()).collect::<Vec<_>>(),
            "agent_count": inst.agents.len(),
        })
    }).collect();

    (StatusCode::OK, Json(json!({ "active_missions": missions, "total": missions.len() }))).into_response()
}

#[derive(Deserialize)]
pub struct DispatchMissionRequest {
    pub tenant_id:     String,
    pub tenant_tier:   String,
    pub required_keys: Vec<String>,
}

/// POST /api/v2/missions/dispatch — manually dispatch a mission (also called internally by Mission Engine)
pub async fn dispatch_mission(
    State(system): State<Arc<SentiAgentSystem>>,
    Json(req): Json<DispatchMissionRequest>,
) -> impl IntoResponse {
    let mission_id = Uuid::new_v4();

    match system.spawn_customer_mission(mission_id, &req.tenant_id, &req.tenant_tier, &req.required_keys).await {
        Ok(instance) => {
            let spawned: Vec<String> = instance.agents.iter().map(|a| a.key().clone()).collect();
            system.active_customer_swarms.insert(mission_id, instance);
            (StatusCode::CREATED, Json(json!({
                "mission_id": mission_id,
                "spawned_agents": spawned,
            }))).into_response()
        }
        Err(e) => {
            let err_msg = e.to_string();
            (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"error": err_msg}))).into_response()
        }
    }
}

/// POST /api/v2/missions/:id/complete — tear down a customer swarm on mission completion
pub async fn complete_mission(
    State(system): State<Arc<SentiAgentSystem>>,
    Path(mission_id): Path<Uuid>,
) -> impl IntoResponse {
    if let Some((_, instance)) = system.active_customer_swarms.remove(&mission_id) {
        match senti_customer_swarms::builder::CustomerSwarmBuilder::teardown(instance).await {
            Ok(_)  => (StatusCode::OK, Json(json!({"mission_id": mission_id, "status":"torn_down"}))).into_response(),
            Err(e) => {
                let err_msg = e.to_string();
                (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"error": err_msg}))).into_response()
            }
        }
    } else {
        (StatusCode::NOT_FOUND, Json(json!({"error":"mission_not_found"}))).into_response()
    }
}

/// GET /api/v2/agents/departments — distinct departments for filter dropdown
pub async fn list_departments(
    State(system): State<Arc<SentiAgentSystem>>,
) -> impl IntoResponse {
    let mut depts: Vec<String> = system.registry.all().iter().map(|d| d.department.clone()).collect();
    depts.sort();
    depts.dedup();
    (StatusCode::OK, Json(json!({ "departments": depts }))).into_response()
}
