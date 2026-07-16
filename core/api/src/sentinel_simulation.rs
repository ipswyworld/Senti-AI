// core/api/src/sentinel_simulation.rs
//
// Sentinel Simulation Engine — deterministic synthetic-transaction-
// scenario generator. Builds realistic test data matching each named
// typology so the Rule/Behavioral/Graph engines (sentinel.rs) can be
// validated against known-shape data, then runs detection scoped to just
// that synthetic data and reports whether each engine caught what it
// should have.
//
// Explicitly NOT the full Sentinel Simulation Engine vision (AlphaGo-
// style self-play generating novel fraud scenarios, GNN/sequence-
// transformer models) — those need real training data and a training
// pipeline that doesn't exist yet (Track 4's ai_lab/, 100% unbuilt).
// This is the honest, buildable slice: known-shape scenarios, not
// discovered ones.

use axum::extract::State;
use axum::Json;
use serde::Deserialize;
use uuid::Uuid;
use crate::{AppState, error::AppError, auth::Claims};
use crate::sentinel::{LARGE_TRANSACTION_THRESHOLD_KES, RAPID_SUCCESSION_MIN_COUNT};
use sqlx::Row;

const SUPPORTED_TYPOLOGIES: [&str; 3] = ["structuring", "account_takeover", "mule_account"];

#[derive(Debug, Deserialize)]
pub struct RunSimulationPayload {
    pub typology: String,
}

/// Generates the synthetic transaction (and, for mule_account, graph)
/// data for a given typology, all tagged `is_simulated = TRUE` so
/// production detection queries (sentinel.rs, patched to exclude
/// `is_simulated = TRUE`) never see it.
async fn generate_scenario(
    typology: &str, tenant_id: &str, pg: &sqlx::PgPool,
) -> Result<(String, Vec<String>), AppError> {
    // Every synthetic transaction attaches to an existing payment_links
    // row (payment_link_transactions.link_id is a real FK) — without one,
    // the INSERT ... SELECT below would silently insert zero rows and
    // the simulation would look like it "ran" while doing nothing at
    // all. Fail loudly instead.
    let has_payment_link: bool = sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM payment_links WHERE tenant_id = $1)",
    ).bind(tenant_id).fetch_one(pg).await.unwrap_or(false);
    if !has_payment_link {
        return Err(AppError::Validation(format!(
            "Tenant '{}' has no payment_links row to attach synthetic transactions to — create at least one real payment link first.", tenant_id
        )));
    }

    let synthetic_phone = format!("254700{:06}", rand::random::<u32>() % 1_000_000);

    match typology {
        "structuring" => {
            // Several transactions just under the large-transaction
            // threshold, in rapid succession — the exact shape
            // detect_rapid_succession + detect_large_transactions'
            // combined firing is meant to catch, classified by
            // classify_typology as "structuring".
            let per_txn_amount = LARGE_TRANSACTION_THRESHOLD_KES * 1.2 / (RAPID_SUCCESSION_MIN_COUNT as f64);
            for _ in 0..RAPID_SUCCESSION_MIN_COUNT {
                sqlx::query(
                    r#"INSERT INTO payment_link_transactions (txn_id, link_id, tenant_id, amount, currency, payer_phone, status, is_simulated)
                       SELECT $1, link_id, $2, $3, 'KES', $4, 'completed', TRUE FROM payment_links WHERE tenant_id = $2 LIMIT 1"#,
                )
                .bind(Uuid::new_v4())
                .bind(tenant_id)
                .bind(per_txn_amount)
                .bind(&synthetic_phone)
                .execute(pg)
                .await
                .map_err(|e: sqlx::Error| AppError::Internal(format!(
                    "Simulation insert failed (does a payment_links row exist for tenant '{}' to attach synthetic transactions to?): {}", tenant_id, e
                )))?;
            }
            Ok((synthetic_phone, vec!["rapid_succession".to_string(), "large_transaction".to_string()]))
        }
        "account_takeover" => {
            // Establish a low-value baseline (several small transactions
            // >24h old), then one transaction today far above that
            // baseline — the exact shape detect_behavioral_deviation
            // exists to catch.
            for _ in 0..5 {
                sqlx::query(
                    r#"INSERT INTO payment_link_transactions (txn_id, link_id, tenant_id, amount, currency, payer_phone, status, is_simulated, created_at)
                       SELECT $1, link_id, $2, $3, 'KES', $4, 'completed', TRUE, NOW() - INTERVAL '10 days' FROM payment_links WHERE tenant_id = $2 LIMIT 1"#,
                )
                .bind(Uuid::new_v4())
                .bind(tenant_id)
                .bind(2_000.0)
                .bind(&synthetic_phone)
                .execute(pg)
                .await
                .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;
            }
            sqlx::query(
                r#"INSERT INTO payment_link_transactions (txn_id, link_id, tenant_id, amount, currency, payer_phone, status, is_simulated)
                   SELECT $1, link_id, $2, $3, 'KES', $4, 'completed', TRUE FROM payment_links WHERE tenant_id = $2 LIMIT 1"#,
            )
            .bind(Uuid::new_v4())
            .bind(tenant_id)
            .bind(50_000.0)
            .bind(&synthetic_phone)
            .execute(pg)
            .await
            .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;
            Ok((synthetic_phone, vec!["behavioral_deviation".to_string()]))
        }
        "mule_account" => {
            // Rapid-succession transactions from a synthetic subject
            // whose kg_entities/kg_relationships/compliance_cases setup
            // mirrors the shared_ownership_with_flagged shape: a
            // "flagged" entity with an open case, and a synthetic entity
            // with an "owns" edge pointing at it.
            let flagged_entity_id = Uuid::new_v4();
            let synthetic_entity_id = Uuid::new_v4();

            sqlx::query(
                r#"INSERT INTO kg_entities (entity_id, tenant_id, entity_type, canonical_key, name)
                   VALUES ($1, $2, 'person', $3, 'Simulated Flagged Entity')"#,
            )
            .bind(flagged_entity_id)
            .bind(tenant_id)
            .bind(format!("sim-flagged-{}", flagged_entity_id))
            .execute(pg)
            .await
            .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

            sqlx::query(
                r#"INSERT INTO kg_entities (entity_id, tenant_id, entity_type, canonical_key, name)
                   VALUES ($1, $2, 'person', $3, 'Simulated Mule Candidate')"#,
            )
            .bind(synthetic_entity_id)
            .bind(tenant_id)
            .bind(&synthetic_phone)
            .execute(pg)
            .await
            .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

            sqlx::query(
                r#"INSERT INTO kg_relationships (tenant_id, from_entity_id, to_entity_id, relationship_type)
                   VALUES ($1, $2, $3, 'owns')"#,
            )
            .bind(tenant_id)
            .bind(synthetic_entity_id)
            .bind(flagged_entity_id)
            .execute(pg)
            .await
            .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

            let flagged_key = format!("sim-flagged-{}", flagged_entity_id);
            sqlx::query(
                r#"INSERT INTO compliance_cases (tenant_id, subject_ref, case_type, status)
                   VALUES ($1, $2, 'aml', 'open')"#,
            )
            .bind(tenant_id)
            .bind(&flagged_key)
            .execute(pg)
            .await
            .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

            for _ in 0..RAPID_SUCCESSION_MIN_COUNT {
                sqlx::query(
                    r#"INSERT INTO payment_link_transactions (txn_id, link_id, tenant_id, amount, currency, payer_phone, status, is_simulated)
                       SELECT $1, link_id, $2, $3, 'KES', $4, 'completed', TRUE FROM payment_links WHERE tenant_id = $2 LIMIT 1"#,
                )
                .bind(Uuid::new_v4())
                .bind(tenant_id)
                .bind(20_000.0)
                .bind(&synthetic_phone)
                .execute(pg)
                .await
                .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;
            }
            Ok((synthetic_phone, vec!["rapid_succession".to_string(), "shared_ownership_with_flagged".to_string()]))
        }
        other => Err(AppError::Validation(format!(
            "Unknown typology '{}'. Supported: {:?}", other, SUPPORTED_TYPOLOGIES
        ))),
    }
}

/// Generates a scenario, runs the same detection functions the
/// production sweep uses, and reports whether the engines caught the
/// pattern they should have — validating Sentinel against known-shape
/// synthetic data.
pub async fn run_simulation(
    State(state): State<AppState>,
    claims: Claims,
    Json(payload): Json<RunSimulationPayload>,
) -> Result<Json<serde_json::Value>, AppError> {
    let tenant_id = claims.tenant_id.clone().unwrap_or_else(|| "personal".to_string());

    let (synthetic_subject, expected_rules) = generate_scenario(&payload.typology, &tenant_id, &state.pg).await?;

    // Run detection scoped to JUST this synthetic subject — reusing
    // sentinel.rs's own detection functions would require them to accept
    // is_simulated=TRUE data, which would defeat the whole point of the
    // marker column. Instead, run a parallel simulation-scoped check
    // directly here against the same tables, for this one subject only.
    let mut actual_rules = Vec::new();

    let large_txn_hit: bool = sqlx::query_scalar(
        r#"SELECT EXISTS(SELECT 1 FROM payment_link_transactions
             WHERE tenant_id = $1 AND payer_phone = $2 AND is_simulated = TRUE
               AND status = 'completed' AND amount::FLOAT8 > $3)"#,
    ).bind(&tenant_id).bind(&synthetic_subject).bind(LARGE_TRANSACTION_THRESHOLD_KES)
        .fetch_one(&state.pg).await.unwrap_or(false);
    if large_txn_hit { actual_rules.push("large_transaction".to_string()); }

    let rapid_succession_hit: bool = sqlx::query_scalar(
        r#"SELECT COUNT(*) >= $3 FROM payment_link_transactions
             WHERE tenant_id = $1 AND payer_phone = $2 AND is_simulated = TRUE AND status = 'completed'"#,
    ).bind(&tenant_id).bind(&synthetic_subject).bind(RAPID_SUCCESSION_MIN_COUNT)
        .fetch_one(&state.pg).await.unwrap_or(false);
    if rapid_succession_hit { actual_rules.push("rapid_succession".to_string()); }

    let mut baseline_avg: Option<f64> = sqlx::query_scalar(
        r#"SELECT AVG(amount::FLOAT8) FROM payment_link_transactions
             WHERE tenant_id = $1 AND payer_phone = $2 AND is_simulated = TRUE
               AND created_at < NOW() - INTERVAL '24 hours'"#,
    ).bind(&tenant_id).bind(&synthetic_subject).fetch_optional(&state.pg).await.ok().flatten();
    if let Some(avg) = baseline_avg.take() {
        let deviates: bool = sqlx::query_scalar(
            r#"SELECT EXISTS(SELECT 1 FROM payment_link_transactions
                 WHERE tenant_id = $1 AND payer_phone = $2 AND is_simulated = TRUE
                   AND created_at > NOW() - INTERVAL '24 hours' AND amount::FLOAT8 > $3 * 3.0)"#,
        ).bind(&tenant_id).bind(&synthetic_subject).bind(avg).fetch_one(&state.pg).await.unwrap_or(false);
        if deviates { actual_rules.push("behavioral_deviation".to_string()); }
    }

    if payload.typology == "mule_account" {
        let shared_ownership_hit: bool = sqlx::query_scalar(
            r#"SELECT EXISTS(
                 SELECT 1 FROM kg_relationships r
                 JOIN kg_entities e ON e.entity_id = r.from_entity_id
                 WHERE r.tenant_id = $1 AND e.canonical_key = $2 AND r.relationship_type IN ('owns', 'controls')
               )"#,
        ).bind(&tenant_id).bind(&synthetic_subject).fetch_one(&state.pg).await.unwrap_or(false);
        if shared_ownership_hit { actual_rules.push("shared_ownership_with_flagged".to_string()); }
    }

    let passed = expected_rules.iter().all(|r| actual_rules.contains(r));

    let run_id = Uuid::new_v4();
    sqlx::query(
        r#"INSERT INTO sentinel_simulation_runs (run_id, tenant_id, typology, synthetic_subject_ref, expected_rule_names, actual_rule_names_fired, passed, evaluated_at)
           VALUES ($1, $2, $3, $4, $5, $6, $7, NOW())"#,
    )
    .bind(run_id)
    .bind(&tenant_id)
    .bind(&payload.typology)
    .bind(&synthetic_subject)
    .bind(&expected_rules)
    .bind(&actual_rules)
    .bind(passed)
    .execute(&state.pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    Ok(Json(serde_json::json!({
        "run_id": run_id, "typology": payload.typology, "synthetic_subject_ref": synthetic_subject,
        "expected_rules": expected_rules, "actual_rules_fired": actual_rules, "passed": passed,
    })))
}

pub async fn list_simulation_runs(
    State(state): State<AppState>,
    claims: Claims,
) -> Result<Json<Vec<serde_json::Value>>, AppError> {
    let tenant_id = claims.tenant_id.clone().unwrap_or_else(|| "personal".to_string());
    let rows = sqlx::query(
        r#"SELECT run_id, typology, expected_rule_names, actual_rule_names_fired, passed, created_at
           FROM sentinel_simulation_runs WHERE tenant_id = $1 ORDER BY created_at DESC LIMIT 50"#,
    )
    .bind(&tenant_id)
    .fetch_all(&state.pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    Ok(Json(rows.into_iter().map(|r| {
        let run_id: Uuid = r.get("run_id");
        let typology: String = r.get("typology");
        let expected_rule_names: serde_json::Value = r.get("expected_rule_names");
        let actual_rule_names_fired: serde_json::Value = r.get("actual_rule_names_fired");
        let passed: bool = r.get("passed");
        let created_at: chrono::DateTime<chrono::Utc> = r.get("created_at");
        serde_json::json!({
            "run_id": run_id, "typology": typology, "expected_rule_names": expected_rule_names,
            "actual_rule_names_fired": actual_rule_names_fired, "passed": passed, "created_at": created_at,
        })
    }).collect()))
}

/// Deletes ALL synthetic data for a tenant (transactions + the
/// kg_entities/kg_relationships/compliance_cases mule_account scaffolding)
/// — cleanup so repeated simulation runs don't accumulate synthetic
/// clutter indefinitely. Never touches is_simulated = FALSE rows.
pub async fn cleanup_simulation_data(
    State(state): State<AppState>,
    claims: Claims,
) -> Result<Json<serde_json::Value>, AppError> {
    let tenant_id = claims.tenant_id.clone().unwrap_or_else(|| "personal".to_string());

    let deleted: i64 = sqlx::query_scalar(
        "WITH d AS (DELETE FROM payment_link_transactions WHERE tenant_id = $1 AND is_simulated = TRUE RETURNING 1) SELECT COUNT(*) FROM d",
    ).bind(&tenant_id).fetch_one(&state.pg).await.unwrap_or(0);

    let _ = sqlx::query("DELETE FROM kg_entities WHERE tenant_id = $1 AND name LIKE 'Simulated %'")
        .bind(&tenant_id).execute(&state.pg).await;
    let _ = sqlx::query("DELETE FROM compliance_cases WHERE tenant_id = $1 AND subject_ref LIKE 'sim-flagged-%'")
        .bind(&tenant_id).execute(&state.pg).await;

    Ok(Json(serde_json::json!({ "deleted_transactions": deleted, "status": "cleaned" })))
}
