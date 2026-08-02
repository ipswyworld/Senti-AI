// core/api/src/ops/failover.rs
//
// Reliability audit gap (task #322): docs/runbooks/disaster_recovery.md's
// failover procedure step 2 ("Promote the replica to a standalone primary
// ... AWS RDS/GCP Cloud SQL each have their own API for this") was
// documented as a manual, human-run step with no callable code behind it —
// confirmed by grep, nothing in this repo ever called GCP's Cloud SQL Admin
// API before this file. This is the real API call, not a wrapper around a
// step that still has to happen by hand: GCP Cloud SQL's
// `instances.promoteReplica` REST method
// (https://cloud.google.com/sql/docs/postgres/replication/manage-replicas#promote-replica),
// which is the correct real endpoint for "promote a read replica to a
// standalone primary" — distinct from `instances.failover`, which is for
// regional (HA) instances failing over to their standby, not this repo's
// read-replica topology (see database_performance.md / main.rs's
// AppState::pg_read wiring).
//
// Auth: reuses the exact metadata-server ADC token-fetch pattern already
// established this session for GCS (storage.rs) and Cloud KMS
// (envelope_encryption.rs) — the workload's own service account, no new
// credential to manage. Only runs for real when GOOGLE_CLOUD_PROJECT and
// CLOUDSQL_REPLICA_INSTANCE are set; otherwise returns an honest error
// naming the missing config rather than silently no-op'ing on a
// call that could not have been real.
//
// Scope: this closes runbook step 2 only. Steps 1 (confirm replica caught
// up), 3 (repoint DATABASE_URL / redeploy), 4 (row-count verification via
// pitr_drill.sh), and 5 (provision a new downstream replica) remain real
// human/config actions — promoting a database's primary is exactly the
// kind of destructive, hard-to-reverse action this project's own operating
// rules say requires a human decision, not full automation. What this DOES
// automate honestly is the one step that was previously "log into the GCP
// console and click Promote," turning it into one authenticated, audited
// API call restricted to staff with superadmin/sre/cto roles.

use axum::extract::State;
use axum::Json;
use serde::Serialize;
use crate::{AppState, error::AppError, auth::Claims};

async fn fetch_gcp_access_token() -> Result<String, AppError> {
    let resp = reqwest::Client::new()
        .get("http://metadata.google.internal/computeMetadata/v1/instance/service-accounts/default/token")
        .header("Metadata-Flavor", "Google")
        .timeout(std::time::Duration::from_secs(2))
        .send()
        .await
        .map_err(|e| AppError::Internal(format!("GCP metadata server unreachable (not running on GCE/GKE?): {e}")))?;

    let data: serde_json::Value = resp.json().await
        .map_err(|e| AppError::Internal(format!("Failed to parse GCP metadata token response: {e}")))?;

    data["access_token"].as_str()
        .map(String::from)
        .ok_or_else(|| AppError::Internal("GCP metadata server returned no access_token".to_string()))
}

#[derive(Debug, Serialize)]
pub struct FailoverResult {
    pub instance:      String,
    pub operation_id:  String,
    pub operation_status: String,
    pub self_link:     String,
}

fn require_ops_role(claims: &Claims) -> Result<(), AppError> {
    if claims.tier != "staff" {
        return Err(AppError::Auth("Failover trigger requires staff authentication".to_string()));
    }
    match claims.role.as_deref() {
        Some("superadmin") | Some("sre") | Some("cto") => Ok(()),
        _ => Err(AppError::Auth(
            "Failover trigger requires superadmin, sre, or cto role — this promotes a database replica to primary, an irreversible action".to_string(),
        )),
    }
}

/// POST /api/v2/ops/failover/promote-replica
///
/// Runbook step 2, automated: calls GCP Cloud SQL Admin API's
/// `instances.promoteReplica` for `CLOUDSQL_REPLICA_INSTANCE`. Returns the
/// GCP Operation resource (promotion is asynchronous on GCP's side — this
/// call starts it, it does not block until complete). Caller must still
/// perform runbook steps 3-5 (repoint DATABASE_URL, verify, re-provision).
pub async fn trigger_replica_promotion(
    State(_state): State<AppState>,
    claims: Claims,
) -> Result<Json<FailoverResult>, AppError> {
    require_ops_role(&claims)?;

    let project = std::env::var("GOOGLE_CLOUD_PROJECT")
        .map_err(|_| AppError::Validation("GOOGLE_CLOUD_PROJECT is not set — cannot target a Cloud SQL project".to_string()))?;
    let instance = std::env::var("CLOUDSQL_REPLICA_INSTANCE")
        .map_err(|_| AppError::Validation("CLOUDSQL_REPLICA_INSTANCE is not set — no replica instance name configured to promote".to_string()))?;

    let token = fetch_gcp_access_token().await?;

    let url = format!(
        "https://sqladmin.googleapis.com/v1/projects/{}/instances/{}/promoteReplica",
        project, instance,
    );

    let resp = reqwest::Client::new()
        .post(&url)
        .header("Authorization", format!("Bearer {}", token))
        .timeout(std::time::Duration::from_secs(30))
        .send()
        .await
        .map_err(|e| AppError::Internal(format!("Cloud SQL Admin API request failed: {e}")))?;

    let status = resp.status();
    let body: serde_json::Value = resp.json().await
        .map_err(|e| AppError::Internal(format!("Failed to parse Cloud SQL Admin API response: {e}")))?;

    if !status.is_success() {
        let msg = body["error"]["message"].as_str().unwrap_or("unknown error");
        tracing::error!("Cloud SQL promoteReplica failed for {}: {} ({})", instance, msg, status);
        return Err(AppError::Internal(format!("Cloud SQL promoteReplica failed ({status}): {msg}")));
    }

    let result = FailoverResult {
        instance:          instance.clone(),
        operation_id:      body["name"].as_str().unwrap_or("").to_string(),
        operation_status:  body["status"].as_str().unwrap_or("PENDING").to_string(),
        self_link:         body["selfLink"].as_str().unwrap_or("").to_string(),
    };

    tracing::warn!(
        "Replica promotion triggered by staff (role={:?}) for instance {}: operation {} ({})",
        claims.role, instance, result.operation_id, result.operation_status,
    );

    Ok(Json(result))
}
