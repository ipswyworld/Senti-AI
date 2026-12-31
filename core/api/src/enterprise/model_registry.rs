use axum::{extract::{State, Path}, Json};
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use chrono::{DateTime, Utc};
use crate::{AppState, error::{require_found, AppError}, auth::Claims};

#[derive(Debug, Serialize, Deserialize)]
pub struct ModelVersion {
    pub model_id:     Uuid,
    pub name:         String,
    pub version:      String,
    pub base_model:   String,
    pub status:       String,
    pub description:  Option<String>,
    pub accuracy:     Option<f32>,
    pub latency_ms:   Option<i32>,
    pub trained_on:   Option<i32>,
    pub artifact_path:Option<String>,
    /// Real gap closed (task #123): curriculum-stage/checkpoint-lineage
    /// fields, distinguishing e.g. Shujaa's 'sft-stage-2' checkpoint
    /// (trained from 'sft-stage-1's artifact) from an unrelated external
    /// model config - the generic table had no way to express this.
    pub adapter_stage:     Option<String>,
    pub parent_checkpoint: Option<String>,
    pub training_run_id:   Option<String>,
    pub promoted_at:  Option<DateTime<Utc>>,
    pub created_at:   DateTime<Utc>,
}

#[derive(Debug, Deserialize)]
pub struct RegisterModelRequest {
    pub name:          String,
    pub version:       String,
    pub base_model:    String,
    pub description:   Option<String>,
    pub accuracy:      Option<f32>,
    pub latency_ms:    Option<i32>,
    pub trained_on:    Option<i32>,
    pub artifact_path: Option<String>,
    pub adapter_stage:     Option<String>,
    pub parent_checkpoint: Option<String>,
    pub training_run_id:   Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct ABTestRequest {
    pub name:          String,
    pub description:   Option<String>,
    pub model_a_id:    Uuid,
    pub model_b_id:    Uuid,
    pub traffic_split: Option<i32>,
    pub metric:        Option<String>,
}

#[derive(Debug, Serialize)]
pub struct ABTestStats {
    pub test_id:       Uuid,
    pub name:          String,
    pub status:        String,
    pub model_a_turns: i64,
    pub model_b_turns: i64,
    pub model_a_acc:   f64,
    pub model_b_acc:   f64,
    pub model_a_ms:    f64,
    pub model_b_ms:    f64,
    pub winner:        Option<String>,
}

/// Real gap closed alongside task #123's schema extension: `_claims` was
/// accepted but never checked - any authenticated caller of any tier
/// could register or promote a platform-wide model version. This is the
/// same class of bug fixed in governance.rs's jurisdiction rules this
/// session - staff-only, since a model registry entry affects every
/// tenant using that model.
fn require_staff(claims: &Claims) -> Result<(), AppError> {
    if claims.tier != "staff" {
        return Err(AppError::Auth("Model registry changes require staff authentication".to_string()));
    }
    Ok(())
}

pub async fn register_model(
    State(state): State<AppState>,
    claims: Claims,
    Json(req): Json<RegisterModelRequest>,
) -> Result<Json<ModelVersion>, AppError> {
    require_staff(&claims)?;
    let row = sqlx::query!(
        r#"INSERT INTO model_versions
           (name, version, base_model, description, accuracy, latency_ms, trained_on, artifact_path,
            adapter_stage, parent_checkpoint, training_run_id)
           VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11)
           RETURNING model_id, name, version, base_model, status, description,
                     accuracy, latency_ms, trained_on, artifact_path,
                     adapter_stage, parent_checkpoint, training_run_id, promoted_at, created_at"#,
        req.name, req.version, req.base_model, req.description,
        req.accuracy, req.latency_ms, req.trained_on, req.artifact_path,
        req.adapter_stage, req.parent_checkpoint, req.training_run_id,
    ).fetch_one(&state.pg).await
     .map_err(|e| AppError::Internal(e.to_string()))?;

    Ok(Json(ModelVersion {
        model_id: row.model_id, name: row.name, version: row.version,
        base_model: row.base_model, status: row.status, description: row.description,
        accuracy: row.accuracy, latency_ms: row.latency_ms, trained_on: row.trained_on,
        artifact_path: row.artifact_path,
        adapter_stage: row.adapter_stage, parent_checkpoint: row.parent_checkpoint, training_run_id: row.training_run_id,
        promoted_at: row.promoted_at, created_at: row.created_at,
    }))
}

pub async fn list_models(
    State(state): State<AppState>,
    _claims: Claims,
) -> Result<Json<Vec<ModelVersion>>, AppError> {
    let rows = sqlx::query_as!(ModelVersion,
        "SELECT model_id, name, version, base_model, status, description,
                accuracy, latency_ms, trained_on, artifact_path,
                adapter_stage, parent_checkpoint, training_run_id, promoted_at, created_at
         FROM model_versions ORDER BY created_at DESC",
    ).fetch_all(&state.pg).await
     .map_err(|e| AppError::Internal(e.to_string()))?;
    Ok(Json(rows))
}

pub async fn promote_model(
    State(state): State<AppState>,
    claims: Claims,
    Path(model_id): Path<Uuid>,
) -> Result<Json<serde_json::Value>, AppError> {
    require_staff(&claims)?;
    // One transaction, so an unknown id cannot leave the platform with no production model.
    let mut tx = state.pg.begin().await.map_err(|e| AppError::Internal(e.to_string()))?;
    sqlx::query!("UPDATE model_versions SET status = 'archived' WHERE status = 'production'")
        .execute(&mut *tx).await.map_err(|e| AppError::Internal(e.to_string()))?;
    let done = sqlx::query!(
        "UPDATE model_versions SET status = 'production', promoted_at = NOW() WHERE model_id = $1",
        model_id,
    ).execute(&mut *tx).await.map_err(|e| AppError::Internal(e.to_string()))?;
    require_found(done.rows_affected(), "model")?;
    tx.commit().await.map_err(|e| AppError::Internal(e.to_string()))?;

    Ok(Json(serde_json::json!({"promoted": true, "model_id": model_id})))
}

pub async fn create_ab_test(
    State(state): State<AppState>,
    _claims: Claims,
    Json(req): Json<ABTestRequest>,
) -> Result<Json<serde_json::Value>, AppError> {
    let test_id: Uuid = sqlx::query_scalar!(
        r#"INSERT INTO ab_tests (name, description, model_a_id, model_b_id, traffic_split, metric)
           VALUES ($1, $2, $3, $4, $5, $6) RETURNING test_id"#,
        req.name, req.description, req.model_a_id, req.model_b_id,
        req.traffic_split.unwrap_or(50),
        req.metric.unwrap_or_else(|| "accuracy".to_string()),
    ).fetch_one(&state.pg).await
     .map_err(|e| AppError::Internal(e.to_string()))?;
    Ok(Json(serde_json::json!({"test_id": test_id, "status": "draft"})))
}

pub async fn start_ab_test(
    State(state): State<AppState>,
    _claims: Claims,
    Path(test_id): Path<Uuid>,
) -> Result<Json<serde_json::Value>, AppError> {
    let done = sqlx::query!(
        "UPDATE ab_tests SET status = 'running', started_at = NOW() WHERE test_id = $1",
        test_id,
    ).execute(&state.pg).await.map_err(|e| AppError::Internal(e.to_string()))?;
    require_found(done.rows_affected(), "test")?;
    Ok(Json(serde_json::json!({"test_id": test_id, "status": "running"})))
}

pub async fn ab_test_stats(
    State(state): State<AppState>,
    _claims: Claims,
    Path(test_id): Path<Uuid>,
) -> Result<Json<ABTestStats>, AppError> {
    let test = sqlx::query!(
        "SELECT test_id, name, status, winner FROM ab_tests WHERE test_id = $1",
        test_id,
    ).fetch_one(&state.pg).await.map_err(|e| AppError::Internal(e.to_string()))?;

    let stats_a = sqlx::query!(
        r#"SELECT COUNT(*) as "turns?",
                  AVG(confidence)::double precision as "acc?",
                  AVG(latency_ms)::double precision as "ms?"
           FROM ab_results WHERE test_id = $1 AND variant = 'A'"#, test_id,
    ).fetch_one(&state.pg).await.map_err(|e| AppError::Internal(e.to_string()))?;

    let stats_b = sqlx::query!(
        r#"SELECT COUNT(*) as "turns?",
                  AVG(confidence)::double precision as "acc?",
                  AVG(latency_ms)::double precision as "ms?"
           FROM ab_results WHERE test_id = $1 AND variant = 'B'"#, test_id,
    ).fetch_one(&state.pg).await.map_err(|e| AppError::Internal(e.to_string()))?;

    Ok(Json(ABTestStats {
        test_id: test.test_id, name: test.name, status: test.status,
        model_a_turns: stats_a.turns.unwrap_or(0),
        model_b_turns: stats_b.turns.unwrap_or(0),
        model_a_acc: stats_a.acc.unwrap_or(0.0),
        model_b_acc: stats_b.acc.unwrap_or(0.0),
        model_a_ms:  stats_a.ms.unwrap_or(0.0),
        model_b_ms:  stats_b.ms.unwrap_or(0.0),
        winner: test.winner,
    }))
}

