// core/api/src/agent_scheduler.rs
//
// Scheduled agent runs (MASTER_WORK_QUEUE W14). An agent wakes on a recurrence and runs UNATTENDED through
// `agent_invocation::run_platform_agent`, the very same governed path as an interactive call: daily token budget,
// bounded steps, the approval gate, the audit trail, memory. Nothing here can bypass those.
//
// Unattended means nobody is watching, so two rules matter:
//   * A scheduled run that reaches a tool needing approval creates the approval request (a DIFFERENT person must
//     approve it) and stops. It never approves itself, and the schedule records `approval_pending`.
//   * Each due run is CLAIMED before it starts: one UPDATE advances `next_run_at` and only the caller whose UPDATE
//     changed the row proceeds. With several API instances polling the same table, exactly one runs each occurrence.
//     (The sibling workflow_schedules poller had no claim step, so two instances would each start the workflow.)
//     The trade-off is at-most-once: a process that dies mid-run does not retry that occurrence.

use axum::{extract::{Path, State}, Json};
use serde::Deserialize;
use serde_json::{json, Value};
use senti_chronos::Recurrence;
use sqlx::Row;
use uuid::Uuid;

use crate::auth::Claims;
use crate::error::AppError;
use crate::AppState;

/// Active schedules one user may hold.
const MAX_ACTIVE_PER_USER: i64 = 20;
const MAX_INPUT_CHARS: usize = 2000;
/// A single scheduled run is abandoned after this long (the schedule has already advanced).
const RUN_TIMEOUT_SECS: u64 = 120;

#[derive(Debug, Deserialize)]
pub struct CreateAgentSchedule {
    pub agent_key: String,
    pub input: String,
    pub recurrence: Recurrence,
}

/// The next occurrence after `now` for a stored recurrence; an unreadable one falls back to tomorrow rather than
/// leaving the schedule due forever (which would re-run it every poll).
pub fn next_run_after(recurrence: &Value, now: chrono::DateTime<chrono::Utc>) -> chrono::DateTime<chrono::Utc> {
    match serde_json::from_value::<Recurrence>(recurrence.clone()).ok().and_then(|r| r.next_after(now.date_naive()).ok()) {
        Some(next) => next.and_time(now.time()).and_utc(),
        None => now + chrono::Duration::days(1),
    }
}

/// How a finished run is recorded on the schedule, from the HTTP-shaped result of `run_platform_agent`.
pub fn status_of(result: &Result<(axum::http::StatusCode, Json<Value>), AppError>) -> (String, Option<String>, Option<Uuid>) {
    match result {
        Ok((status, Json(body))) => {
            let run_id = body.get("run_id").and_then(|v| v.as_str()).and_then(|s| Uuid::parse_str(s).ok());
            if *status == axum::http::StatusCode::ACCEPTED {
                // held for a human: the approval request exists, nothing was executed
                ("approval_pending".to_string(), None, run_id)
            } else {
                let stop = body.get("stop_reason").and_then(|v| v.as_str()).unwrap_or("completed");
                (if stop == "completed" { "ok".to_string() } else { stop.to_string() }, None, run_id)
            }
        }
        Err(AppError::RateLimited(m)) => ("budget_exhausted".to_string(), Some(m.clone()), None),
        Err(e) => ("error".to_string(), Some(format!("{e}")), None),
    }
}

/// What to tell a schedule's owner after an unattended run, if anything: (notification_type, title, body, priority).
pub fn owner_notice(status: &str, agent_key: &str, error: Option<&str>) -> Option<(&'static str, String, String, &'static str)> {
    match status {
        "approval_pending" => Some(("agent_schedule_held",
            format!("Scheduled {agent_key} run needs approval"),
            "A scheduled run asked to take an action that needs a second person's approval. Nothing was executed;              it is waiting in your approvals.".to_string(), "high")),
        "budget_exhausted" => Some(("agent_schedule_skipped",
            format!("Scheduled {agent_key} run skipped"),
            "Today's agent usage budget is used up, so the scheduled run did not happen.".to_string(), "normal")),
        "error" => Some(("agent_schedule_failed",
            format!("Scheduled {agent_key} run failed"),
            format!("The scheduled run could not finish: {}", error.unwrap_or("unknown error")), "normal")),
        _ => None,
    }
}

/// Claims a due schedule: advances `next_run_at` in ONE statement and returns the row only if THIS call changed it.
pub async fn claim_due(
    pg: &sqlx::PgPool,
    schedule_id: Uuid,
    now: chrono::DateTime<chrono::Utc>,
    next_run_at: chrono::DateTime<chrono::Utc>,
) -> Result<Option<sqlx::postgres::PgRow>, sqlx::Error> {
    sqlx::query(
        "UPDATE agent_schedules SET next_run_at = $3, last_run_at = $2, updated_at = NOW() \
         WHERE schedule_id = $1 AND is_active = TRUE AND next_run_at <= $2 \
         RETURNING schedule_id, tenant_key, user_hash, caller_tier, tenant_id, agent_key, input",
    )
    .bind(schedule_id).bind(now).bind(next_run_at)
    .fetch_optional(pg)
    .await
}

/// POST /api/v2/agents/schedules
pub async fn create_agent_schedule(
    State(state): State<AppState>,
    claims: Claims,
    Json(payload): Json<CreateAgentSchedule>,
) -> Result<Json<Value>, AppError> {
    let input = payload.input.trim();
    if input.is_empty() || input.chars().count() > MAX_INPUT_CHARS {
        return Err(AppError::Validation(format!("input must be 1 to {MAX_INPUT_CHARS} characters")));
    }
    let def = senti_core::tools::platform_state::AGENT_REGISTRY.get(&payload.agent_key)
        .ok_or_else(|| AppError::NotFound(format!("agent '{}' not found", payload.agent_key)))?;
    if !def.is_active {
        return Err(AppError::Validation(format!("agent '{}' is not active", payload.agent_key)));
    }
    // W21: internal agents are never scheduled from the public API, and tier refusals are recorded.
    crate::agent_governance::refuse_internal_agent_on_public_route(
        &state, &claims, &payload.agent_key, def.permissions.tier_required.as_deref(), "public_schedule",
    ).await?;
    crate::agent_governance::require_tier(&state, &claims, &payload.agent_key, def.permissions.tier_required.as_deref(), "public_schedule").await?;

    let tenant_key = crate::agent_governance::tenant_key(&claims);
    let active: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM agent_schedules WHERE tenant_key = $1 AND user_hash = $2 AND is_active",
    )
    .bind(&tenant_key).bind(&claims.sub)
    .fetch_one(&state.pg).await.map_err(|e| AppError::Internal(e.to_string()))?;
    if active >= MAX_ACTIVE_PER_USER {
        return Err(AppError::Validation(format!("you already have {MAX_ACTIVE_PER_USER} active agent schedules; disable one first")));
    }

    let recurrence_json = serde_json::to_value(&payload.recurrence).map_err(|e| AppError::Internal(e.to_string()))?;
    let now = senti_chronos::Chronos.utc_now();
    payload.recurrence.next_after(now.date_naive()).map_err(|e| AppError::Validation(format!("Invalid recurrence: {e}")))?;
    let next_run_at = next_run_after(&recurrence_json, now);

    let schedule_id: Uuid = sqlx::query_scalar(
        "INSERT INTO agent_schedules (tenant_key, user_hash, caller_tier, tenant_id, agent_key, input, recurrence, next_run_at) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8) RETURNING schedule_id",
    )
    .bind(&tenant_key).bind(&claims.sub).bind(&claims.tier).bind(&claims.tenant_id)
    .bind(&payload.agent_key).bind(input).bind(&recurrence_json).bind(next_run_at)
    .fetch_one(&state.pg).await.map_err(|e| AppError::Internal(e.to_string()))?;

    Ok(Json(json!({
        "schedule_id": schedule_id, "agent_key": payload.agent_key, "next_run_at": next_run_at,
        "note": "Runs unattended. If it needs an approval it will queue the request and stop; it never approves itself.",
    })))
}

/// GET /api/v2/agents/schedules: the caller's own schedules.
pub async fn list_agent_schedules(State(state): State<AppState>, claims: Claims) -> Result<Json<Value>, AppError> {
    let rows = sqlx::query(
        "SELECT schedule_id, agent_key, input, recurrence, next_run_at, last_run_at, last_status, last_error, last_run_id, is_active \
         FROM agent_schedules WHERE tenant_key = $1 AND user_hash = $2 ORDER BY created_at",
    )
    .bind(crate::agent_governance::tenant_key(&claims)).bind(&claims.sub)
    .fetch_all(&state.pg).await.map_err(|e| AppError::Internal(e.to_string()))?;
    let items: Vec<Value> = rows.iter().map(|r| json!({
        "schedule_id": r.get::<Uuid, _>("schedule_id"), "agent_key": r.get::<String, _>("agent_key"),
        "input": r.get::<String, _>("input"), "recurrence": r.get::<Value, _>("recurrence"),
        "next_run_at": r.get::<chrono::DateTime<chrono::Utc>, _>("next_run_at"),
        "last_run_at": r.get::<Option<chrono::DateTime<chrono::Utc>>, _>("last_run_at"),
        "last_status": r.get::<Option<String>, _>("last_status"), "last_error": r.get::<Option<String>, _>("last_error"),
        "last_run_id": r.get::<Option<Uuid>, _>("last_run_id"), "is_active": r.get::<bool, _>("is_active"),
    })).collect();
    Ok(Json(json!({ "schedules": items })))
}

/// DELETE /api/v2/agents/schedules/:id: stops one of the caller's own schedules.
pub async fn disable_agent_schedule(
    State(state): State<AppState>,
    claims: Claims,
    Path(schedule_id): Path<Uuid>,
) -> Result<Json<Value>, AppError> {
    let res = sqlx::query(
        "UPDATE agent_schedules SET is_active = FALSE, updated_at = NOW() \
         WHERE schedule_id = $1 AND tenant_key = $2 AND user_hash = $3 AND is_active",
    )
    .bind(schedule_id).bind(crate::agent_governance::tenant_key(&claims)).bind(&claims.sub)
    .execute(&state.pg).await.map_err(|e| AppError::Internal(e.to_string()))?;
    if res.rows_affected() == 0 {
        return Err(AppError::NotFound("no active schedule with that id for you".to_string()));
    }
    Ok(Json(json!({ "schedule_id": schedule_id, "status": "disabled" })))
}

/// Started once at boot (see main.rs). Polls for due schedules, claims each, runs it, records the outcome.
pub async fn run_agent_scheduler_loop(state: AppState, poll_interval_secs: u64) {
    let mut interval = tokio::time::interval(std::time::Duration::from_secs(poll_interval_secs));
    loop {
        interval.tick().await;
        if let Err(e) = poll_and_run_due(&state).await {
            tracing::error!("agent_schedules poll failed: {}", e);
        }
    }
}

async fn poll_and_run_due(state: &AppState) -> Result<(), sqlx::Error> {
    let now = senti_chronos::Chronos.utc_now();
    let due: Vec<(Uuid, Value)> = sqlx::query(
        "SELECT schedule_id, recurrence FROM agent_schedules WHERE is_active AND next_run_at <= $1 ORDER BY next_run_at LIMIT 50",
    )
    .bind(now)
    .fetch_all(&state.pg).await?
    .into_iter().map(|r| (r.get("schedule_id"), r.get("recurrence"))).collect();

    for (id, recurrence) in due {
        let next = next_run_after(&recurrence, now);
        // Another instance may have claimed it between the SELECT and now: then there is nothing for us to do.
        let Some(row) = claim_due(&state.pg, id, now, next).await? else { continue };
        run_claimed(state, &row).await;
    }
    Ok(())
}

async fn run_claimed(state: &AppState, row: &sqlx::postgres::PgRow) {
    let id: Uuid = row.get("schedule_id");
    let (user, tier): (String, String) = (row.get("user_hash"), row.get("caller_tier"));
    let tenant: Option<String> = row.get("tenant_id");
    let (agent_key, input): (String, String) = (row.get("agent_key"), row.get("input"));

    // The run acts as the person who created the schedule, with the tier they had then. It does not widen: the agent's
    // own tier requirement is checked again inside run_platform_agent against exactly these claims.
    let claims: Result<Claims, _> = serde_json::from_value(json!({
        "sub": user, "tier": tier, "mode": tier, "tenant_id": tenant, "exp": 0, "iat": 0, "jti": format!("scheduled-{id}"),
    }));
    let result = match claims {
        Ok(c) => match tokio::time::timeout(
            std::time::Duration::from_secs(RUN_TIMEOUT_SECS),
            crate::agent_invocation::run_platform_agent(state, &c, &agent_key, input),
        ).await {
            Ok(r) => r,
            Err(_) => Err(AppError::Internal(format!("scheduled run timed out after {RUN_TIMEOUT_SECS}s"))),
        },
        Err(e) => Err(AppError::Internal(format!("could not build the run identity: {e}"))),
    };

    let (status, error, run_id) = status_of(&result);
    if status == "error" {
        tracing::warn!(schedule_id = %id, agent = %agent_key, error = ?error, "scheduled agent run failed");
    }
    // Nobody is watching an unattended run, so tell the owner when it needs them: a held action waits for a
    // second person's approval, and an exhausted budget or error means the schedule did nothing this time.
    if let Some((kind, title, body, priority)) = owner_notice(&status, &agent_key, error.as_deref()) {
        if let Err(e) = crate::notification_center::persist_notification(
            &state.pg, &user, tenant.as_deref(), kind, &title, &body, "in_app", priority,
        ).await {
            tracing::warn!(schedule_id = %id, "could not notify the schedule owner: {e}");
        }
    }
    let _ = sqlx::query(
        "UPDATE agent_schedules SET last_status = $2, last_error = $3, last_run_id = $4, updated_at = NOW() WHERE schedule_id = $1",
    )
    .bind(id).bind(&status).bind(&error).bind(run_id)
    .execute(&state.pg).await;
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    #[test]
    fn owner_is_told_about_held_skipped_and_failed_runs_only() {
        assert_eq!(owner_notice("approval_pending", "banking.payment", None).unwrap().0, "agent_schedule_held");
        assert_eq!(owner_notice("budget_exhausted", "tax.vat", None).unwrap().0, "agent_schedule_skipped");
        let (_, _, body, _) = owner_notice("error", "tax.vat", Some("timed out")).unwrap();
        assert!(body.contains("timed out"));
        assert!(owner_notice("ok", "tax.vat", None).is_none());
        assert!(owner_notice("max_steps", "tax.vat", None).is_none());
    }
    use super::*;
    use axum::http::StatusCode;

    #[test]
    fn a_held_run_is_recorded_as_approval_pending_never_as_ok() {
        let held: Result<(StatusCode, Json<Value>), AppError> =
            Ok((StatusCode::ACCEPTED, Json(json!({ "run_id": Uuid::nil().to_string(), "stop_reason": "approval_required" }))));
        assert_eq!(status_of(&held).0, "approval_pending");
        let done: Result<(StatusCode, Json<Value>), AppError> = Ok((StatusCode::OK, Json(json!({ "stop_reason": "completed" }))));
        assert_eq!(status_of(&done).0, "ok");
        let limited: Result<(StatusCode, Json<Value>), AppError> = Ok((StatusCode::OK, Json(json!({ "stop_reason": "budget_exceeded" }))));
        assert_eq!(status_of(&limited).0, "budget_exceeded");
    }

    #[test]
    fn an_exhausted_daily_budget_and_other_failures_are_distinguished() {
        assert_eq!(status_of(&Err(AppError::RateLimited("used up".into()))).0, "budget_exhausted");
        let (s, e, _) = status_of(&Err(AppError::Forbidden("no".into())));
        assert_eq!(s, "error");
        assert!(e.unwrap().contains("no"));
    }

    #[test]
    fn the_next_run_is_in_the_future_and_a_bad_recurrence_falls_back_to_tomorrow() {
        let now = senti_chronos::Chronos.utc_now();
        assert!(next_run_after(&json!("Daily"), now) > now);
        assert!(next_run_after(&json!({ "EveryNDays": { "n": 7 } }), now) >= now + chrono::Duration::days(6));
        let fallback = next_run_after(&json!({ "nonsense": true }), now);
        assert_eq!(fallback, now + chrono::Duration::days(1), "never left due forever");
    }

    async fn pool() -> Option<sqlx::PgPool> {
        let url = std::env::var("DATABASE_URL").ok()?;
        let pg = sqlx::PgPool::connect(&url).await.ok()?;
        let ready: Option<String> = sqlx::query_scalar("SELECT to_regclass('agent_schedules')::text").fetch_one(&pg).await.ok()?;
        if ready.is_none() {
            eprintln!("skipping DB test: migration 20250101000118 is not applied to this database");
            return None;
        }
        Some(pg)
    }

    async fn insert_due(pg: &sqlx::PgPool, active: bool) -> Uuid {
        sqlx::query_scalar(
            "INSERT INTO agent_schedules (tenant_key, user_hash, caller_tier, agent_key, input, recurrence, next_run_at, is_active) \
             VALUES ($1, 'u', 'personal', 'tax.vat', 'check my VAT', '\"Daily\"'::jsonb, NOW() - interval '1 minute', $2) RETURNING schedule_id",
        )
        .bind(format!("t-{}", Uuid::new_v4())).bind(active)
        .fetch_one(pg).await.unwrap()
    }

    #[tokio::test]
    async fn thirty_pollers_racing_for_one_due_schedule_yield_exactly_one_run() {
        let Some(pg) = pool().await else { return };
        let id = insert_due(&pg, true).await;
        let now = senti_chronos::Chronos.utc_now();
        let next = now + chrono::Duration::days(1);
        let mut handles = Vec::new();
        for _ in 0..30 {
            let pg = pg.clone();
            handles.push(tokio::spawn(async move { claim_due(&pg, id, now, next).await.unwrap().is_some() }));
        }
        let mut winners = 0;
        for h in handles { if h.await.unwrap() { winners += 1; } }
        assert_eq!(winners, 1, "each due occurrence must run once, however many instances poll");
    }

    #[tokio::test]
    async fn a_claim_moves_the_schedule_into_the_future_so_it_is_not_due_again() {
        let Some(pg) = pool().await else { return };
        let id = insert_due(&pg, true).await;
        let now = senti_chronos::Chronos.utc_now();
        let next = now + chrono::Duration::days(1);
        assert!(claim_due(&pg, id, now, next).await.unwrap().is_some());
        assert!(claim_due(&pg, id, now, next).await.unwrap().is_none(), "second claim finds nothing due");
        let stored: chrono::DateTime<chrono::Utc> = sqlx::query_scalar("SELECT next_run_at FROM agent_schedules WHERE schedule_id = $1")
            .bind(id).fetch_one(&pg).await.unwrap();
        assert!(stored > now);
    }

    #[tokio::test]
    async fn a_disabled_schedule_cannot_be_claimed() {
        let Some(pg) = pool().await else { return };
        let id = insert_due(&pg, false).await;
        let now = senti_chronos::Chronos.utc_now();
        assert!(claim_due(&pg, id, now, now + chrono::Duration::days(1)).await.unwrap().is_none());
    }
}
