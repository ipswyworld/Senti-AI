// core/api/src/knowledge_graph.rs
//
// Track 2 Wave 1.7: Knowledge Graph — first slice. Generic entity/
// relationship store + basic traversal (neighbors, bounded-depth path
// search), meant as the shared substrate World Model/Company Memory/
// Sentinel's graph engine/Superpacks build their specialized views on top
// of later, rather than each inventing a separate graph store.

use axum::extract::{State, Path, Query};
use axum::Json;
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use std::collections::{HashSet, VecDeque};
use crate::{AppState, error::AppError, auth::Claims};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Entity {
    pub entity_id:     Uuid,
    pub tenant_id:      String,
    pub entity_type:    String,
    pub name:           String,
    pub canonical_key:  Option<String>,
    pub properties:     serde_json::Value,
    pub source:         Option<String>,
    pub confidence:     f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Relationship {
    pub relationship_id:  Uuid,
    pub tenant_id:         String,
    pub from_entity_id:    Uuid,
    pub to_entity_id:      Uuid,
    pub relationship_type: String,
    pub properties:        serde_json::Value,
    pub source:            Option<String>,
    pub confidence:        f32,
}

#[derive(Debug, Deserialize)]
pub struct CreateEntityPayload {
    pub entity_type:   String,
    pub name:          String,
    pub canonical_key: Option<String>,
    pub properties:    Option<serde_json::Value>,
    pub source:        Option<String>,
    pub confidence:    Option<f32>,
}

/// Create an entity, or return the existing one if `canonical_key` already
/// resolves to a row within (tenant_id, entity_type) — dedup by natural
/// key rather than blindly creating duplicates every time the same
/// business/instrument/regulation gets mentioned again.
pub async fn create_entity(
    State(state): State<AppState>,
    claims: Claims,
    Json(payload): Json<CreateEntityPayload>,
) -> Result<Json<Entity>, AppError> {
    let tenant_id = claims.tenant_id.clone().unwrap_or_else(|| "personal".to_string());
    let properties = payload.properties.unwrap_or_else(|| serde_json::json!({}));
    let confidence = payload.confidence.unwrap_or(1.0);

    if let Some(ref key) = payload.canonical_key {
        if let Some(existing) = find_entity_by_canonical_key(&state, &tenant_id, &payload.entity_type, key).await? {
            return Ok(Json(existing));
        }
    }

    let entity_id = Uuid::new_v4();
    sqlx::query!(
        r#"INSERT INTO kg_entities (entity_id, tenant_id, entity_type, name, canonical_key, properties, source, confidence)
           VALUES ($1, $2, $3, $4, $5, $6, $7, $8)"#,
        entity_id, tenant_id, payload.entity_type, payload.name, payload.canonical_key,
        properties, payload.source, confidence,
    )
    .execute(&state.pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    Ok(Json(Entity {
        entity_id, tenant_id, entity_type: payload.entity_type, name: payload.name,
        canonical_key: payload.canonical_key, properties, source: payload.source, confidence,
    }))
}

async fn find_entity_by_canonical_key(
    state: &AppState, tenant_id: &str, entity_type: &str, canonical_key: &str,
) -> Result<Option<Entity>, AppError> {
    sqlx::query_as!(Entity,
        r#"SELECT entity_id, tenant_id, entity_type, name, canonical_key, properties, source,
                  confidence as "confidence: f32"
           FROM kg_entities WHERE tenant_id = $1 AND entity_type = $2 AND canonical_key = $3"#,
        tenant_id, entity_type, canonical_key,
    )
    .fetch_optional(&state.pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))
}

pub async fn get_entity(
    State(state): State<AppState>,
    claims: Claims,
    Path(entity_id): Path<Uuid>,
) -> Result<Json<Entity>, AppError> {
    let tenant_id = claims.tenant_id.clone().unwrap_or_else(|| "personal".to_string());
    let entity = sqlx::query_as!(Entity,
        r#"SELECT entity_id, tenant_id, entity_type, name, canonical_key, properties, source,
                  confidence as "confidence: f32"
           FROM kg_entities WHERE entity_id = $1 AND tenant_id = $2"#,
        entity_id, tenant_id,
    )
    .fetch_optional(&state.pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?
    .ok_or_else(|| AppError::NotFound(format!("Entity {} not found", entity_id)))?;

    Ok(Json(entity))
}

#[derive(Debug, Deserialize)]
pub struct CreateRelationshipPayload {
    pub from_entity_id:    Uuid,
    pub to_entity_id:      Uuid,
    pub relationship_type: String,
    pub properties:        Option<serde_json::Value>,
    pub source:            Option<String>,
    pub confidence:        Option<f32>,
}

pub async fn create_relationship(
    State(state): State<AppState>,
    claims: Claims,
    Json(payload): Json<CreateRelationshipPayload>,
) -> Result<Json<Relationship>, AppError> {
    let tenant_id = claims.tenant_id.clone().unwrap_or_else(|| "personal".to_string());
    let properties = payload.properties.unwrap_or_else(|| serde_json::json!({}));
    let confidence = payload.confidence.unwrap_or(1.0);
    let relationship_id = Uuid::new_v4();

    sqlx::query!(
        r#"INSERT INTO kg_relationships
               (relationship_id, tenant_id, from_entity_id, to_entity_id, relationship_type, properties, source, confidence)
           VALUES ($1, $2, $3, $4, $5, $6, $7, $8)"#,
        relationship_id, tenant_id, payload.from_entity_id, payload.to_entity_id,
        payload.relationship_type, properties, payload.source, confidence,
    )
    .execute(&state.pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    Ok(Json(Relationship {
        relationship_id, tenant_id, from_entity_id: payload.from_entity_id, to_entity_id: payload.to_entity_id,
        relationship_type: payload.relationship_type, properties, source: payload.source, confidence,
    }))
}

#[derive(Debug, Serialize)]
pub struct NeighborResult {
    pub relationship: Relationship,
    pub neighbor:      Entity,
    /// Direction relative to the queried entity — "outgoing" means the
    /// queried entity is `from_entity_id`, "incoming" means it's
    /// `to_entity_id`. Relationships aren't assumed symmetric (e.g.
    /// "employs" has a clear direction), so both are surfaced separately
    /// rather than silently collapsed into one undirected result.
    pub direction:     String,
}

#[derive(Debug, Deserialize)]
pub struct NeighborsQuery {
    pub relationship_type: Option<String>,
}

pub async fn get_neighbors(
    State(state): State<AppState>,
    claims: Claims,
    Path(entity_id): Path<Uuid>,
    Query(q): Query<NeighborsQuery>,
) -> Result<Json<Vec<NeighborResult>>, AppError> {
    let tenant_id = claims.tenant_id.clone().unwrap_or_else(|| "personal".to_string());
    let neighbors = fetch_neighbors(&state, &tenant_id, entity_id, q.relationship_type.as_deref()).await?;
    Ok(Json(neighbors))
}

async fn fetch_neighbors(
    state: &AppState, tenant_id: &str, entity_id: Uuid, relationship_type: Option<&str>,
) -> Result<Vec<NeighborResult>, AppError> {
    let outgoing = sqlx::query!(
        r#"SELECT r.relationship_id, r.tenant_id, r.from_entity_id, r.to_entity_id, r.relationship_type,
                  r.properties as rel_properties, r.source as rel_source, r.confidence as "rel_confidence: f32",
                  e.entity_id as neighbor_id, e.entity_type as neighbor_type, e.name as neighbor_name,
                  e.canonical_key as neighbor_canonical_key, e.properties as neighbor_properties,
                  e.source as neighbor_source, e.confidence as "neighbor_confidence: f32"
           FROM kg_relationships r
           JOIN kg_entities e ON e.entity_id = r.to_entity_id
           WHERE r.tenant_id = $1 AND r.from_entity_id = $2
             AND ($3::TEXT IS NULL OR r.relationship_type = $3)"#,
        tenant_id, entity_id, relationship_type,
    )
    .fetch_all(&state.pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    let mut results: Vec<NeighborResult> = outgoing.into_iter().map(|r| NeighborResult {
        relationship: Relationship {
            relationship_id: r.relationship_id, tenant_id: r.tenant_id.clone(),
            from_entity_id: r.from_entity_id, to_entity_id: r.to_entity_id,
            relationship_type: r.relationship_type, properties: r.rel_properties,
            source: r.rel_source, confidence: r.rel_confidence,
        },
        neighbor: Entity {
            entity_id: r.neighbor_id, tenant_id: r.tenant_id, entity_type: r.neighbor_type,
            name: r.neighbor_name, canonical_key: r.neighbor_canonical_key,
            properties: r.neighbor_properties, source: r.neighbor_source, confidence: r.neighbor_confidence,
        },
        direction: "outgoing".to_string(),
    }).collect();

    let incoming = sqlx::query!(
        r#"SELECT r.relationship_id, r.tenant_id, r.from_entity_id, r.to_entity_id, r.relationship_type,
                  r.properties as rel_properties, r.source as rel_source, r.confidence as "rel_confidence: f32",
                  e.entity_id as neighbor_id, e.entity_type as neighbor_type, e.name as neighbor_name,
                  e.canonical_key as neighbor_canonical_key, e.properties as neighbor_properties,
                  e.source as neighbor_source, e.confidence as "neighbor_confidence: f32"
           FROM kg_relationships r
           JOIN kg_entities e ON e.entity_id = r.from_entity_id
           WHERE r.tenant_id = $1 AND r.to_entity_id = $2
             AND ($3::TEXT IS NULL OR r.relationship_type = $3)"#,
        tenant_id, entity_id, relationship_type,
    )
    .fetch_all(&state.pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    results.extend(incoming.into_iter().map(|r| NeighborResult {
        relationship: Relationship {
            relationship_id: r.relationship_id, tenant_id: r.tenant_id.clone(),
            from_entity_id: r.from_entity_id, to_entity_id: r.to_entity_id,
            relationship_type: r.relationship_type, properties: r.rel_properties,
            source: r.rel_source, confidence: r.rel_confidence,
        },
        neighbor: Entity {
            entity_id: r.neighbor_id, tenant_id: r.tenant_id, entity_type: r.neighbor_type,
            name: r.neighbor_name, canonical_key: r.neighbor_canonical_key,
            properties: r.neighbor_properties, source: r.neighbor_source, confidence: r.neighbor_confidence,
        },
        direction: "incoming".to_string(),
    }));

    Ok(results)
}

#[derive(Debug, Deserialize)]
pub struct PathQuery {
    pub max_depth: Option<u32>,
}

/// Bounded-depth breadth-first search between two entities. Deliberately
/// simple (in-process BFS issuing one neighbor-fetch per frontier node,
/// not a single recursive-CTE query) — the graph is expected to be
/// modest-sized in this first slice, and a bounded max_depth (default 4)
/// keeps a pathological "no path exists" query from expanding the entire
/// graph before giving up.
pub async fn find_path(
    State(state): State<AppState>,
    claims: Claims,
    Path((from_id, to_id)): Path<(Uuid, Uuid)>,
    Query(q): Query<PathQuery>,
) -> Result<Json<Option<Vec<Uuid>>>, AppError> {
    let tenant_id = claims.tenant_id.clone().unwrap_or_else(|| "personal".to_string());
    let max_depth = q.max_depth.unwrap_or(4).min(8); // hard cap regardless of what's requested

    if from_id == to_id {
        return Ok(Json(Some(vec![from_id])));
    }

    let mut visited: HashSet<Uuid> = HashSet::from([from_id]);
    let mut frontier: VecDeque<(Uuid, Vec<Uuid>)> = VecDeque::from([(from_id, vec![from_id])]);
    let mut depth = 0;

    while !frontier.is_empty() && depth < max_depth {
        let mut next_frontier = VecDeque::new();
        while let Some((current, path)) = frontier.pop_front() {
            let neighbors = fetch_neighbors(&state, &tenant_id, current, None).await?;
            for n in neighbors {
                let neighbor_id = n.neighbor.entity_id;
                if neighbor_id == to_id {
                    let mut full_path = path.clone();
                    full_path.push(neighbor_id);
                    return Ok(Json(Some(full_path)));
                }
                if visited.insert(neighbor_id) {
                    let mut new_path = path.clone();
                    new_path.push(neighbor_id);
                    next_frontier.push_back((neighbor_id, new_path));
                }
            }
        }
        frontier = next_frontier;
        depth += 1;
    }

    Ok(Json(None))
}
