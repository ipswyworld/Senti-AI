// core/api/src/world_model.rs
//
// Track 2 Wave 3.18: World Model — entity/relationship graph first slice,
// built directly on Wave 1.7's kg_entities/kg_relationships (not a
// separate graph store — the whole point of consolidating the Knowledge
// Graph first was so World Model didn't need its own). What this adds on
// top of the generic KG: canonical, validated entity-type schemas for
// Senti's actual domain (business/person/tax_obligation/financial_
// instrument) instead of freeform properties, and transitive relationship
// inference (ownership/control chains) — the two things a "world model"
// needs beyond a bare graph store. Simulation/collective-intelligence
// sub-areas are explicitly out of scope here (LOW/MEDIUM in the backlog
// already).

use axum::extract::{State, Path};
use axum::Json;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use uuid::Uuid;
use std::collections::HashSet;
use crate::{AppState, error::AppError, auth::Claims};

/// Canonical entity types the World Model validates against — a narrower,
/// domain-specific subset of whatever freeform `entity_type` string
/// kg_entities otherwise allows. Adding a new canonical type is a code
/// change here, not a schema migration, since `kg_entities.entity_type`
/// is already just TEXT.
pub fn canonical_entity_schemas() -> Vec<(&'static str, Vec<&'static str>)> {
    vec![
        ("business", vec!["name", "kra_pin", "registration_number", "sector"]),
        ("person", vec!["name", "national_id", "role"]),
        ("tax_obligation", vec!["tax_type", "period", "amount_due", "due_date"]),
        ("financial_instrument", vec!["instrument_type", "issuer", "currency"]),
    ]
}

#[derive(Debug, Serialize)]
pub struct SchemaValidation {
    pub entity_type:      String,
    pub is_canonical:      bool,
    pub required_fields:   Vec<String>,
    pub missing_fields:    Vec<String>,
}

/// Validate an entity's properties against its canonical schema (if it
/// has one) before creation — a caller can still create a non-canonical
/// entity type (kg_entities itself doesn't restrict this), but gets a
/// clear signal about which required fields a *canonical* type expects,
/// rather than silently accepting an incomplete "business" record with
/// no kra_pin.
pub async fn validate_entity_schema(
    Path(entity_type): Path<String>,
    Json(properties): Json<Value>,
) -> Json<SchemaValidation> {
    let schemas = canonical_entity_schemas();
    let schema = schemas.iter().find(|(t, _)| *t == entity_type);

    let (is_canonical, required_fields) = match schema {
        Some((_, fields)) => (true, fields.iter().map(|s| s.to_string()).collect::<Vec<_>>()),
        None => (false, vec![]),
    };

    let missing_fields = required_fields.iter()
        .filter(|f| properties.get(f.as_str()).is_none())
        .cloned()
        .collect();

    Json(SchemaValidation { entity_type, is_canonical, required_fields, missing_fields })
}

#[derive(Debug, Serialize)]
pub struct InferredChain {
    pub path:              Vec<Uuid>,
    pub relationship_type: String,
}

/// Transitive closure over one relationship type starting from an entity
/// — e.g. "everything this business indirectly owns/controls," following
/// `owns`/`controls`-typed edges to arbitrary depth (bounded, same
/// pattern as `knowledge_graph::find_path`'s depth cap). This is the
/// "inference" World Model adds beyond a raw one-hop neighbor query.
pub async fn inferred_ownership_chain(
    State(state): State<AppState>,
    claims: Claims,
    Path((entity_id, relationship_type)): Path<(Uuid, String)>,
) -> Result<Json<Vec<InferredChain>>, AppError> {
    let tenant_id = claims.tenant_id.clone().unwrap_or_else(|| "personal".to_string());
    let max_depth = 6;

    let mut chains = Vec::new();
    let mut visited: HashSet<Uuid> = HashSet::from([entity_id]);
    let mut frontier: Vec<(Uuid, Vec<Uuid>)> = vec![(entity_id, vec![entity_id])];

    for _ in 0..max_depth {
        let mut next_frontier = Vec::new();
        for (current, path) in &frontier {
            let rows = sqlx::query!(
                r#"SELECT to_entity_id FROM kg_relationships
                   WHERE tenant_id = $1 AND from_entity_id = $2 AND relationship_type = $3"#,
                tenant_id, current, relationship_type,
            )
            .fetch_all(&state.pg)
            .await
            .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

            for row in rows {
                if visited.insert(row.to_entity_id) {
                    let mut new_path = path.clone();
                    new_path.push(row.to_entity_id);
                    chains.push(InferredChain { path: new_path.clone(), relationship_type: relationship_type.clone() });
                    next_frontier.push((row.to_entity_id, new_path));
                }
            }
        }
        if next_frontier.is_empty() {
            break;
        }
        frontier = next_frontier;
    }

    Ok(Json(chains))
}
