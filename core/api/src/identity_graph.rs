// core/api/src/identity_graph.rs
//
// Track 2 [AI/LLM Infrastructure] #61 — HTTP + persistence layer over
// senti_core::identity_graph's real matching logic. Honest scope: the
// candidate-comparison scan below is O(n) over a tenant's existing
// identity_records (bounded to the most recent 500 per tenant to keep
// this reachable without an index-backed blocking/pre-filter step,
// which real large-scale identity resolution systems use but which
// this first slice deliberately doesn't build - documented here rather
// than silently degrading at scale).

use axum::extract::{State, Path};
use axum::Json;
use uuid::Uuid;
use senti_core::identity_graph::{IdentityRecord, MatchStrength, match_records};
use crate::{AppState, error::AppError, auth::Claims};
use sqlx::Row;

#[derive(Debug, serde::Serialize)]
pub struct ResolveResult {
    pub record_id:        Uuid,
    pub cluster_id:          Option<Uuid>,
    pub match_strength:         String,
    pub matched_against_record_id: Option<Uuid>,
    pub needs_review:                 bool,
}

/// The real resolution step: given a new raw identity record, compares
/// it against the tenant's existing records via the real matching
/// logic, and either attaches it to an existing cluster (exact match),
/// flags it for human review alongside its best fuzzy candidate, or
/// creates a brand new cluster.
pub async fn resolve(
    State(state): State<AppState>,
    claims: Claims,
    Json(payload): Json<IdentityRecord>,
) -> Result<Json<ResolveResult>, AppError> {
    let tenant_id = claims.tenant_id.clone().unwrap_or_else(|| "personal".to_string());

    let candidates = sqlx::query(
        r#"SELECT record_id, cluster_id, full_name, phone, national_id, kra_pin, email
           FROM identity_records WHERE tenant_id = $1 ORDER BY created_at DESC LIMIT 500"#,
    )
    .bind(&tenant_id)
    .fetch_all(&state.pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    let mut best_exact: Option<(Uuid, Option<Uuid>, String)> = None;
    let mut best_fuzzy: Option<(Uuid, f64)> = None;

    for row in &candidates {
        let candidate = IdentityRecord {
            source_system: String::new(), source_ref: String::new(),
            full_name: row.get("full_name"), phone: row.get("phone"),
            national_id: row.get("national_id"), kra_pin: row.get("kra_pin"), email: row.get("email"),
        };
        match match_records(&payload, &candidate) {
            MatchStrength::Exact { matched_on } => {
                best_exact = Some((row.get("record_id"), row.get("cluster_id"), matched_on));
                break; // an exact match is decisive - no need to keep scanning
            }
            MatchStrength::Fuzzy { name_similarity } => {
                if best_fuzzy.as_ref().map(|(_, s)| name_similarity > *s).unwrap_or(true) {
                    best_fuzzy = Some((row.get("record_id"), name_similarity));
                }
            }
            MatchStrength::NoMatch => {}
        }
    }

    let record_id = Uuid::new_v4();
    let (cluster_id, match_strength, matched_against, needs_review) = if let Some((matched_id, existing_cluster, matched_on)) = best_exact {
        // Attach to the matched record's cluster - creating one first
        // if that record somehow predates cluster tracking.
        let cluster_id = match existing_cluster {
            Some(c) => c,
            None => {
                let new_cluster = Uuid::new_v4();
                sqlx::query(
                    "INSERT INTO identity_clusters (cluster_id, tenant_id, display_name) VALUES ($1, $2, $3)",
                )
                .bind(new_cluster)
                .bind(&tenant_id)
                .bind(&payload.full_name)
                .execute(&state.pg)
                .await
                .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

                sqlx::query("UPDATE identity_records SET cluster_id = $1 WHERE record_id = $2")
                    .bind(new_cluster)
                    .bind(matched_id)
                    .execute(&state.pg)
                    .await
                    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;
                new_cluster
            }
        };
        (Some(cluster_id), format!("exact_{}", matched_on), Some(matched_id), false)
    } else if let Some((matched_id, _similarity)) = best_fuzzy {
        (None, "fuzzy_name".to_string(), Some(matched_id), true)
    } else {
        let new_cluster = Uuid::new_v4();
        sqlx::query(
            "INSERT INTO identity_clusters (cluster_id, tenant_id, display_name) VALUES ($1, $2, $3)",
        )
        .bind(new_cluster)
        .bind(&tenant_id)
        .bind(&payload.full_name)
        .execute(&state.pg)
        .await
        .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;
        (Some(new_cluster), "new_cluster".to_string(), None, false)
    };

    sqlx::query(
        r#"INSERT INTO identity_records
               (record_id, tenant_id, cluster_id, source_system, source_ref, full_name, phone, national_id, kra_pin, email, match_strength, matched_against_record_id, needs_review)
           VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13)"#,
    )
    .bind(record_id)
    .bind(&tenant_id)
    .bind(cluster_id)
    .bind(&payload.source_system)
    .bind(&payload.source_ref)
    .bind(&payload.full_name)
    .bind(&payload.phone)
    .bind(&payload.national_id)
    .bind(&payload.kra_pin)
    .bind(&payload.email)
    .bind(&match_strength)
    .bind(matched_against)
    .bind(needs_review)
    .execute(&state.pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    Ok(Json(ResolveResult {
        record_id, cluster_id, match_strength, matched_against_record_id: matched_against, needs_review,
    }))
}

#[derive(Debug, serde::Serialize)]
pub struct ClusterRecord {
    pub record_id:      Uuid,
    pub source_system:    String,
    pub source_ref:         String,
    pub full_name:            Option<String>,
}

pub async fn get_cluster(
    State(state): State<AppState>,
    claims: Claims,
    Path(cluster_id): Path<Uuid>,
) -> Result<Json<Vec<ClusterRecord>>, AppError> {
    let tenant_id = claims.tenant_id.clone().unwrap_or_else(|| "personal".to_string());
    let rows = sqlx::query(
        r#"SELECT record_id, source_system, source_ref, full_name
           FROM identity_records WHERE tenant_id = $1 AND cluster_id = $2 ORDER BY created_at"#,
    )
    .bind(&tenant_id)
    .bind(cluster_id)
    .fetch_all(&state.pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    Ok(Json(rows.into_iter().map(|r| ClusterRecord {
        record_id: r.get("record_id"),
        source_system: r.get("source_system"),
        source_ref: r.get("source_ref"),
        full_name: r.get("full_name"),
    }).collect()))
}

/// Real consumer-facing worklist: every fuzzy-only match awaiting a
/// human decision (merge into the suggested cluster, or confirm it's
/// actually a different person) - the real "needs_review" queue, not
/// just a flag nothing ever surfaces.
pub async fn list_needs_review(
    State(state): State<AppState>,
    claims: Claims,
) -> Result<Json<Vec<ClusterRecord>>, AppError> {
    let tenant_id = claims.tenant_id.clone().unwrap_or_else(|| "personal".to_string());
    let rows = sqlx::query(
        r#"SELECT record_id, source_system, source_ref, full_name
           FROM identity_records WHERE tenant_id = $1 AND needs_review = TRUE ORDER BY created_at DESC LIMIT 100"#,
    )
    .bind(&tenant_id)
    .fetch_all(&state.pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    Ok(Json(rows.into_iter().map(|r| ClusterRecord {
        record_id: r.get("record_id"),
        source_system: r.get("source_system"),
        source_ref: r.get("source_ref"),
        full_name: r.get("full_name"),
    }).collect()))
}
