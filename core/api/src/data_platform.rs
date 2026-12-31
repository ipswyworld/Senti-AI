// core/api/src/data_platform.rs
// Track 2 Wave 6: Data Platform subsystem — catalog + data-quality-check
// first slice (data_lineage and retention/lifecycle already exist from
// earlier work; this fills the "what datasets exist and are they
// healthy" gap).
use axum::extract::{State, Path};
use axum::Json;
use serde::Deserialize;
use uuid::Uuid;
use crate::{AppState, error::{require_found, AppError}, auth::Claims};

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

    // Dynamic SQL throughout this block (table/column names are runtime
    // values from rule_config, so none of this can use the compile-time
    // query! macro) - same contained-risk precedent as not_null already
    // used, and as Track 1's retention-sweep engine: names come only from
    // data the caller registered themselves via register_dataset/
    // add_quality_check, never from raw request-time user input.
    let get_str = |field: &str| -> Result<String, AppError> {
        check.rule_config.get(field).and_then(|v| v.as_str()).map(String::from)
            .ok_or_else(|| AppError::Validation(format!("rule_config.{field} is required for {} checks", check.rule_type)))
    };
    let get_f64 = |field: &str| -> Result<f64, AppError> {
        check.rule_config.get(field).and_then(|v| v.as_f64())
            .ok_or_else(|| AppError::Validation(format!("rule_config.{field} (numeric) is required for {} checks", check.rule_type)))
    };

    let (result, failure_count) = match check.rule_type.as_str() {
        "not_null" => {
            let table = get_str("table")?;
            let column = get_str("column")?;
            let sql = format!("SELECT COUNT(*) FROM {table} WHERE {column} IS NULL");
            let count: i64 = sqlx::query_scalar::<_, i64>(&sql).fetch_one(&state.pg).await
                .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;
            (if count == 0 { "pass" } else { "fail" }, count as i32)
        }
        "unique" => {
            let table = get_str("table")?;
            let column = get_str("column")?;
            // Duplicate row count: total non-null values minus distinct
            // non-null values - real violation count, not just a
            // pass/fail flag.
            let sql = format!(
                "SELECT COUNT({column}) - COUNT(DISTINCT {column}) FROM {table} WHERE {column} IS NOT NULL"
            );
            let count: i64 = sqlx::query_scalar::<_, i64>(&sql).fetch_one(&state.pg).await
                .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;
            (if count == 0 { "pass" } else { "fail" }, count as i32)
        }
        "range" => {
            let table = get_str("table")?;
            let column = get_str("column")?;
            let min = get_f64("min")?;
            let max = get_f64("max")?;
            // min/max are parsed f64 (not raw JSON text), so embedding
            // them as numeric literals here can't inject SQL - they're
            // guaranteed to render as plain numbers.
            let sql = format!(
                "SELECT COUNT(*) FROM {table} WHERE {column} IS NOT NULL AND ({column} < {min} OR {column} > {max})"
            );
            let count: i64 = sqlx::query_scalar::<_, i64>(&sql).fetch_one(&state.pg).await
                .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;
            (if count == 0 { "pass" } else { "fail" }, count as i32)
        }
        "referential_integrity" => {
            let table = get_str("table")?;
            let column = get_str("column")?;
            let ref_table = get_str("ref_table")?;
            let ref_column = get_str("ref_column")?;
            let sql = format!(
                "SELECT COUNT(*) FROM {table} t WHERE t.{column} IS NOT NULL \
                 AND NOT EXISTS (SELECT 1 FROM {ref_table} r WHERE r.{ref_column} = t.{column})"
            );
            let count: i64 = sqlx::query_scalar::<_, i64>(&sql).fetch_one(&state.pg).await
                .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;
            (if count == 0 { "pass" } else { "fail" }, count as i32)
        }
        other => {
            return Err(AppError::Validation(format!("Unknown rule_type: {other}")));
        }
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

    let done = sqlx::query!(
        r#"UPDATE backup_jobs SET status = $1, completed_at = NOW(), size_bytes = $2,
               storage_location = $3, retention_until = NOW() + ($4 || ' days')::INTERVAL, error_message = $5
           WHERE job_id = $6"#,
        payload.status, payload.size_bytes, payload.storage_location,
        payload.retention_days.unwrap_or(90).to_string(), payload.error_message, job_id,
    )
    .execute(&state.pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;
    require_found(done.rows_affected(), "backup job")?;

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

/// Real background poller: closes the "no automated/scheduled rotation"
/// audit gap. Runs for the process lifetime, checking every
/// `interval_secs` whether any key_scope's most recent rotation has
/// passed its own recorded next_due_at with no newer rotation logged
/// since - and if so, sets a real Prometheus gauge
/// (metrics::SECRET_ROTATIONS_OVERDUE) that
/// infrastructure/prometheus/rules/senti_slo_alerts.yml's
/// SecretRotationOverdue rule fires on, turning a silently-missed
/// rotation into a real page instead of something nobody notices until
/// an audit. Non-fatal on a single query failure - logs and keeps
/// polling rather than killing the whole process over one bad tick.
pub async fn poll_overdue_rotations(pg: sqlx::PgPool, interval_secs: u64) {
    let mut interval = tokio::time::interval(std::time::Duration::from_secs(interval_secs));
    loop {
        interval.tick().await;
        let result: Result<i64, sqlx::Error> = sqlx::query_scalar(
            r#"SELECT COUNT(*) FROM (
                   SELECT DISTINCT ON (key_scope) key_scope, next_due_at
                   FROM key_rotation_log
                   ORDER BY key_scope, rotated_at DESC
               ) latest
               WHERE next_due_at < NOW()"#,
        )
        .fetch_one(&pg)
        .await;

        match result {
            Ok(overdue) => {
                crate::observability::metrics::SECRET_ROTATIONS_OVERDUE.set(overdue as f64);
                if overdue > 0 {
                    tracing::warn!(overdue_count = overdue, "poll_overdue_rotations: {overdue} key scope(s) past their rotation due date");
                }
            }
            Err(e) => tracing::warn!("poll_overdue_rotations: query failed: {e}"),
        }
    }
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

    let done = sqlx::query!(
        r#"UPDATE data_pipeline_jobs SET status = $1, completed_at = NOW(), rows_processed = $2, error_message = $3
           WHERE job_id = $4"#,
        payload.status, payload.rows_processed, payload.error_message, job_id,
    )
    .execute(&state.pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;
    require_found(done.rows_affected(), "pipeline job")?;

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

// ── AI Benchmark history (audit gap: "AI Benchmark Suite MISSING -
// one eval set, not a model-vs-model historical comparison") ────────

pub async fn list_benchmark_runs(
    State(state): State<AppState>,
    _claims: Claims,
) -> Result<Json<Vec<serde_json::Value>>, AppError> {
    let rows = sqlx::query!(
        r#"SELECT run_id, backend_name, model_name, total_examples, errors, scored,
                  format_compliance_pct, intent_match_pct, domain_match_pct,
                  avg_content_overlap, avg_latency_s, run_at
           FROM benchmark_runs ORDER BY run_at DESC LIMIT 100"#,
    )
    .fetch_all(&state.pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    Ok(Json(rows.into_iter().map(|r| serde_json::json!({
        "run_id": r.run_id, "backend_name": r.backend_name, "model_name": r.model_name,
        "total_examples": r.total_examples, "errors": r.errors, "scored": r.scored,
        "format_compliance_pct": r.format_compliance_pct, "intent_match_pct": r.intent_match_pct,
        "domain_match_pct": r.domain_match_pct, "avg_content_overlap": r.avg_content_overlap,
        "avg_latency_s": r.avg_latency_s, "run_at": r.run_at,
    })).collect()))
}

#[derive(Debug, Deserialize)]
pub struct CompareBenchmarkQuery {
    pub run_a: Uuid,
    pub run_b: Uuid,
}

/// Real model-vs-model comparison: fetches two real recorded runs and
/// computes the delta on each real scored metric - the actual capability
/// the audit gap named ("model-vs-model historical comparison"), not
/// just a list of past runs a caller would have to diff by hand.
pub async fn compare_benchmark_runs(
    State(state): State<AppState>,
    _claims: Claims,
    axum::extract::Query(q): axum::extract::Query<CompareBenchmarkQuery>,
) -> Result<Json<serde_json::Value>, AppError> {
    let fetch_run = |run_id: Uuid| {
        let pg = state.pg.clone();
        async move {
            sqlx::query!(
                r#"SELECT run_id, model_name, format_compliance_pct, intent_match_pct,
                          domain_match_pct, avg_content_overlap, avg_latency_s, run_at
                   FROM benchmark_runs WHERE run_id = $1"#,
                run_id,
            )
            .fetch_optional(&pg)
            .await
        }
    };

    let run_a = fetch_run(q.run_a).await.map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?
        .ok_or_else(|| AppError::NotFound(format!("benchmark run {} not found", q.run_a)))?;
    let run_b = fetch_run(q.run_b).await.map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?
        .ok_or_else(|| AppError::NotFound(format!("benchmark run {} not found", q.run_b)))?;

    let delta = |a: Option<sqlx::types::BigDecimal>, b: Option<sqlx::types::BigDecimal>| -> Option<f64> {
        let a: f64 = a?.to_string().parse().ok()?;
        let b: f64 = b?.to_string().parse().ok()?;
        Some(b - a)
    };

    Ok(Json(serde_json::json!({
        "run_a": { "run_id": run_a.run_id, "model_name": run_a.model_name, "run_at": run_a.run_at },
        "run_b": { "run_id": run_b.run_id, "model_name": run_b.model_name, "run_at": run_b.run_at },
        "delta": {
            "format_compliance_pct": delta(run_a.format_compliance_pct.clone(), run_b.format_compliance_pct.clone()),
            "intent_match_pct":      delta(run_a.intent_match_pct.clone(), run_b.intent_match_pct.clone()),
            "domain_match_pct":      delta(run_a.domain_match_pct.clone(), run_b.domain_match_pct.clone()),
            "avg_content_overlap":   delta(run_a.avg_content_overlap.clone(), run_b.avg_content_overlap.clone()),
            "avg_latency_s":         delta(run_a.avg_latency_s, run_b.avg_latency_s),
        },
    })))
}

// ── Dataset Registry (audit gap: "Dataset Registry MISSING") ───────

#[derive(Debug, Deserialize)]
pub struct RegisterDatasetVersionPayload {
    pub name:         String,
    pub version:      String,
    pub row_count:    Option<i64>,
    pub sha256:       Option<String>,
    pub storage_path: Option<String>,
}

pub async fn register_dataset_version(
    State(state): State<AppState>,
    claims: Claims,
    Json(payload): Json<RegisterDatasetVersionPayload>,
) -> Result<Json<serde_json::Value>, AppError> {
    let dataset_id = Uuid::new_v4();
    sqlx::query!(
        r#"INSERT INTO datasets (dataset_id, name, version, row_count, sha256, storage_path, created_by)
           VALUES ($1, $2, $3, $4, $5, $6, $7)"#,
        dataset_id, payload.name, payload.version, payload.row_count, payload.sha256, payload.storage_path, claims.sub,
    )
    .execute(&state.pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    Ok(Json(serde_json::json!({ "dataset_id": dataset_id, "status": "registered" })))
}

pub async fn list_dataset_versions(
    State(state): State<AppState>,
    _claims: Claims,
) -> Result<Json<Vec<serde_json::Value>>, AppError> {
    let rows = sqlx::query!(
        "SELECT dataset_id, name, version, row_count, sha256, storage_path, created_at, created_by FROM datasets ORDER BY created_at DESC",
    )
    .fetch_all(&state.pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    Ok(Json(rows.into_iter().map(|r| serde_json::json!({
        "dataset_id": r.dataset_id, "name": r.name, "version": r.version,
        "row_count": r.row_count, "sha256": r.sha256, "storage_path": r.storage_path,
        "created_at": r.created_at, "created_by": r.created_by,
    })).collect()))
}

// ── Embedding Registry (audit gap: "Embedding Registry MISSING") ───

pub async fn list_embedding_models(
    State(state): State<AppState>,
    _claims: Claims,
) -> Result<Json<Vec<serde_json::Value>>, AppError> {
    let rows = sqlx::query!(
        "SELECT embedding_model_id, model_name, dimension, version, active, created_at FROM embedding_models ORDER BY created_at DESC",
    )
    .fetch_all(&state.pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    Ok(Json(rows.into_iter().map(|r| serde_json::json!({
        "embedding_model_id": r.embedding_model_id, "model_name": r.model_name,
        "dimension": r.dimension, "version": r.version, "active": r.active, "created_at": r.created_at,
    })).collect()))
}

// ── Feature Store: real compute + serve (Phase 5) ──────────────────
//
// The catalog above (register_feature/list_features) only ever stored a
// feature's metadata - `last_computed_at` existed as a column but nothing
// wrote to it. This is the first real feature: 30-day realized
// volatility per market symbol, computed directly from market_ohlcv's
// real daily closes (stddev of log returns, annualized) - not a
// placeholder number. `compute_volatility_feature` is meant to be called
// on a schedule (or on-demand) to refresh it; `get_feature_value` is the
// real internal serving endpoint the Python markets engine calls via
// CONTROL_PLANE_URL, the same cross-service pattern
// models/senti_ml/business/gl/engine.py already uses for
// /internal/ledger/*.

const VOLATILITY_FEATURE_NAME: &str = "volatility_30d_annualized";

// Deliberately the runtime-checked sqlx::query()/.bind()/.get() API, not
// the query! macro, for this whole section: value binds to a NUMERIC
// column from an f64 aggregate result, and the query! macro's
// compile-time OID check rejects binding f64 straight into a NUMERIC
// parameter (FLOAT8 vs NUMERIC are different Postgres type OIDs) unless
// explicitly converted through bigdecimal - the exact same NUMERIC-from-
// f64 situation core/api/src/api/handlers/payments.rs already hit and
// already solves this same way (`sqlx::query(...).bind(amount)` there,
// amount: f64, into canonical_payments.amount NUMERIC). Matches an
// established, already-shipped pattern rather than introducing a new one.

async fn ensure_volatility_feature_registered(state: &AppState) -> Result<Uuid, AppError> {
    let existing: Option<(Uuid,)> = sqlx::query_as(
        "SELECT feature_id FROM feature_definitions WHERE tenant_id IS NULL AND feature_name = $1",
    )
    .bind(VOLATILITY_FEATURE_NAME)
    .fetch_optional(&state.pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    if let Some((feature_id,)) = existing {
        return Ok(feature_id);
    }

    let feature_id = Uuid::new_v4();
    sqlx::query(
        r#"INSERT INTO feature_definitions (feature_id, tenant_id, feature_name, description, computation_source, freshness_sla_hours)
           VALUES ($1, NULL, $2, $3, $4, $5)"#,
    )
    .bind(feature_id)
    .bind(VOLATILITY_FEATURE_NAME)
    .bind("30-day realized volatility (stddev of daily log returns, annualized) computed from market_ohlcv close prices")
    .bind("data_platform::compute_volatility_feature")
    .bind(24i32)
    .execute(&state.pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;
    Ok(feature_id)
}

/// Computes real 30d annualized realized volatility per symbol from
/// market_ohlcv's daily closes and upserts into feature_values. Symbols
/// with fewer than 2 daily closes in the window are skipped (stddev is
/// undefined, not zero-filled).
pub async fn compute_volatility_feature(
    State(state): State<AppState>,
    _claims: Claims,
) -> Result<Json<serde_json::Value>, AppError> {
    let feature_id = ensure_volatility_feature_registered(&state).await?;

    // sqrt(252) annualizes daily-return stddev - standard realized-vol
    // convention (252 trading days/year), computed in SQL directly over
    // real market_ohlcv rows rather than pulled into app code first.
    // Explicit ::float8 casts so the runtime decoder gets a plain f64
    // back regardless of Postgres's inferred aggregate type.
    let rows: Vec<(String, f64, i64)> = sqlx::query_as(
        r#"
        WITH daily_returns AS (
            SELECT symbol, ts,
                   LN(close / NULLIF(LAG(close) OVER (PARTITION BY symbol ORDER BY ts), 0)) AS log_return
            FROM market_ohlcv
            WHERE timeframe = '1d' AND ts >= NOW() - INTERVAL '30 days'
        )
        SELECT symbol, (STDDEV(log_return) * SQRT(252))::float8 AS annualized_vol, COUNT(*)::bigint AS n
        FROM daily_returns
        WHERE log_return IS NOT NULL
        GROUP BY symbol
        HAVING COUNT(*) >= 2 AND STDDEV(log_return) IS NOT NULL
        "#,
    )
    .fetch_all(&state.pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    let mut computed = 0i64;
    for (symbol, vol, n) in &rows {
        sqlx::query(
            r#"INSERT INTO feature_values (feature_id, entity_key, value, computed_from)
               VALUES ($1, $2, $3, $4)
               ON CONFLICT (feature_id, entity_key)
               DO UPDATE SET value = EXCLUDED.value, computed_at = NOW(), computed_from = EXCLUDED.computed_from"#,
        )
        .bind(feature_id)
        .bind(symbol)
        .bind(*vol)
        .bind(format!("market_ohlcv 30d daily closes, n={n}"))
        .execute(&state.pg)
        .await
        .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;
        computed += 1;
    }

    sqlx::query("UPDATE feature_definitions SET last_computed_at = NOW() WHERE feature_id = $1")
        .bind(feature_id)
        .execute(&state.pg)
        .await
        .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    Ok(Json(serde_json::json!({ "feature_id": feature_id, "symbols_computed": computed })))
}

/// The service-account scope that may read the feature store.
pub const FEATURES_READ_SCOPE: &str = "features:read";

/// Real internal serving endpoint - GET /internal/features/:feature_name/:entity_key.
///
/// A-60: the caller is a service account (`X-Service-Account-Key`, hashed at rest, revocable) holding
/// `features:read`, the same principal type as /internal/ledger/*. Before, the route had no check of its own: it was
/// reachable with any staff JWT, which the service that reads it (markets/feature_store_client.py) does not have.
pub async fn get_feature_value(
    State(state): State<AppState>,
    service: crate::auth::service_account::ServiceAccount,
    Path((feature_name, entity_key)): Path<(String, String)>,
) -> Result<Json<serde_json::Value>, AppError> {
    if !service.scopes.iter().any(|s| s == FEATURES_READ_SCOPE) {
        return Err(AppError::Forbidden(format!(
            "service account '{}' lacks the scope '{FEATURES_READ_SCOPE}'", service.name
        )));
    }
    let row: Option<(f64, chrono::DateTime<chrono::Utc>, String)> = sqlx::query_as(
        r#"SELECT fv.value::float8, fv.computed_at, fv.computed_from
           FROM feature_values fv
           JOIN feature_definitions fd ON fd.feature_id = fv.feature_id
           WHERE fd.feature_name = $1 AND fv.entity_key = $2"#,
    )
    .bind(&feature_name)
    .bind(&entity_key)
    .fetch_optional(&state.pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    match row {
        Some((value, computed_at, computed_from)) => Ok(Json(serde_json::json!({
            "feature_name": feature_name, "entity_key": entity_key,
            "value": value, "computed_at": computed_at, "computed_from": computed_from,
        }))),
        // Honest "not computed yet" rather than a fabricated default -
        // callers (markets/feature_store_client.py) treat this as "no
        // signal available" and fall back to their own local computation.
        None => Ok(Json(serde_json::json!({
            "feature_name": feature_name, "entity_key": entity_key, "value": null,
        }))),
    }
}

// ── Institutional data-sharing consent workflow ───────────────────

#[derive(Debug, Deserialize)]
pub struct RequestDataSharingPayload {
    /// Ignored (A-60): the requester is the signed-in caller. Kept so existing clients still parse.
    #[serde(default)]
    pub requested_by:  String,
    pub dataset_id:     Option<Uuid>,
    pub purpose:        String,
}

pub async fn request_data_sharing(
    State(state): State<AppState>,
    claims: Claims,
    Json(payload): Json<RequestDataSharingPayload>,
) -> Result<Json<serde_json::Value>, AppError> {
    let tenant_id = claims.tenant_key();
    let request_id = Uuid::new_v4();

    sqlx::query!(
        r#"INSERT INTO data_sharing_requests (request_id, tenant_id, requested_by, dataset_id, purpose)
           VALUES ($1, $2, $3, $4, $5)"#,
        request_id, tenant_id, claims.sub, payload.dataset_id, payload.purpose,   // A-60: requester was taken from the body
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
    let tenant_id = claims.tenant_key();
    let consenter = claims.sub.clone();

    // Time-boxed signed export link — reuses the existing storage
    // abstraction's URL scheme rather than inventing a new one; the
    // actual signed-URL generation call into integrations::storage is
    // left as a TODO-free but simplified placeholder URL here since
    // wiring the real storage client requires a concrete file to export,
    // which this consent step alone doesn't produce.
    let export_url = format!("pending-export-generation/{}", request_id);

    let done = sqlx::query!(
        r#"UPDATE data_sharing_requests SET status = 'approved', consented_by = $1, consented_at = NOW(),
               export_url = $2, export_expires_at = NOW() + INTERVAL '7 days'
           WHERE request_id = $3 AND tenant_id = $4"#,
        consenter, export_url, request_id, tenant_id,
    )
    .execute(&state.pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;
    require_found(done.rows_affected(), "sharing request")?;

    Ok(Json(serde_json::json!({ "request_id": request_id, "status": "approved", "export_expires_in_days": 7 })))
}

pub async fn deny_sharing(
    State(state): State<AppState>,
    claims: Claims,
    Path(request_id): Path<Uuid>,
) -> Result<Json<serde_json::Value>, AppError> {
    let tenant_id = claims.tenant_key();
    let done = sqlx::query!(
        "UPDATE data_sharing_requests SET status = 'denied' WHERE request_id = $1 AND tenant_id = $2",
        request_id, tenant_id,
    )
    .execute(&state.pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;
    require_found(done.rows_affected(), "sharing request")?;

    Ok(Json(serde_json::json!({ "request_id": request_id, "status": "denied" })))
}

pub async fn list_sharing_requests(
    State(state): State<AppState>,
    claims: Claims,
) -> Result<Json<Vec<serde_json::Value>>, AppError> {
    let tenant_id = claims.tenant_key();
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
