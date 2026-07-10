// core/api/src/digital_twin.rs
//
// Track 2 [AI/LLM Infrastructure] #53 — HTTP surface over
// senti_core::digital_twin's real what-if projection engine. Stateless
// (pure computation over caller-supplied state + scenarios), so no
// database dependency — a caller passes the numbers, gets a real
// projection back, same request-response shape as decision_engine_api.rs.

use axum::Json;
use serde::Deserialize;
use senti_core::digital_twin::{FinancialState, ScenarioLever, ProjectionResult, compare_scenarios};

#[derive(Debug, Deserialize)]
pub struct ProjectPayload {
    pub state:      FinancialState,
    pub scenarios:  Vec<ScenarioLever>,
    #[serde(default = "default_periods")]
    pub periods:     u32,
}

fn default_periods() -> u32 { 12 }

pub async fn project_scenarios(Json(payload): Json<ProjectPayload>) -> Json<Vec<ProjectionResult>> {
    let periods = payload.periods.clamp(1, 120); // same 120-month cap fee::monte_carlo already uses
    Json(compare_scenarios(&payload.state, &payload.scenarios, periods))
}
