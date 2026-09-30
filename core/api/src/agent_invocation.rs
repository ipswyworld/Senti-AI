// core/api/src/agent_invocation.rs
//
// Layer 10: the real, reachable invocation path this whole fix was
// for. Before this file, the 404 real agent definitions had a real
// registry (core::tools::platform_state::AGENT_REGISTRY) and a real
// hydrator, but nothing in core/api ever called AgentHydrator::hydrate
// from a live request — confirmed directly: agents/runtime is dormant
// (its own doc comment says core/api has no dependency on it), and no
// other handler in this codebase referenced AGENT_REGISTRY at all
// before this file. "404 database rows describing employees who
// haven't been hired yet" (SENTI_ROADMAP.md's phrase) is what this
// closes: POST here, a real agent hydrates with a real resolved system
// prompt and real injected LLM/tool ports, and actually executes.
//
// Concurrency: every request builds its own fresh `Box<dyn BaseAgent>`
// via hydrate() (no shared mutable agent state), and the two injected
// ports (InferenceLlmPort/ExecutorToolPort) hold only Arc-shared,
// already-Send+Sync handles — N concurrent invocations, of the same or
// different agent keys, never contend on anything beyond what the
// underlying HTTP client / DB pool already handle safely.

use axum::extract::{State, Path};
use axum::Json;
use once_cell::sync::Lazy;
use serde::Deserialize;
use serde_json::json;
use std::collections::HashMap;
use std::sync::Arc;
use senti_agent_base::execution::AgentTask;
use senti_agent_registry::{AgentOverride, OverrideLoader, PromptResolver};
use senti_agent_registry::hydrator::AgentHydrator;
use crate::{AppState, error::AppError, auth::Claims};
use crate::agent_bridge::{InferenceLlmPort, ExecutorToolPort};

/// Real, once-per-process resolution of the agents/ directory — same
/// candidate-path search AGENT_REGISTRY itself already uses
/// (core/src/tools/platform_state.rs), so both agree on where the real
/// 404-agent tree actually lives regardless of which directory the
/// process was launched from.
// pub(crate) (task #161): main.rs reuses this exact candidate-path
// search for SentiAgentSystem::boot()'s agents_dir argument, rather than
// duplicating the same 3-line search a second time.
pub(crate) fn resolve_agents_dir() -> Option<std::path::PathBuf> {
    for candidate in ["agents", "../agents", "../../agents"] {
        let path = std::path::Path::new(candidate);
        if path.is_dir() {
            return Some(path.to_path_buf());
        }
    }
    None
}

/// Layer 12 fix (task #162): the real hand-authored system prompts for
/// the 41 Kenya-critical agents live at `registry/prompts/*.md`
/// (confirmed real on disk, and registry/CHARTER.md explicitly names
/// this as the intended home), not under `agents/`. This resolver
/// never looked there before, so all 41 real prompts were silently
/// falling through to synthesis. Same repo-root candidate-path search
/// as `resolve_agents_dir`, pointed at `registry/` instead.
fn resolve_registry_dir() -> Option<std::path::PathBuf> {
    for candidate in ["registry", "../registry", "../../registry"] {
        let path = std::path::Path::new(candidate);
        if path.is_dir() {
            return Some(path.to_path_buf());
        }
    }
    None
}

/// Real multi-directory resolution, `registry/` first — the real,
/// hand-authored prompts win over anything found under `agents/`,
/// matching registry/CHARTER.md's stated intent. An agent with no
/// real file under either directory still gets PromptResolver's real
/// deterministic synthesis fallback — this change only affects
/// resolution order/coverage, never removes the fallback.
static PROMPT_RESOLVER: Lazy<Option<PromptResolver>> = Lazy::new(|| {
    let mut search_dirs = Vec::new();
    if let Some(registry_dir) = resolve_registry_dir() {
        search_dirs.push(registry_dir);
    }
    if let Some(agents_dir) = resolve_agents_dir() {
        search_dirs.push(agents_dir);
    }
    if search_dirs.is_empty() {
        None
    } else {
        Some(PromptResolver::with_dirs(search_dirs))
    }
});

/// Real override registry — loaded once at first use (same lazy
/// pattern AGENT_REGISTRY uses), validated against the real base
/// definitions already in AGENT_REGISTRY at load time (OverrideLoader's
/// own real narrowing-only check).
static OVERRIDE_REGISTRY: Lazy<HashMap<String, AgentOverride>> = Lazy::new(|| {
    let Some(dir) = resolve_agents_dir() else { return HashMap::new() };
    let base_defs: HashMap<String, senti_agent_registry::definition::AgentDefinition> =
        senti_core::tools::platform_state::AGENT_REGISTRY.all()
            .into_iter().map(|d| (d.key.clone(), d)).collect();
    match OverrideLoader::load_all(&dir, &base_defs) {
        Ok(overrides) => overrides,
        Err(e) => {
            tracing::warn!(error = %e, "failed to load agent override layer — proceeding with zero overrides, base definitions unaffected");
            HashMap::new()
        }
    }
});

/// new_additions.md Phase 1 (items 1+2): build a per-template context
/// block from the tenant's configured template. Reads the tenant's
/// template_type (tenant_workspace_config) and joins it to that
/// template's `terminology` + `ai_domain_hints` (business_template_catalog,
/// migration 000110). Returns None when there's no template row or both
/// fields are empty, so the agent prompt is only ever grown for a tenant
/// that genuinely has industry context to add - never padded with noise.
///
/// Runtime query (not the compile-checked macro) deliberately: matches
/// the style already used throughout workspace_config.rs for this exact
/// table, and avoids a compile-time coupling to a brand-new column.
async fn template_context_prefix(pg: &sqlx::PgPool, tenant_id: &str) -> Option<String> {
    use sqlx::Row;
    let row = sqlx::query(
        "SELECT c.terminology, c.ai_domain_hints \
         FROM tenant_workspace_config w \
         JOIN business_template_catalog c ON c.template_key = w.template_type \
         WHERE w.tenant_id = $1"
    )
    .bind(tenant_id)
    .fetch_optional(pg)
    .await
    .ok()
    .flatten()?;

    let terminology: serde_json::Value = row.try_get("terminology").unwrap_or(serde_json::json!({}));
    let hints: Vec<String> = row.try_get("ai_domain_hints").unwrap_or_default();

    let mut lines: Vec<String> = Vec::new();

    if let Some(map) = terminology.as_object() {
        let pairs: Vec<String> = map.iter()
            .filter_map(|(concept, word)| word.as_str().map(|w| format!("call a \"{}\" a \"{}\"", concept, w)))
            .collect();
        if !pairs.is_empty() {
            lines.push(format!("Use this business's own terminology: {}.", pairs.join("; ")));
        }
    }

    if !hints.is_empty() {
        lines.push(format!("Domain focus for this business: {}.", hints.join("; ")));
    }

    if lines.is_empty() {
        None
    } else {
        Some(format!("[Business context]\n{}", lines.join("\n")))
    }
}

#[derive(Debug, Deserialize)]
pub struct InvokeAgentPayload {
    pub input: String,
}

/// POST /api/v2/agents/:key/invoke — the real invocation endpoint.
/// `:key` matches AgentDefinition.key (e.g. "accounting.payroll").
pub async fn invoke_agent(
    State(state): State<AppState>,
    claims: Claims,
    Path(agent_key): Path<String>,
    Json(payload): Json<InvokeAgentPayload>,
) -> Result<(axum::http::StatusCode, Json<serde_json::Value>), AppError> {
    let def = senti_core::tools::platform_state::AGENT_REGISTRY.get(&agent_key)
        .ok_or_else(|| AppError::NotFound(format!("agent '{}' not found in the real agent registry", agent_key)))?;

    // Agent fleet audit W3 (AGENT_FLEET_AUDIT_2026-09-14.md §3.16):
    // `is_active` was read only for the listing output below and never
    // enforced here, so deactivating an agent did not stop it executing.
    if !def.is_active {
        return Err(AppError::Validation(format!("agent '{}' is not active", agent_key)));
    }

    // Agent fleet audit W21 (AGENT_FLEET_AUDIT_2026-09-14.md 3.19): this endpoint authenticated the
    // caller but never compared tiers, so any personal-tier user could invoke all 207 internal agents
    // (team.cfo, team.ciso, team.superadmin). The rule (hierarchy, staff-aware, internal = staff-only,
    // fail closed) lives in senti-agent-registry so it is unit-tested without a database.
    if !senti_agent_registry::permissions::caller_may_invoke(def.permissions.tier_required.as_deref(), &claims.tier) {
        tracing::warn!(
            agent = %agent_key,
            caller_tier = %claims.tier,
            required_tier = ?def.permissions.tier_required,
            "agent access denied: caller tier is below the agent's tier_required"
        );
        return Err(AppError::Forbidden(format!("agent '{}' is not available to your account tier", agent_key)));
    }

    let tenant_id = claims.tenant_id.clone();
    let mut system_prompt = PROMPT_RESOLVER.as_ref()
        .map(|r| r.resolve(&def))
        .unwrap_or_else(|| PromptResolver::synthesize(&def));

    // new_additions.md Phase 1 (1+2): if this caller is a business tenant
    // on a known template, prepend that template's industry vocabulary and
    // domain-focus hints (migration 000110). This is what lets one generic
    // tax.vat agent speak to a SACCO about "members" and to a landlord
    // about "tenants" without a separate agent per industry. No-op for
    // callers with no tenant, no template row, or an all-empty template.
    if let Some(tid) = tenant_id.as_deref() {
        if let Some(prefix) = template_context_prefix(&state.pg, tid).await {
            system_prompt = format!("{}\n\n{}", prefix, system_prompt);
        }
    }

    let override_entry = OVERRIDE_REGISTRY.get(&agent_key);

    let llm = Arc::new(InferenceLlmPort::new(state.inference.clone()));
    let tools = Arc::new(ExecutorToolPort::new(state.pg.clone(), claims.sub.clone()));

    let mut agent = AgentHydrator::hydrate(
        &def, system_prompt, tenant_id.as_deref(), override_entry, llm, tools,
    ).map_err(|e| AppError::Validation(format!("could not hydrate agent '{}': {}", agent_key, e)))?;

    agent.initialize().await
        .map_err(|e| AppError::Internal(format!("agent '{}' failed to initialize: {:?}", agent_key, e)))?;

    // W22: today's token budget for this tenant (or personal user). An exhausted budget is refused HERE, before
    // any model call. Otherwise it becomes the run's own cap, so a run can never spend past what is left.
    let tenant_key = crate::agent_governance::tenant_key(&claims);
    let token_budget = crate::agent_governance::run_token_budget(&state.pg, &tenant_key).await
        .map_err(|e| AppError::Internal(format!("could not read the agent token budget: {}", e)))?;
    if token_budget == 0 {
        return Err(AppError::RateLimited("The daily AI usage budget for this account is used up; it resets tomorrow.".to_string()));
    }

    // W2/W5/W6: bounded multi-step loop, a tool gate driven by the agent's permissions (money tools are always
    // held for a second person), and an audit row written before every tool runs.
    let governance = Arc::new(senti_agent_base::execution::Governance {
        limits: senti_agent_base::execution::RunLimits {
            max_steps: senti_agent_base::execution::DEFAULT_MAX_STEPS,
            max_tokens: token_budget,
        },
        gate: Arc::new(crate::agent_governance::PermissionToolGate {
            agent_requires_approval: def.permissions.requires_approval,
        }),
        audit: Arc::new(crate::agent_governance::PgAuditSink::new(state.pg.clone(), tenant_key.clone(), agent_key.clone())),
    });

    let task = AgentTask {
        input: payload.input, tenant_id, mission_id: None,
        actor: Some(claims.sub.clone()), governance: Some(governance),
    };
    let output = agent.execute(task).await
        .map_err(|e| AppError::Internal(format!("agent '{}' execution failed: {:?}", agent_key, e)))?;

    crate::agent_governance::record_usage(&state.pg, &tenant_key, output.est_tokens).await;

    // A held tool call becomes an approval request a DIFFERENT person must approve; nothing has been executed.
    let mut status = axum::http::StatusCode::OK;
    let mut pending = serde_json::Value::Null;
    if let Some(p) = &output.pending_approval {
        let request_id = crate::agent_governance::create_tool_approval(
            &state.pg, &tenant_key, &claims.sub, &agent_key, &output.run_id, p,
        ).await.map_err(|e| AppError::Internal(format!("could not create the approval request: {}", e)))?;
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
        "tools_invoked": output.tools_invoked.iter().map(|t| json!({
            "tool_key": t.tool_key, "success": t.success,
        })).collect::<Vec<_>>(),
        "unresolved_tool_request": output.unresolved_tool_request,
        "pending_approval": pending,
        "usage": {
            "steps": output.steps, "llm_calls": output.llm_calls,
            "est_tokens": output.est_tokens, "duration_ms": output.duration_ms,
        },
    }))))
}

/// GET /api/v2/agents/:key — real detail lookup, useful for a caller to
/// confirm an agent exists / is active / see its real tool bindings
/// before invoking it.
pub async fn get_agent_definition(
    claims: Claims,
    Path(agent_key): Path<String>,
) -> Result<Json<serde_json::Value>, AppError> {
    let def = senti_core::tools::platform_state::AGENT_REGISTRY.get(&agent_key)
        .ok_or_else(|| AppError::NotFound(format!("agent '{}' not found", agent_key)))?;

    // Same W21 gate as invoke_agent: this returned any agent's purpose and tool bindings, including the
    // 207 internal ones, to any authenticated customer.
    if !senti_agent_registry::permissions::caller_may_invoke(def.permissions.tier_required.as_deref(), &claims.tier) {
        return Err(AppError::Forbidden(format!("agent '{}' is not available to your account tier", agent_key)));
    }

    Ok(Json(json!({
        "key": def.key, "display_name": def.display_name, "department": def.department,
        "purpose": def.purpose, "is_active": def.is_active,
        "tools": def.tools.iter().map(|t| t.tool_key.clone()).collect::<Vec<_>>(),
        "template": format!("{:?}", def.template),
    })))
}
