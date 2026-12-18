// core/api/src/agent_governance.rs
//
// The database-backed halves of the agent engine's governance ports (MASTER_WORK_QUEUE W5, W6, W22).
// `agents/base/src/execution.rs` owns the loop and the rules; this file supplies what it deliberately does
// not have: Postgres for the audit trail and usage counters, and the agent's permissions for the approval gate.
//
//   PgAuditSink        writes one agent_run_audit row per event. The engine writes ToolAllowed BEFORE a tool
//                      runs and refuses to run it if this write fails.
//   PermissionToolGate decides Allow / RequiresApproval / Deny per tool call from the agent's definition and the
//                      tool's tier (W12): Action-tier tools (money, external effects) are ALWAYS held, and refused
//                      outright to an agent that does not declare `can_act` / `can_transact`.
//   usage helpers      per-tenant (or per-personal-user) daily estimated-token budget.
//   approvals          a held tool call becomes an approval_requests row; once a DIFFERENT person approves it
//                      (existing maker-checker flow), the requester executes it exactly once.

use async_trait::async_trait;
use axum::{extract::{Path, State}, Json};
use senti_agent_base::errors::AgentError;
use senti_agent_base::execution::{
    AgentTask, AuditEvent, AuditSink, GateDecision, PendingApproval, ToolGate, ToolPort, DEFAULT_MAX_TOKENS,
};
use serde_json::{json, Value};
use sqlx::Row;
use uuid::Uuid;

use crate::agent_bridge::ExecutorToolPort;
use crate::auth::Claims;
use crate::error::AppError;
use crate::AppState;

/// Daily estimated-token cap per tenant (or per personal user). Override with AGENT_DAILY_TOKEN_CAP.
const DEFAULT_DAILY_TOKEN_CAP: u64 = 2_000_000;
/// How long a held tool call can wait for a human to approve it.
const APPROVAL_TTL_HOURS: i32 = 24;

/// The key usage and audit rows are filed under: the tenant id, or a per-user key for callers with no tenant.
/// A per-user key also means nobody else's approval scope matches it, so a tenant-less caller can never get a
/// held tool approved (fail closed) - see `approve_request`, which only decides requests in the approver's tenant.
pub fn tenant_key(claims: &Claims) -> String {
    match claims.tenant_id.as_deref() {
        Some(t) if !t.is_empty() => t.to_string(),
        _ => format!("personal:{}", claims.sub),
    }
}

/// W21: every refused invocation leaves a durable `access_denied` row in agent_run_audit (migration 126), not only
/// a log line. Written on the owner pool: the refusal happens before any tenant-scoped work, and the row must land
/// even when the caller's own tenant context would hide it. Never fails the request: the refusal stands either way.
pub async fn record_access_denied(state: &AppState, tenant_key: &str, actor: &str, agent_key: &str, detail: Value) {
    tracing::warn!(agent = %agent_key, actor = %actor, detail = %detail, "agent access denied");
    crate::observability::metrics::record_agent_access_denied(access_denied_label(&detail));
    let res = sqlx::query(
        "INSERT INTO agent_run_audit (run_id, tenant_key, actor, agent_key, kind, detail) \
         VALUES ($1, $2, $3, $4, 'access_denied', $5)",
    )
    .bind(Uuid::new_v4())
    .bind(tenant_key)
    .bind(actor)
    .bind(agent_key)
    .bind(&detail)
    .execute(&state.pg_owner)
    .await;
    if let Err(e) = res {
        crate::observability::metrics::record_agent_governance_write_failure("access_denied");
        tracing::error!(error = %e, agent = %agent_key, "could not record the access_denied audit row");
    }
}

/// The metric label for a refusal: one of the fixed reasons this file and agent_invocation.rs write, never free text.
fn access_denied_label(detail: &Value) -> &'static str {
    match detail.get("reason").and_then(|r| r.as_str()) {
        Some("tier") => "tier",
        Some("internal_agent_on_public_route") => "internal_agent_on_public_route",
        Some("service_scope") => "service_scope",
        _ => "other",
    }
}

/// W21 (owner decision 2026-12-10): the public entry points (invoke, missions, schedules) refuse `internal` agents for
/// every caller, staff included; those run only on `/internal/v2/agents/:key/invoke` with a service-account key.
pub async fn refuse_internal_agent_on_public_route(
    state: &AppState,
    claims: &Claims,
    agent_key: &str,
    tier_required: Option<&str>,
    route: &str,
) -> Result<(), AppError> {
    if !senti_agent_registry::permissions::is_internal_agent(tier_required) {
        return Ok(());
    }
    record_access_denied(
        state, &tenant_key(claims), &claims.sub, agent_key,
        json!({ "reason": "internal_agent_on_public_route", "route": route, "caller_tier": claims.tier }),
    ).await;
    Err(AppError::Forbidden(format!(
        "agent '{agent_key}' is an internal agent; it runs only on the internal route with a service account"
    )))
}

/// The W21 tier gate on the public entry points, with the refusal recorded.
pub async fn require_tier(
    state: &AppState,
    claims: &Claims,
    agent_key: &str,
    tier_required: Option<&str>,
    route: &str,
) -> Result<(), AppError> {
    if senti_agent_registry::permissions::caller_may_invoke(tier_required, &claims.tier) {
        return Ok(());
    }
    record_access_denied(
        state, &tenant_key(claims), &claims.sub, agent_key,
        json!({ "reason": "tier", "route": route, "caller_tier": claims.tier, "required_tier": tier_required }),
    ).await;
    Err(AppError::Forbidden(format!("agent '{agent_key}' is not available to your account tier")))
}

pub fn daily_token_cap() -> u64 {
    std::env::var("AGENT_DAILY_TOKEN_CAP").ok().and_then(|v| v.parse().ok()).unwrap_or(DEFAULT_DAILY_TOKEN_CAP)
}

/// Per-run token cap: the lesser of the platform default and what is left of today's budget.
/// Returns 0 when the budget is used up, which the caller turns into a 429 before any model call.
pub async fn run_token_budget(pg: &sqlx::PgPool, tenant_key: &str) -> Result<u64, sqlx::Error> {
    let used: i64 = sqlx::query_scalar(
        "SELECT COALESCE(SUM(est_tokens), 0)::BIGINT FROM agent_usage_daily WHERE tenant_key = $1 AND day = CURRENT_DATE",
    )
    .bind(tenant_key)
    .fetch_one(pg)
    .await?;
    let remaining = daily_token_cap().saturating_sub(used.max(0) as u64);
    Ok(remaining.min(DEFAULT_MAX_TOKENS))
}

/// Adds a finished run's estimated tokens to today's counter (one atomic upsert).
pub async fn record_usage(pg: &sqlx::PgPool, tenant_key: &str, est_tokens: u64) {
    let res = sqlx::query(
        "INSERT INTO agent_usage_daily (tenant_key, day, est_tokens, runs) VALUES ($1, CURRENT_DATE, $2, 1) \
         ON CONFLICT (tenant_key, day) DO UPDATE \
            SET est_tokens = agent_usage_daily.est_tokens + EXCLUDED.est_tokens, runs = agent_usage_daily.runs + 1",
    )
    .bind(tenant_key)
    .bind(est_tokens as i64)
    .execute(pg)
    .await;
    if let Err(e) = res {
        // Accounting is not allowed to fail a request that already succeeded, but it must not vanish silently.
        crate::observability::metrics::record_agent_governance_write_failure("usage");
        tracing::error!(error = %e, tenant = tenant_key, est_tokens, "could not record agent token usage");
    }
}

pub struct PgAuditSink {
    pg:         sqlx::PgPool,
    tenant_key: String,
    agent_key:  String,
}

impl PgAuditSink {
    pub fn new(pg: sqlx::PgPool, tenant_key: String, agent_key: String) -> Self {
        Self { pg, tenant_key, agent_key }
    }
}

#[async_trait]
impl AuditSink for PgAuditSink {
    async fn record(&self, event: AuditEvent) -> Result<(), AgentError> {
        let run_id = Uuid::parse_str(&event.run_id).map_err(|_| AgentError::Runtime)?;
        sqlx::query(
            "INSERT INTO agent_run_audit (run_id, tenant_key, mission_id, actor, agent_key, kind, detail) \
             VALUES ($1, $2, $3, $4, $5, $6, $7)",
        )
        .bind(run_id)
        .bind(&self.tenant_key)
        .bind(&event.mission_id)
        .bind(&event.actor)
        .bind(&self.agent_key)
        .bind(event.kind.as_str())
        .bind(&event.detail)
        .execute(&self.pg)
        .await
        .map(|_| ())
        .map_err(|e| {
            crate::observability::metrics::record_agent_governance_write_failure("audit");
            tracing::error!(error = %e, kind = event.kind.as_str(), "agent audit insert failed");
            AgentError::Runtime
        })
    }
}

/// Tools that move money or send it out of the platform. These always need a human approval, whatever the agent
/// definition says, because an agent acting on model output must never be the only thing between a prompt and a
/// payment. Matched on the tool key, deliberately broad: a false positive costs one approval click, a false
/// negative costs money.
pub fn moves_money(tool_key: &str) -> bool {
    // One definition, shared with the tool executor's backstop (senti_core::tools::money).
    senti_core::tools::money::moves_money(tool_key)
}

pub struct PermissionToolGate {
    /// `permissions.requires_approval` from the agent's definition: every action this agent takes is held.
    pub agent_requires_approval: bool,
    /// `capabilities` from the agent's definition (W12): `can_act` / `can_transact` unlock Action-tier tools, which
    /// are then still held for approval every time. Empty for tenant (studio) agents.
    pub capabilities: Vec<String>,
}

#[async_trait]
impl ToolGate for PermissionToolGate {
    async fn decide(&self, tool_key: &str, _params: &Value, _task: &AgentTask) -> GateDecision {
        use senti_core::tools::tiers;
        // W12: an Action-tier tool the agent has not declared it may use is refused, not queued for approval.
        if let Some(problem) = tiers::capability_problem(tool_key, &self.capabilities) {
            return GateDecision::Deny(problem);
        }
        if tiers::tier_of(tool_key) == tiers::ToolTier::Action {
            return GateDecision::RequiresApproval(if moves_money(tool_key) {
                format!("'{}' moves money, so a second person must approve it", tool_key)
            } else {
                format!("'{}' acts outside Senti, so a second person must approve it", tool_key)
            });
        }
        if moves_money(tool_key) {
            return GateDecision::RequiresApproval(format!("'{}' moves money, so a second person must approve it", tool_key));
        }
        if self.agent_requires_approval {
            return GateDecision::RequiresApproval("this agent's actions require approval".to_string());
        }
        GateDecision::Allow
    }
}

/// Turns a held tool call into a pending approval request and returns its id.
pub async fn create_tool_approval(
    pg: &sqlx::PgPool,
    tenant_key: &str,
    requested_by: &str,
    agent_key: &str,
    run_id: &str,
    pending: &PendingApproval,
) -> Result<Uuid, sqlx::Error> {
    let row = sqlx::query(
        "INSERT INTO approval_requests (tenant_id, operation_type, operation_data, source_id, requested_by, expires_at, trace_id) \
         VALUES ($1, 'agent_tool', $2, $3, $4, NOW() + make_interval(hours => $5), $3) RETURNING request_id",
    )
    .bind(tenant_key)
    .bind(json!({ "agent_key": agent_key, "tool_key": pending.tool_key, "params": pending.params, "reason": pending.reason }))
    .bind(run_id)
    .bind(requested_by)
    .bind(APPROVAL_TTL_HOURS)
    .fetch_one(pg)
    .await?;
    row.try_get("request_id")
}

/// Sets up one governed run: refuses an exhausted daily budget (429) BEFORE any model call, then returns the
/// governance (step limit, token cap = what is left today, permission gate, audit sink) and the tenant key the run
/// is filed under. Shared by platform-agent and studio-agent invocation so both behave identically.
pub async fn begin_governed_run(
    state: &AppState,
    claims: &Claims,
    agent_key: &str,
    agent_requires_approval: bool,
    agent_capabilities: &[String],
) -> Result<(std::sync::Arc<senti_agent_base::execution::Governance>, String), AppError> {
    let tenant = tenant_key(claims);
    let token_budget = run_token_budget(&state.pg, &tenant).await
        .map_err(|e| AppError::Internal(format!("could not read the agent token budget: {}", e)))?;
    if token_budget == 0 {
        crate::observability::metrics::record_agent_budget_refusal();
        return Err(AppError::RateLimited("The daily AI usage budget for this account is used up; it resets tomorrow.".to_string()));
    }
    let governance = std::sync::Arc::new(senti_agent_base::execution::Governance {
        limits: senti_agent_base::execution::RunLimits {
            max_steps: senti_agent_base::execution::DEFAULT_MAX_STEPS,
            max_tokens: token_budget,
        },
        gate: std::sync::Arc::new(PermissionToolGate { agent_requires_approval, capabilities: agent_capabilities.to_vec() }),
        audit: std::sync::Arc::new(PgAuditSink::new(state.pg.clone(), tenant.clone(), agent_key.to_string())),
    });
    Ok((governance, tenant))
}

/// Finishes a governed run: records the usage, turns a held tool call into an approval request a DIFFERENT person
/// must approve (nothing has executed), and builds the HTTP response (202 when an approval is pending).
pub async fn finish_governed_run(
    state: &AppState,
    claims: &Claims,
    agent_key: &str,
    tenant: &str,
    output: &senti_agent_base::execution::AgentOutput,
) -> Result<(axum::http::StatusCode, Json<Value>), AppError> {
    record_usage(&state.pg, tenant, output.est_tokens).await;
    crate::observability::metrics::record_agent_run(output.stop_reason.as_str(), output.steps, output.est_tokens);

    let mut status = axum::http::StatusCode::OK;
    let mut pending = Value::Null;
    if let Some(p) = &output.pending_approval {
        let request_id = create_tool_approval(&state.pg, tenant, &claims.sub, agent_key, &output.run_id, p)
            .await
            .map_err(|e| AppError::Internal(format!("could not create the approval request: {}", e)))?;
        status = axum::http::StatusCode::ACCEPTED;
        pending = json!({
            "request_id": request_id, "tool_key": p.tool_key, "reason": p.reason,
            "next": "Ask an approver in your workspace to approve this request, then POST /api/v2/agents/approvals/{request_id}/execute",
        });
    }
    Ok((status, Json(json!({
        "agent_key": agent_key,
        "run_id": output.run_id,
        "response": output.response,
        "stop_reason": output.stop_reason.as_str(),
        "tools_invoked": output.tools_invoked.iter().map(|t| json!({ "tool_key": t.tool_key, "success": t.success })).collect::<Vec<_>>(),
        "unresolved_tool_request": output.unresolved_tool_request,
        "pending_approval": pending,
        "usage": {
            "steps": output.steps, "llm_calls": output.llm_calls,
            "est_tokens": output.est_tokens, "duration_ms": output.duration_ms,
        },
    }))))
}

/// Why a tenant-authored (studio) agent may NOT be given this tool, or None if it may. A studio agent's tool list is
/// free text written by a tenant user, and the tool executor does not check tiers itself, so without this a studio
/// agent could be handed internal `team.*` / `platform.*` tools or tools reserved for a higher tier than the caller.
pub fn studio_tool_problem(tool_key: &str, caller_tier: &str) -> Option<String> {
    use senti_core::tools::schema::UserTierRequired;
    let Some(def) = senti_core::tools::registry::TOOL_REGISTRY.get(tool_key) else {
        return Some(format!("'{tool_key}' is not a known tool"));
    };
    if tool_key.starts_with("team.") || tool_key.starts_with("platform.") {
        return Some(format!("'{tool_key}' is an internal Senti tool and cannot be given to a tenant agent"));
    }
    // W12: a studio agent declares no capabilities, so it can never be cleared to act (move money, file, dispatch).
    if senti_core::tools::tiers::tier_of(tool_key) == senti_core::tools::tiers::ToolTier::Action {
        return Some(format!("'{tool_key}' is an action tool (it moves money or acts outside Senti) and cannot be given to a tenant agent"));
    }
    let ok = match def.schema.requires_tier {
        UserTierRequired::Any => true,
        UserTierRequired::Business => matches!(caller_tier, "business" | "institutional" | "staff"),
        UserTierRequired::Institutional => matches!(caller_tier, "institutional" | "staff"),
    };
    if ok { None } else { Some(format!("'{tool_key}' needs a higher account tier than yours")) }
}

/// Consumes an approved agent-tool request with ONE atomic UPDATE. Returns its stored data and the approver, or
/// None if it is not approved, not this requester's, not in this tenant, expired, or already consumed. Because
/// the status flip and the check are the same statement, concurrent callers cannot both get Some.
pub async fn claim_approved_tool(
    pg: &sqlx::PgPool,
    request_id: Uuid,
    tenant: &str,
    requester: &str,
) -> Result<Option<(Value, Option<String>)>, sqlx::Error> {
    let row = sqlx::query(
        "UPDATE approval_requests SET status = 'consumed' \
         WHERE request_id = $1 AND tenant_id = $2 AND operation_type = 'agent_tool' \
           AND status = 'approved' AND requested_by = $3 AND expires_at > NOW() \
         RETURNING operation_data, approved_by",
    )
    .bind(request_id)
    .bind(tenant)
    .bind(requester)
    .fetch_optional(pg)
    .await?;
    row.map(|r| Ok((r.try_get("operation_data")?, r.try_get("approved_by").ok().flatten()))).transpose()
}

/// POST /api/v2/agents/approvals/:request_id/execute
///
/// Runs a tool call that an agent held back and a different person approved. The approval is consumed by ONE
/// atomic UPDATE, so it can run at most once even if this endpoint is hit concurrently. Only the person who
/// asked can execute it, in the same tenant, before it expires, and only if the agent is still active, still
/// bound to that tool, and the caller still has the tier to use the agent.
pub async fn execute_approved_tool(
    State(state): State<AppState>,
    claims: Claims,
    Path(request_id): Path<Uuid>,
) -> Result<Json<Value>, AppError> {
    let tenant = tenant_key(&claims);

    let (data, approved_by) = claim_approved_tool(&state.pg, request_id, &tenant, &claims.sub)
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?
    .ok_or_else(|| AppError::NotFound(
        "No approved, unexpired agent action with that id for you (it may be pending, rejected, expired or already executed)".to_string(),
    ))?;

    let agent_key = data["agent_key"].as_str().unwrap_or_default().to_string();
    let tool_key = data["tool_key"].as_str().unwrap_or_default().to_string();
    let params = data["params"].clone();

    // The world may have changed since it was approved: re-check the agent, its binding and the caller's tier.
    let def = senti_core::tools::platform_state::AGENT_REGISTRY.get(&agent_key)
        .ok_or_else(|| AppError::NotFound(format!("agent '{}' no longer exists", agent_key)))?;
    if !def.is_active {
        return Err(AppError::Validation(format!("agent '{}' is no longer active", agent_key)));
    }
    if !def.tools.iter().any(|t| t.tool_key == tool_key) {
        return Err(AppError::Forbidden(format!("agent '{}' is no longer bound to '{}'", agent_key, tool_key)));
    }
    if !senti_agent_registry::permissions::caller_may_invoke(def.permissions.tier_required.as_deref(), &claims.tier) {
        return Err(AppError::Forbidden(format!("agent '{}' is not available to your account tier", agent_key)));
    }
    // W12: the agent must still declare the capability the tool's tier needs.
    if let Some(problem) = senti_core::tools::tiers::capability_problem(&tool_key, &def.capabilities) {
        return Err(AppError::Forbidden(problem));
    }

    let sink = PgAuditSink::new(state.pg.clone(), tenant.clone(), agent_key.clone());
    let run_id = request_id.to_string();
    let audit = |kind, detail| AuditEvent {
        run_id: run_id.clone(), tenant_id: claims.tenant_id.clone(), mission_id: None,
        actor: Some(claims.sub.clone()), kind, detail,
    };
    use senti_agent_base::execution::AuditKind;

    // Same fail-closed rule as the loop: no audit row, no execution.
    sink.record(audit(AuditKind::ToolAllowed, json!({
        "tool": tool_key, "params": params, "via": "approved_request", "approved_by": approved_by,
    })))
    .await
    .map_err(|_| AppError::Internal("the action was not performed because it could not be recorded in the audit log".to_string()))?;

    let tools = ExecutorToolPort::new(state.pg.clone(), claims.sub.clone());
    let result = tools.call(&tool_key, params).await;
    let success = result.is_ok();
    let _ = sink.record(audit(AuditKind::ToolResult, json!({ "tool": tool_key, "success": success, "via": "approved_request" }))).await;

    match result {
        Ok(v) => Ok(Json(json!({ "request_id": request_id, "agent_key": agent_key, "tool_key": tool_key, "result": v }))),
        // The approval is already consumed: a failed money action must be re-requested, never silently retried.
        Err(_) => Err(AppError::Internal(format!(
            "the approved action '{}' failed; the approval has been used, so request it again if you still need it", tool_key
        ))),
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn access_denied_metric_label_is_a_fixed_set() {
        assert_eq!(access_denied_label(&json!({"reason": "tier"})), "tier");
        assert_eq!(access_denied_label(&json!({"reason": "service_scope"})), "service_scope");
        assert_eq!(
            access_denied_label(&json!({"reason": "internal_agent_on_public_route"})),
            "internal_agent_on_public_route"
        );
        // Anything else, including attacker-shaped text, collapses to one label (no unbounded series).
        assert_eq!(access_denied_label(&json!({"reason": "x".repeat(500)})), "other");
        assert_eq!(access_denied_label(&json!({})), "other");
    }

    #[test]
    fn money_tools_are_recognised_broadly() {
        for k in ["payments.mpesa_stk_push", "bank.transfer", "banking.disburse_loan", "sacco.payout_dividends", "payments.refund"] {
            assert!(moves_money(k), "{k} should need approval");
        }
    }

    #[test]
    fn read_only_and_calculation_tools_are_not_held() {
        for k in ["fee.vat", "fee.paye", "bank.nim", "sacco.member_statement", "gen.excel_paye_schedule", "payments.mpesa_status"] {
            // payments.* is held wholesale on purpose, so mpesa_status IS held; everything else is free.
            assert_eq!(moves_money(k), k.starts_with("payments."), "{k}");
        }
    }

    #[tokio::test]
    async fn an_agent_that_requires_approval_holds_every_tool() {
        let gate = PermissionToolGate { agent_requires_approval: true, capabilities: vec![] };
        let d = gate.decide("fee.vat", &json!({}), &AgentTask::new("x")).await;
        assert!(matches!(d, GateDecision::RequiresApproval(_)));
    }

    #[tokio::test]
    async fn an_ordinary_agent_runs_ordinary_tools_but_not_money_tools() {
        let gate = PermissionToolGate { agent_requires_approval: false, capabilities: vec!["can_transact".into()] };
        assert_eq!(gate.decide("fee.vat", &json!({}), &AgentTask::new("x")).await, GateDecision::Allow);
        assert!(matches!(
            gate.decide("payments.mpesa_stk_push", &json!({}), &AgentTask::new("x")).await,
            GateDecision::RequiresApproval(_)
        ));
    }

    #[tokio::test]
    async fn an_agent_without_the_action_capability_is_refused_action_tools_not_queued() {
        let task = AgentTask::new("x");
        let plain = PermissionToolGate { agent_requires_approval: false, capabilities: vec!["can_reason".into(), "can_use_tools".into()] };
        assert!(matches!(plain.decide("payments.mpesa_stk_push", &json!({}), &task).await, GateDecision::Deny(_)));
        // an unregistered tool key is Action (fail closed): refused without can_act ...
        assert!(matches!(plain.decide("kra.file_vat_return", &json!({}), &task).await, GateDecision::Deny(_)));
        // ... and, with can_act, held for a person rather than run
        let actor = PermissionToolGate { agent_requires_approval: false, capabilities: vec!["can_act".into()] };
        assert!(matches!(actor.decide("kra.file_vat_return", &json!({}), &task).await, GateDecision::RequiresApproval(_)));
        // can_act does not unlock money tools: that needs can_transact
        assert!(matches!(actor.decide("payments.mpesa_stk_push", &json!({}), &task).await, GateDecision::Deny(_)));
        // read-only and calculation tools are untouched by the tier rule
        assert_eq!(plain.decide("know.tax_rate_lookup", &json!({}), &task).await, GateDecision::Allow);
        assert_eq!(plain.decide("fee.vat", &json!({}), &task).await, GateDecision::Allow);
    }

    /// W12 binding rule over the REAL 404-agent catalog: every agent bound to an Action-tier tool declares the
    /// capability that tool needs. Without it the gate refuses the tool, so a binding without the capability is dead.
    #[test]
    fn every_agent_bound_to_an_action_tool_declares_the_capability_it_needs() {
        let agents = senti_core::tools::platform_state::AGENT_REGISTRY.all();
        if agents.is_empty() {
            eprintln!("skipping: the agents/ directory was not found from this working directory");
            return;
        }
        let mut problems = Vec::new();
        for def in &agents {
            for t in &def.tools {
                // ghost keys (bound but never registered) fail at execution anyway; this rule is about real tools
                if senti_core::tools::registry::TOOL_REGISTRY.get(&t.tool_key).is_none() {
                    continue;
                }
                if let Some(p) = senti_core::tools::tiers::capability_problem(&t.tool_key, &def.capabilities) {
                    problems.push(format!("{}: {}", def.key, p));
                }
            }
        }
        assert!(problems.is_empty(), "agents bound to action tools without the capability:\n{}", problems.join("\n"));
    }

    // ---- against a real Postgres (skipped when DATABASE_URL is unset or the migration is not applied) ----

    async fn test_pool() -> Option<sqlx::PgPool> {
        let url = std::env::var("DATABASE_URL").ok()?;
        let pg = sqlx::PgPool::connect(&url).await.ok()?;
        let ready: Option<String> = sqlx::query_scalar("SELECT to_regclass('agent_run_audit')::text").fetch_one(&pg).await.ok()?;
        if ready.is_none() {
            eprintln!("skipping DB test: migration 20250101000111 is not applied to this database");
            return None;
        }
        Some(pg)
    }

    fn unique(prefix: &str) -> String { format!("{}-{}", prefix, Uuid::new_v4()) }

    #[tokio::test]
    async fn the_daily_budget_shrinks_with_usage_and_reaches_zero() {
        let Some(pg) = test_pool().await else { return };
        let t = unique("budget");
        assert_eq!(run_token_budget(&pg, &t).await.unwrap(), DEFAULT_MAX_TOKENS, "fresh tenant gets the full per-run cap");
        record_usage(&pg, &t, daily_token_cap() - 5_000).await;
        assert_eq!(run_token_budget(&pg, &t).await.unwrap(), 5_000, "only what is left today");
        record_usage(&pg, &t, 5_000).await;
        assert_eq!(run_token_budget(&pg, &t).await.unwrap(), 0, "exhausted: refused before any model call");
        record_usage(&pg, &t, 999_999).await; // overshoot must not underflow
        assert_eq!(run_token_budget(&pg, &t).await.unwrap(), 0);
    }

    #[tokio::test]
    async fn audit_rows_are_written_and_can_be_read_back_in_order() {
        let Some(pg) = test_pool().await else { return };
        let t = unique("audit");
        let sink = PgAuditSink::new(pg.clone(), t.clone(), "tax.vat".to_string());
        let run = Uuid::new_v4();
        for kind in [senti_agent_base::execution::AuditKind::RunStarted, senti_agent_base::execution::AuditKind::ToolAllowed] {
            sink.record(AuditEvent {
                run_id: run.to_string(), tenant_id: Some(t.clone()), mission_id: None, actor: Some("u1".into()),
                kind, detail: json!({"tool": "fee.vat"}),
            }).await.unwrap();
        }
        let kinds: Vec<String> = sqlx::query_scalar("SELECT kind FROM agent_run_audit WHERE run_id = $1 ORDER BY audit_id")
            .bind(run).fetch_all(&pg).await.unwrap();
        assert_eq!(kinds, vec!["run_started", "tool_allowed"]);
    }

    #[tokio::test]
    async fn an_audit_row_with_a_bad_run_id_is_rejected_so_the_tool_would_not_run() {
        let Some(pg) = test_pool().await else { return };
        let sink = PgAuditSink::new(pg, unique("bad"), "tax.vat".to_string());
        let res = sink.record(AuditEvent {
            run_id: "not-a-uuid".into(), tenant_id: None, mission_id: None, actor: None,
            kind: senti_agent_base::execution::AuditKind::ToolAllowed, detail: json!({}),
        }).await;
        assert!(res.is_err());
    }

    #[tokio::test]
    async fn a_held_tool_call_is_approved_by_someone_else_then_claimed_exactly_once() {
        let Some(pg) = test_pool().await else { return };
        let tenant = unique("t");
        let pending = PendingApproval { tool_key: "payments.mpesa_stk_push".into(), params: json!({"amount": 500}), reason: "moves money".into() };
        let id = create_tool_approval(&pg, &tenant, "maker", "banking.payment", &Uuid::new_v4().to_string(), &pending).await.unwrap();

        // pending: cannot be claimed
        assert!(claim_approved_tool(&pg, id, &tenant, "maker").await.unwrap().is_none());

        // a checker approves it (same UPDATE the approvals endpoint issues)
        sqlx::query("UPDATE approval_requests SET status = 'approved', approved_by = 'checker', approved_at = NOW() WHERE request_id = $1")
            .bind(id).execute(&pg).await.unwrap();

        // wrong requester and wrong tenant cannot claim it
        assert!(claim_approved_tool(&pg, id, &tenant, "someone-else").await.unwrap().is_none());
        assert!(claim_approved_tool(&pg, id, "another-tenant", "maker").await.unwrap().is_none());

        // the requester claims it once, with the stored tool and params
        let (data, approver) = claim_approved_tool(&pg, id, &tenant, "maker").await.unwrap().expect("first claim wins");
        assert_eq!(data["tool_key"], "payments.mpesa_stk_push");
        assert_eq!(data["params"]["amount"], 500);
        assert_eq!(approver.as_deref(), Some("checker"));
        assert!(claim_approved_tool(&pg, id, &tenant, "maker").await.unwrap().is_none(), "second claim is refused");
    }

    #[tokio::test]
    async fn thirty_concurrent_claims_of_one_approval_yield_exactly_one_execution() {
        let Some(pg) = test_pool().await else { return };
        let tenant = unique("race");
        let pending = PendingApproval { tool_key: "payments.mpesa_stk_push".into(), params: json!({}), reason: "x".into() };
        let id = create_tool_approval(&pg, &tenant, "maker", "banking.payment", &Uuid::new_v4().to_string(), &pending).await.unwrap();
        sqlx::query("UPDATE approval_requests SET status = 'approved', approved_by = 'checker' WHERE request_id = $1")
            .bind(id).execute(&pg).await.unwrap();

        let mut handles = Vec::new();
        for _ in 0..30 {
            let (pg, tenant) = (pg.clone(), tenant.clone());
            handles.push(tokio::spawn(async move { claim_approved_tool(&pg, id, &tenant, "maker").await.unwrap().is_some() }));
        }
        let mut wins = 0;
        for h in handles { if h.await.unwrap() { wins += 1; } }
        assert_eq!(wins, 1, "a single-use approval must run once, however many callers race");
    }

    #[tokio::test]
    async fn an_expired_approval_cannot_be_claimed() {
        let Some(pg) = test_pool().await else { return };
        let tenant = unique("exp");
        let pending = PendingApproval { tool_key: "payments.x".into(), params: json!({}), reason: "x".into() };
        let id = create_tool_approval(&pg, &tenant, "maker", "banking.payment", &Uuid::new_v4().to_string(), &pending).await.unwrap();
        sqlx::query("UPDATE approval_requests SET status = 'approved', approved_by = 'checker', expires_at = NOW() - interval '1 minute' WHERE request_id = $1")
            .bind(id).execute(&pg).await.unwrap();
        assert!(claim_approved_tool(&pg, id, &tenant, "maker").await.unwrap().is_none());
    }

    /// A static `/agents/approvals/...` route next to `/agents/:key/...` is only legal if the router allows a
    /// static segment beside a parameter. axum panics when the router is BUILT if it does not, and nothing else
    /// in the test suite builds the real router, so pin it here.
    #[test]
    fn the_execute_route_coexists_with_the_agent_key_routes() {
        use axum::{routing::{get, post}, Router};
        async fn h() {}
        let _router: Router = Router::new()
            .route("/api/v2/agents/:key", get(h))
            .route("/api/v2/agents/:key/invoke", post(h))
            .route("/api/v2/agents/:key/lifecycle", get(h))
            .route("/api/v2/agents/approvals/:request_id/execute", post(h))
            .route("/api/v2/agents/route", post(h))
            .route("/api/v2/studio/agents/:id/invoke", post(h));
    }

    #[test]
    fn tenantless_callers_get_a_per_user_key_nobody_else_can_approve() {
        let claims = |tenant: Value| -> crate::auth::Claims {
            serde_json::from_value(json!({
                "sub": "user-1", "tier": "business", "mode": "business", "tenant_id": tenant,
                "exp": 0, "iat": 0, "jti": "j",
            })).unwrap()
        };
        assert_eq!(tenant_key(&claims(Value::Null)), "personal:user-1");
        assert_eq!(tenant_key(&claims(json!(""))), "personal:user-1", "an empty tenant is not a tenant");
        assert_eq!(tenant_key(&claims(json!("acme"))), "acme");
    }

    #[test]
    fn studio_agents_cannot_be_given_internal_or_higher_tier_tools() {
        // internal namespaces are refused at every tier, even staff-adjacent customer tiers
        assert!(studio_tool_problem("team.dataset_stats", "institutional").is_some());
        assert!(studio_tool_problem("platform.tool_catalog", "institutional").is_some());
        // unknown tools are refused
        assert!(studio_tool_problem("fee.no_such_tool", "business").is_some());
        // an ordinary calculator is fine for everyone
        assert!(studio_tool_problem("fee.vat", "personal").is_none());
        // W12: action tools (money, external effects) are never given to a tenant agent, at any tier
        assert!(studio_tool_problem("payments.mpesa_stk_push", "institutional").is_some());
        assert!(studio_tool_problem("payments.mpesa_status", "personal").is_none(), "a status lookup is read-only");
        // agent.* chains are registered as Business-tier: refused to a personal caller, allowed to business and above
        assert!(studio_tool_problem("agent.tax_filing", "personal").is_some());
        assert!(studio_tool_problem("agent.tax_filing", "business").is_none());
        assert!(studio_tool_problem("agent.tax_filing", "institutional").is_none());
    }
}
