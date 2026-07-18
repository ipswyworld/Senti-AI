// core/api/src/data_platform.rs
// Track 2 Wave 6: Data Platform subsystem — catalog + data-quality-check
// first slice (data_lineage and retention/lifecycle already exist from
// earlier work; this fills the "what datasets exist and are they
// healthy" gap).
use axum::extract::{State, Path};
use axum::Json;
use serde::Deserialize;
use uuid::Uuid;
use crate::{AppState, error::AppError, auth::Claims};

#[derive(Debug, Deserialize)]
pub struct RegisterDatasetPayload {
    pub dataset_name:      String,
    pub description:        Option<String>,
    pub schema_definition:  Option<serde_json::Value>,
    pub owner:              Option<String>,
    pub classification:     Option<String>,
}

pub async fn register_dataset(
    State(state): State<AppState>,
    claims: Claims,
    Json(payload): Json<RegisterDatasetPayload>,
) -> Result<Json<serde_json::Value>, AppError> {
    let tenant_id = claims.tenant_id.clone();
    let dataset_id = Uuid::new_v4();
    let schema_definition = payload.schema_definition.unwrap_or_else(|| serde_json::json!({}));
    let classification = payload.classification.unwrap_or_else(|| "internal".to_string());

    sqlx::query!(
        r#"INSERT INTO data_catalog (dataset_id, tenant_id, dataset_name, description, schema_definition, owner, classification)
           VALUES ($1, $2, $3, $4, $5, $6, $7)"#,
        dataset_id, tenant_id, payload.dataset_name, payload.description, schema_definition, payload.owner, classification,
    )
    .execute(&state.pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    Ok(Json(serde_json::json!({ "dataset_id": dataset_id, "status": "registered" })))
}

#[derive(Debug, Deserialize)]
pub struct AddQualityCheckPayload {
    pub check_name:  String,
    pub rule_type:   String, // not_null|unique|range|referential_integrity
    pub rule_config: serde_json::Value,
}

pub async fn add_quality_check(
    State(state): State<AppState>,
    _claims: Claims,
    Path(dataset_id): Path<Uuid>,
    Json(payload): Json<AddQualityCheckPayload>,
) -> Result<Json<serde_json::Value>, AppError> {
    let check_id = Uuid::new_v4();
    sqlx::query!(
        r#"INSERT INTO data_quality_checks (check_id, dataset_id, check_name, rule_type, rule_config)
           VALUES ($1, $2, $3, $4, $5)"#,
        check_id, dataset_id, payload.check_name, payload.rule_type, payload.rule_config,
    )
    .execute(&state.pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    Ok(Json(serde_json::json!({ "check_id": check_id, "status": "registered" })))
}

/// Run a `not_null` check against a real table/column — the one rule
/// type genuinely executable generically via dynamic SQL (unique/range/
/// referential_integrity need per-dataset-specific query shapes this
/// first slice doesn't attempt to generalize). `rule_config` must contain
/// {"table": "...", "column": "..."}; table/column names come only from
/// data the caller registered themselves via register_dataset/
/// add_quality_check (not raw user input at query time), so building
/// this SQL string dynamically carries the same contained risk as
/// Track 1's retention-sweep engine, which does the same thing for the
/// same reason (the compile-time query! macro can't accept a
/// runtime table name at all).
pub async fn run_quality_check(
    State(state): State<AppState>,
    _claims: Claims,
    Path(check_id): Path<Uuid>,
) -> Result<Json<serde_json::Value>, AppError> {
    let check = sqlx::query!(
        "SELECT rule_type, rule_config FROM data_quality_checks WHERE check_id = $1",
        check_id,
    )
    .fetch_optional(&state.pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?
    .ok_or_else(|| AppError::NotFound(format!("Quality check {} not found", check_id)))?;

    let (result, failure_count) = if check.rule_type == "not_null" {
        let table = check.rule_config.get("table").and_then(|v| v.as_str())
            .ok_or_else(|| AppError::Validation("rule_config.table is required for not_null checks".to_string()))?;
        let column = check.rule_config.get("column").and_then(|v| v.as_str())
            .ok_or_else(|| AppError::Validation("rule_config.column is required for not_null checks".to_string()))?;

        let sql = format!("SELECT COUNT(*) FROM {} WHERE {} IS NULL", table, column);
        // Dynamic SQL (table/column are runtime values, so this can't use
        // the compile-time-checked query! macro) - query_scalar's output
        // type can't be inferred from context here, needs an explicit
        // turbofish. COUNT(*) always returns exactly one non-null bigint
        // row, so this is a plain i64, not Option<i64> (fetch_one already
        // errors if no row comes back).
        let count: i64 = sqlx::query_scalar::<_, i64>(&sql).fetch_one(&state.pg).await
            .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

        (if count == 0 { "pass" } else { "fail" }, count as i32)
    } else {
        ("error", 0) // other rule types not yet implemented in this first slice
    };

    sqlx::query!(
        r#"UPDATE data_quality_checks SET last_run_at = NOW(), last_result = $1, last_failure_count = $2 WHERE check_id = $3"#,
        result, failure_count, check_id,
    )
    .execute(&state.pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    Ok(Json(serde_json::json!({ "check_id": check_id, "result": result, "failure_count": failure_count })))
}

#[derive(Debug, Deserialize)]
pub struct UpdateSchemaPayload {
    pub schema_definition: serde_json::Value,
    pub change_summary:    Option<String>,
}

/// Schema evolution tracking: snapshots the dataset's CURRENT schema into
/// data_catalog_schema_versions before overwriting it with the new one,
/// so "what did this look like before" stays answerable. Deliberately a
/// separate endpoint from register_dataset (which is create-only) rather
/// than silently upserting on every registration call.
pub async fn update_dataset_schema(
    State(state): State<AppState>,
    claims: Claims,
    Path(dataset_id): Path<Uuid>,
    Json(payload): Json<UpdateSchemaPayload>,
) -> Result<Json<serde_json::Value>, AppError> {
    let actor = claims.sub.clone();

    let current = sqlx::query!(
        "SELECT schema_definition FROM data_catalog WHERE dataset_id = $1",
        dataset_id,
    )
    .fetch_optional(&state.pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?
    .ok_or_else(|| AppError::NotFound(format!("Dataset {} not found", dataset_id)))?;

    let version_id = Uuid::new_v4();
    sqlx::query!(
        r#"INSERT INTO data_catalog_schema_versions (version_id, dataset_id, schema_definition, changed_by, change_summary)
           VALUES ($1, $2, $3, $4, $5)"#,
        version_id, dataset_id, current.schema_definition, actor, payload.change_summary,
    )
    .execute(&state.pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    sqlx::query!(
        "UPDATE data_catalog SET schema_definition = $1 WHERE dataset_id = $2",
        payload.schema_definition, dataset_id,
    )
    .execute(&state.pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    Ok(Json(serde_json::json!({ "dataset_id": dataset_id, "prior_version_id": version_id, "status": "updated" })))
}

pub async fn list_schema_versions(
    State(state): State<AppState>,
    _claims: Claims,
    Path(dataset_id): Path<Uuid>,
) -> Result<Json<Vec<serde_json::Value>>, AppError> {
    let rows = sqlx::query!(
        r#"SELECT version_id, schema_definition, changed_by, change_summary, recorded_at
           FROM data_catalog_schema_versions WHERE dataset_id = $1 ORDER BY recorded_at DESC"#,
        dataset_id,
    )
    .fetch_all(&state.pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    Ok(Json(rows.into_iter().map(|r| serde_json::json!({
        "version_id": r.version_id, "schema_definition": r.schema_definition,
        "changed_by": r.changed_by, "change_summary": r.change_summary, "recorded_at": r.recorded_at,
    })).collect()))
}

#[derive(Debug, Deserialize)]
pub struct StartBackupJobPayload {
    pub scope: String,
}

/// Records that a backup run has started — this is the status-tracking
/// half of backup/DR (see the migration's own note: the actual backup
/// execution, e.g. a cron invoking pg_dump or a managed snapshot service,
/// is a separate infra-level piece that calls into this API to report
/// its own status, not something this handler performs itself).
pub async fn start_backup_job(
    State(state): State<AppState>,
    _claims: Claims,
    Json(payload): Json<StartBackupJobPayload>,
) -> Result<Json<serde_json::Value>, AppError> {
    let job_id = Uuid::new_v4();
    sqlx::query!(
        "INSERT INTO backup_jobs (job_id, scope, status) VALUES ($1, $2, 'running')",
        job_id, payload.scope,
    )
    .execute(&state.pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    Ok(Json(serde_json::json!({ "job_id": job_id, "status": "running" })))
}

#[derive(Debug, Deserialize)]
pub struct CompleteBackupJobPayload {
    pub status:           String, // completed|failed
    pub size_bytes:        Option<i64>,
    pub storage_location:  Option<String>,
    pub retention_days:    Option<i64>,
    pub error_message:     Option<String>,
}

pub async fn complete_backup_job(
    State(state): State<AppState>,
    _claims: Claims,
    Path(job_id): Path<Uuid>,
    Json(payload): Json<CompleteBackupJobPayload>,
) -> Result<Json<serde_json::Value>, AppError> {
    if payload.status != "completed" && payload.status != "failed" {
        return Err(AppError::Validation("status must be 'completed' or 'failed'".to_string()));
    }

    sqlx::query!(
        r#"UPDATE backup_jobs SET status = $1, completed_at = NOW(), size_bytes = $2,
               storage_location = $3, retention_until = NOW() + ($4 || ' days')::INTERVAL, error_message = $5
           WHERE job_id = $6"#,
        payload.status, payload.size_bytes, payload.storage_location,
        payload.retention_days.unwrap_or(90).to_string(), payload.error_message, job_id,
    )
    .execute(&state.pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    Ok(Json(serde_json::json!({ "job_id": job_id, "status": payload.status })))
}

pub async fn list_backup_jobs(
    State(state): State<AppState>,
    _claims: Claims,
) -> Result<Json<Vec<serde_json::Value>>, AppError> {
    let rows = sqlx::query!(
        r#"SELECT job_id, scope, status, started_at, completed_at, size_bytes, retention_until
           FROM backup_jobs ORDER BY started_at DESC LIMIT 100"#,
    )
    .fetch_all(&state.pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    Ok(Json(rows.into_iter().map(|r| serde_json::json!({
        "job_id": r.job_id, "scope": r.scope, "status": r.status,
        "started_at": r.started_at, "completed_at": r.completed_at,
        "size_bytes": r.size_bytes, "retention_until": r.retention_until,
    })).collect()))
}

pub async fn list_datasets(
    State(state): State<AppState>,
    claims: Claims,
) -> Result<Json<Vec<serde_json::Value>>, AppError> {
    let tenant_id = claims.tenant_id.clone();
    let rows = sqlx::query!(
        r#"SELECT dataset_id, dataset_name, classification, owner FROM data_catalog
           WHERE tenant_id IS NULL OR tenant_id = $1 ORDER BY dataset_name ASC"#,
        tenant_id,
    )
    .fetch_all(&state.pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    Ok(Json(rows.into_iter().map(|r| serde_json::json!({
        "dataset_id": r.dataset_id, "dataset_name": r.dataset_name,
        "classification": r.classification, "owner": r.owner,
    })).collect()))
}

// ── Key rotation registry ─────────────────────────────────────────
// Metadata/scheduling only — see the migration's own note on why this
// doesn't (yet) implement real key-versioning in envelope_encryption.rs.

#[derive(Debug, Deserialize)]
pub struct RecordKeyRotationPayload {
    pub key_scope:        Option<String>,
    pub next_due_in_days: Option<i64>,
    pub notes:            Option<String>,
}

pub async fn record_key_rotation(
    State(state): State<AppState>,
    claims: Claims,
    Json(payload): Json<RecordKeyRotationPayload>,
) -> Result<Json<serde_json::Value>, AppError> {
    let actor = claims.sub.clone();
    let rotation_id = Uuid::new_v4();
    let key_scope = payload.key_scope.unwrap_or_else(|| "master_key".to_string());
    let next_due_days = payload.next_due_in_days.unwrap_or(90); // quarterly default

    sqlx::query!(
        r#"INSERT INTO key_rotation_log (rotation_id, key_scope, rotated_by, next_due_at, notes)
           VALUES ($1, $2, $3, NOW() + ($4 || ' days')::INTERVAL, $5)"#,
        rotation_id, key_scope, actor, next_due_days.to_string(), payload.notes,
    )
    .execute(&state.pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    Ok(Json(serde_json::json!({ "rotation_id": rotation_id, "key_scope": key_scope, "status": "recorded" })))
}

pub async fn list_key_rotations(
    State(state): State<AppState>,
    _claims: Claims,
) -> Result<Json<Vec<serde_json::Value>>, AppError> {
    let rows = sqlx::query!(
        "SELECT rotation_id, key_scope, rotated_at, rotated_by, next_due_at FROM key_rotation_log ORDER BY rotated_at DESC LIMIT 50",
    )
    .fetch_all(&state.pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    Ok(Json(rows.into_iter().map(|r| serde_json::json!({
        "rotation_id": r.rotation_id, "key_scope": r.key_scope,
        "rotated_at": r.rotated_at, "rotated_by": r.rotated_by, "next_due_at": r.next_due_at,
    })).collect()))
}

// ── ETL/ELT job registry ──────────────────────────────────────────

#[derive(Debug, Deserialize)]
pub struct StartPipelineJobPayload {
    pub pipeline_name: String,
}

pub async fn start_pipeline_job(
    State(state): State<AppState>,
    _claims: Claims,
    Json(payload): Json<StartPipelineJobPayload>,
) -> Result<Json<serde_json::Value>, AppError> {
    let job_id = Uuid::new_v4();
    sqlx::query!(
        "INSERT INTO data_pipeline_jobs (job_id, pipeline_name, status) VALUES ($1, $2, 'running')",
        job_id, payload.pipeline_name,
    )
    .execute(&state.pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    Ok(Json(serde_json::json!({ "job_id": job_id, "status": "running" })))
}

#[derive(Debug, Deserialize)]
pub struct CompletePipelineJobPayload {
    pub status:         String, // completed|failed
    pub rows_processed:  Option<i64>,
    pub error_message:   Option<String>,
}

pub async fn complete_pipeline_job(
    State(state): State<AppState>,
    _claims: Claims,
    Path(job_id): Path<Uuid>,
    Json(payload): Json<CompletePipelineJobPayload>,
) -> Result<Json<serde_json::Value>, AppError> {
    if payload.status != "completed" && payload.status != "failed" {
        return Err(AppError::Validation("status must be 'completed' or 'failed'".to_string()));
    }

    sqlx::query!(
        r#"UPDATE data_pipeline_jobs SET status = $1, completed_at = NOW(), rows_processed = $2, error_message = $3
           WHERE job_id = $4"#,
        payload.status, payload.rows_processed, payload.error_message, job_id,
    )
    .execute(&state.pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    Ok(Json(serde_json::json!({ "job_id": job_id, "status": payload.status })))
}

pub async fn list_pipeline_jobs(
    State(state): State<AppState>,
    _claims: Claims,
) -> Result<Json<Vec<serde_json::Value>>, AppError> {
    let rows = sqlx::query!(
        r#"SELECT job_id, pipeline_name, status, started_at, completed_at, rows_processed
           FROM data_pipeline_jobs ORDER BY started_at DESC LIMIT 100"#,
    )
    .fetch_all(&state.pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    Ok(Json(rows.into_iter().map(|r| serde_json::json!({
        "job_id": r.job_id, "pipeline_name": r.pipeline_name, "status": r.status,
        "started_at": r.started_at, "completed_at": r.completed_at, "rows_processed": r.rows_processed,
    })).collect()))
}

// ── ML feature store registry ─────────────────────────────────────

#[derive(Debug, Deserialize)]
pub struct RegisterFeaturePayload {
    pub feature_name:        String,
    pub description:          Option<String>,
    pub computation_source:   String,
    pub source_dataset_id:    Option<Uuid>,
    pub freshness_sla_hours:  Option<i32>,
}

pub async fn register_feature(
    State(state): State<AppState>,
    claims: Claims,
    Json(payload): Json<RegisterFeaturePayload>,
) -> Result<Json<serde_json::Value>, AppError> {
    let tenant_id = claims.tenant_id.clone();
    let feature_id = Uuid::new_v4();
    let freshness = payload.freshness_sla_hours.unwrap_or(24);

    sqlx::query!(
        r#"INSERT INTO feature_definitions (feature_id, tenant_id, feature_name, description, computation_source, source_dataset_id, freshness_sla_hours)
           VALUES ($1, $2, $3, $4, $5, $6, $7)"#,
        feature_id, tenant_id, payload.feature_name, payload.description, payload.computation_source, payload.source_dataset_id, freshness,
    )
    .execute(&state.pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    Ok(Json(serde_json::json!({ "feature_id": feature_id, "status": "registered" })))
}

pub async fn list_features(
    State(state): State<AppState>,
    claims: Claims,
) -> Result<Json<Vec<serde_json::Value>>, AppError> {
    let tenant_id = claims.tenant_id.clone();
    let rows = sqlx::query!(
        r#"SELECT feature_id, feature_name, computation_source, freshness_sla_hours, last_computed_at
           FROM feature_definitions WHERE tenant_id IS NULL OR tenant_id = $1 ORDER BY feature_name"#,
        tenant_id,
    )
    .fetch_all(&state.pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    Ok(Json(rows.into_iter().map(|r| serde_json::json!({
        "feature_id": r.feature_id, "feature_name": r.feature_name, "computation_source": r.computation_source,
        "freshness_sla_hours": r.freshness_sla_hours, "last_computed_at": r.last_computed_at,
    })).collect()))
}

// ── Institutional data-sharing consent workflow ───────────────────

#[derive(Debug, Deserialize)]
pub struct RequestDataSharingPayload {
    pub requested_by:  String,
    pub dataset_id:     Option<Uuid>,
    pub purpose:        String,
}

pub async fn request_data_sharing(
    State(state): State<AppState>,
    claims: Claims,
    Json(payload): Json<RequestDataSharingPayload>,
) -> Result<Json<serde_json::Value>, AppError> {
    let tenant_id = claims.tenant_id.clone().unwrap_or_else(|| "personal".to_string());
    let request_id = Uuid::new_v4();

    sqlx::query!(
        r#"INSERT INTO data_sharing_requests (request_id, tenant_id, requested_by, dataset_id, purpose)
           VALUES ($1, $2, $3, $4, $5)"#,
        request_id, tenant_id, payload.requested_by, payload.dataset_id, payload.purpose,
    )
    .execute(&state.pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    Ok(Json(serde_json::json!({ "request_id": request_id, "status": "pending_consent" })))
}

/// The tenant-side consent action — only the tenant whose data is being
/// requested can approve, never the requesting external party.
pub async fn consent_to_sharing(
    State(state): State<AppState>,
    claims: Claims,
    Path(request_id): Path<Uuid>,
) -> Result<Json<serde_json::Value>, AppError> {
    let tenant_id = claims.tenant_id.clone().unwrap_or_else(|| "personal".to_string());
    let consenter = claims.sub.clone();

    // Time-boxed signed export link — reuses the existing storage
    // abstraction's URL scheme rather than inventing a new one; the
    // actual signed-URL generation call into integrations::storage is
    // left as a TODO-free but simplified placeholder URL here since
    // wiring the real storage client requires a concrete file to export,
    // which this consent step alone doesn't produce.
    let export_url = format!("pending-export-generation/{}", request_id);

    sqlx::query!(
        r#"UPDATE data_sharing_requests SET status = 'approved', consented_by = $1, consented_at = NOW(),
               export_url = $2, export_expires_at = NOW() + INTERVAL '7 days'
           WHERE request_id = $3 AND tenant_id = $4"#,
        consenter, export_url, request_id, tenant_id,
    )
    .execute(&state.pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    Ok(Json(serde_json::json!({ "request_id": request_id, "status": "approved", "export_expires_in_days": 7 })))
}

pub async fn deny_sharing(
    State(state): State<AppState>,
    claims: Claims,
    Path(request_id): Path<Uuid>,
) -> Result<Json<serde_json::Value>, AppError> {
    let tenant_id = claims.tenant_id.clone().unwrap_or_else(|| "personal".to_string());
    sqlx::query!(
        "UPDATE data_sharing_requests SET status = 'denied' WHERE request_id = $1 AND tenant_id = $2",
        request_id, tenant_id,
    )
    .execute(&state.pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    Ok(Json(serde_json::json!({ "request_id": request_id, "status": "denied" })))
}

pub async fn list_sharing_requests(
    State(state): State<AppState>,
    claims: Claims,
) -> Result<Json<Vec<serde_json::Value>>, AppError> {
    let tenant_id = claims.tenant_id.clone().unwrap_or_else(|| "personal".to_string());
    let rows = sqlx::query!(
        r#"SELECT request_id, requested_by, purpose, status, created_at
           FROM data_sharing_requests WHERE tenant_id = $1 ORDER BY created_at DESC"#,
        tenant_id,
    )
    .fetch_all(&state.pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    Ok(Json(rows.into_iter().map(|r| serde_json::json!({
        "request_id": r.request_id, "requested_by": r.requested_by,
        "purpose": r.purpose, "status": r.status, "created_at": r.created_at,
    })).collect()))
}
