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
        // Resolved: a child template also carries its parents' words and hints.
        "SELECT r.terminology, r.ai_domain_hints \
         FROM tenant_workspace_config w \
         CROSS JOIN LATERAL resolve_business_template(w.template_type) r \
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
    let tier_required = senti_core::tools::platform_state::AGENT_REGISTRY.get(&agent_key)
        .ok_or_else(|| AppError::NotFound(format!("agent '{}' not found in the real agent registry", agent_key)))?
        .permissions.tier_required.clone();
    crate::agent_governance::refuse_internal_agent_on_public_route(
        &state, &claims, &agent_key, tier_required.as_deref(), "public_invoke",
    ).await?;
    run_platform_agent(&state, &claims, &agent_key, payload.input).await
}

/// POST /internal/v2/agents/:key/invoke — W21 (owner decision 2026-12-10): the only route that runs Senti's 207
/// `internal` (team/platform) agents. It takes no user token: the caller is a service account
/// (`X-Service-Account-Key`, hashed at rest, revocable) holding `agents:invoke_internal` plus `agent_scope:<s>` for
/// every scope the agent declares. `/internal/*` is also behind the mTLS client-certificate check. The run itself goes
/// through the same governed path as any other (budget, bounded steps, approval gate, audit trail), filed under the
/// account's tenant, or under its own `personal:svc:<id>` key when it has none.
pub async fn invoke_internal_agent(
    State(state): State<AppState>,
    service: crate::auth::service_account::ServiceAccount,
    Path(agent_key): Path<String>,
    Json(payload): Json<InvokeAgentPayload>,
) -> Result<(axum::http::StatusCode, Json<serde_json::Value>), AppError> {
    let def = senti_core::tools::platform_state::AGENT_REGISTRY.get(&agent_key)
        .ok_or_else(|| AppError::NotFound(format!("agent '{}' not found in the real agent registry", agent_key)))?;
    let claims = service_account_claims(&service);

    // Customer-facing agents keep their own route, so this one cannot become a way around tier checks or billing.
    if !senti_agent_registry::permissions::is_internal_agent(def.permissions.tier_required.as_deref()) {
        return Err(AppError::Validation(format!(
            "agent '{agent_key}' is not an internal agent; call /api/v2/agents/{agent_key}/invoke instead"
        )));
    }
    if let Some(missing) = senti_agent_registry::permissions::service_scope_problem(&def.permissions.scopes, &service.scopes) {
        crate::agent_governance::record_access_denied(
            &state, &crate::agent_governance::tenant_key(&claims), &claims.sub, &agent_key,
            json!({ "reason": "service_scope", "route": "internal_invoke", "service_account": service.name, "missing_scope": missing }),
        ).await;
        return Err(AppError::Forbidden(format!("service account '{}' lacks the scope '{missing}'", service.name)));
    }
    tracing::info!(agent = %agent_key, service_account = %service.name, "internal agent invoked by service account");
    run_platform_agent(&state, &claims, &agent_key, payload.input).await
}

/// The principal a service-account run is governed and audited as. `staff` tier satisfies the internal tier gate
/// (the scope gate above is what actually admits the account); `sub` names the account, never a person.
fn service_account_claims(service: &crate::auth::service_account::ServiceAccount) -> Claims {
    Claims {
        sub:       format!("svc:{}", service.service_account_id),
        tier:      "staff".to_string(),
        mode:      "staff".to_string(),
        tenant_id: service.tenant_id.clone(),
        exp:       0,
        iat:       0,
        jti:       uuid::Uuid::new_v4().to_string(),
        role:      Some("service_account".to_string()),
        branch_id: None,
    }
}

/// Runs one platform agent for `claims`, through the full governed path (tier check, daily budget, bounded steps,
/// approval gate, audit trail, memory). The HTTP endpoint and the scheduler (W14) both call this, so an unattended run
/// can never skip anything an interactive one is subject to.
pub async fn run_platform_agent(
    state: &AppState,
    claims: &Claims,
    agent_key: &str,
    input: String,
) -> Result<(axum::http::StatusCode, Json<serde_json::Value>), AppError> {
    run_platform_agent_for_mission(state, claims, agent_key, input, None).await
}

/// `run_platform_agent` as one task of a dispatched mission (W24/W10): identical governance, and every audit row the
/// run writes carries `mission_id`.
pub async fn run_platform_agent_for_mission(
    state: &AppState,
    claims: &Claims,
    agent_key: &str,
    input: String,
    mission_id: Option<String>,
) -> Result<(axum::http::StatusCode, Json<serde_json::Value>), AppError> {
    let def = senti_core::tools::platform_state::AGENT_REGISTRY.get(agent_key)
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
    // W21: the refusal is also recorded as an `access_denied` audit row.
    crate::agent_governance::require_tier(state, claims, agent_key, def.permissions.tier_required.as_deref(), "agent_run").await?;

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

    let override_entry = OVERRIDE_REGISTRY.get(agent_key);

    let llm = Arc::new(InferenceLlmPort::new(state.inference.clone()));
    let tools = Arc::new(ExecutorToolPort::new(state.pg.clone(), claims.sub.clone()));

    let mut agent = AgentHydrator::hydrate(
        &def, system_prompt, tenant_id.as_deref(), override_entry, llm, tools,
    ).map_err(|e| AppError::Validation(format!("could not hydrate agent '{}': {}", agent_key, e)))?;

    agent.initialize().await
        .map_err(|e| AppError::Internal(format!("agent '{}' failed to initialize: {:?}", agent_key, e)))?;

    // W22 + W2/W5/W6: budget refusal before any model call, bounded steps, permission gate, audit trail.
    let (governance, tenant_key) = crate::agent_governance::begin_governed_run(
        state, claims, agent_key, def.permissions.requires_approval, &def.capabilities,
    ).await?;

    // W11: the agent's declared [memory] block, bound to THIS caller's tenant and user, so it can only ever recall and
    // save this user's facts, in its own namespace and declared scopes.
    let memory = crate::agent_memory::binding_for(
        &def.memory,
        crate::agent_memory::PgMemoryStore::new(state.pg.clone(), tenant_key.clone(), claims.sub.clone(), def.memory.retention_days),
    );

    let task = AgentTask {
        input, tenant_id, mission_id,
        actor: Some(claims.sub.clone()), governance: Some(governance), memory: Some(memory),
    };
    let output = agent.execute(task).await
        .map_err(|e| match e {
            // the engine reports a model-call failure as Runtime: the model is unreachable, which is not a server bug
            senti_agent_base::errors::AgentError::Runtime => AppError::ServiceUnavailable("The AI model is not available right now. Please try again shortly.".to_string()),
            other => AppError::Internal(format!("agent '{}' execution failed: {:?}", agent_key, other)),
        })?;

    crate::agent_governance::finish_governed_run(state, claims, agent_key, &tenant_key, &output).await
}

#[derive(Debug, Deserialize)]
pub struct RoutePayload {
    pub input: String,
    /// How many candidates to return (default 5, at most 20).
    pub limit: Option<usize>,
}

/// POST /api/v2/agents/route (W13): which agent should handle this request? Ranked candidates the caller may
/// actually invoke, from the platform catalog AND this tenant's own studio agents (matched on their trigger
/// keywords). An empty list is an honest "no agent for this". Nothing is invoked here.
pub async fn route_agents(
    State(state): State<AppState>,
    claims: Claims,
    Json(payload): Json<RoutePayload>,
) -> Result<Json<serde_json::Value>, AppError> {
    let input = payload.input.trim();
    if input.is_empty() {
        return Err(AppError::Validation("input is required".to_string()));
    }
    let limit = payload.limit.unwrap_or(5).clamp(1, 20);

    let router = senti_agent_registry::routing::RegistryRouter::new(&senti_core::tools::platform_state::AGENT_REGISTRY);
    let mut candidates: Vec<(f32, serde_json::Value)> = router.rank(input, &claims.tier, limit)
        .into_iter()
        .map(|c| (c.score, json!({
            "kind": "platform", "key": c.key, "display_name": c.display_name, "score": c.score, "matched": c.matched,
            "invoke": format!("POST /api/v2/agents/{}/invoke", c.key),
        })))
        .collect();

    // Studio agents need a real workspace: tenant-less callers share the literal tenant "personal" in the studio
    // tables, so routing to "their" agents would expose other users' agents. Fail closed.
    if let Some(tenant) = claims.tenant_id.as_deref().filter(|t| !t.is_empty()) {
        let query = senti_agent_registry::routing::route_tokens(input);
        let rows = sqlx::query(
            "SELECT agent_id, agent_key, display_name, trigger_keywords FROM studio_agents WHERE tenant_id = $1 AND is_active = TRUE",
        )
        .bind(tenant)
        .fetch_all(&state.pg)
        .await
        .map_err(|e| AppError::Internal(e.to_string()))?;
        for row in rows {
            use sqlx::Row;
            let keywords: Vec<String> = row.try_get("trigger_keywords").unwrap_or_default();
            // a keyword (or phrase) matches when every one of its words is in the request
            let matched: Vec<String> = keywords.into_iter().filter(|kw| {
                let toks = senti_agent_registry::routing::route_tokens(kw);
                !toks.is_empty() && toks.iter().all(|t| query.contains(t))
            }).collect();
            if matched.is_empty() {
                continue;
            }
            let agent_id: uuid::Uuid = row.try_get("agent_id").map_err(|e| AppError::Internal(e.to_string()))?;
            let key: String = row.try_get("agent_key").unwrap_or_default();
            let name: String = row.try_get("display_name").unwrap_or_default();
            // the tenant wrote these keywords to claim exactly this kind of request, so an explicit match outranks
            // the catalog's text-similarity scores
            let score = 100.0 + 10.0 * matched.len() as f32;
            candidates.push((score, json!({
                "kind": "studio", "key": key, "display_name": name, "score": score, "matched": matched,
                "agent_id": agent_id, "invoke": format!("POST /api/v2/studio/agents/{}/invoke", agent_id),
            })));
        }
    }

    candidates.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));
    candidates.truncate(limit);
    Ok(Json(json!({ "input": input, "candidates": candidates.into_iter().map(|c| c.1).collect::<Vec<_>>() })))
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
        // W12: what each bound tool can do (read_only / calculation / action); action tools are always approval-held
        "tool_tiers": def.tools.iter()
            .map(|t| (t.tool_key.clone(), json!(senti_core::tools::tiers::tier_of(&t.tool_key).as_str())))
            .collect::<serde_json::Map<String, serde_json::Value>>(),
        "capabilities": def.capabilities,
        "template": format!("{:?}", def.template),
    })))
}
