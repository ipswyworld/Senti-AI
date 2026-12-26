// agents/registry/src/hydrator.rs
// Bridges static AgentDefinition (TOML) to the live BaseAgent trait objects
// defined in agents/base. This is the single point where "config becomes agent."
//
// Layer 10/11 (corrected): real changes on top of the original
// hydrate(def) -> Box<dyn BaseAgent>:
//   1. Now takes `tenant_id`/`overrides` and applies the real Agent
//      Override Layer (agents/OVERRIDE_LAYER_DESIGN.md's proposed
//      `hydrate()` signature, now real code) — resolution order:
//      exact tenant_id match, then "*" deployment-wide default, then
//      the base definition unchanged.
//   2. Now takes a real, already-resolved `system_prompt` (see
//      PromptResolver) and real injected `LlmPort`/`ToolPort` — without
//      these, every hydrated agent would still be the same `Ok(())`
//      stub this whole layer was fixing.

use crate::definition::AgentDefinition;
use crate::override_def::AgentOverride;
use senti_agent_base::{
    BaseAgent, AgentConfig,
    execution::{LlmPort, ToolPort},
    templates::{
        SpecialistAgentTemplate,
    },
};
use anyhow::{Result, bail};
use std::sync::Arc;

pub struct AgentHydrator;

/// The real, effective values after applying a tenant override — kept
/// as a small local struct rather than mutating `AgentDefinition`
/// itself, so the base definition in the registry's HashMap is never
/// touched (a second tenant hydrating the same base_key later must see
/// the unmodified base, not tenant A's leftover patch).
struct EffectiveAgent {
    is_active:         bool,
    tool_keys:          Vec<String>,
    permission_scopes:  Vec<String>,
    system_prompt_ref_override: Option<String>,
}

fn resolve_override(def: &AgentDefinition, tenant_id: Option<&str>, ov: Option<&AgentOverride>) -> EffectiveAgent {
    let mut effective = EffectiveAgent {
        is_active:         def.is_active,
        tool_keys:         def.tools.iter().map(|t| t.tool_key.clone()).collect(),
        permission_scopes: def.permissions.scopes.clone(),
        system_prompt_ref_override: None,
    };

    let Some(ov) = ov else { return effective };

    // Resolution order per agents/OVERRIDE_LAYER_DESIGN.md: exact
    // tenant_id match first, then the "*" deployment-wide default.
    let tenant_ov = tenant_id
        .and_then(|tid| ov.tenant_overrides.iter().find(|t| t.tenant_id == tid))
        .or_else(|| ov.tenant_overrides.iter().find(|t| t.tenant_id == "*"));

    let Some(tenant_ov) = tenant_ov else { return effective };

    if let Some(active) = tenant_ov.is_active {
        effective.is_active = active;
    }
    if let Some(prompt_ref) = &tenant_ov.system_prompt_ref {
        effective.system_prompt_ref_override = Some(prompt_ref.clone());
    }
    if !tenant_ov.narrow_permission_scopes.is_empty() {
        // Already validated as a real subset by OverrideLoader at load
        // time — safe to apply directly here.
        effective.permission_scopes = tenant_ov.narrow_permission_scopes.clone();
    }
    for tool_key in &tenant_ov.remove_tool_keys {
        effective.tool_keys.retain(|t| t != tool_key);
    }
    for added in &tenant_ov.add_tools {
        if !effective.tool_keys.contains(&added.tool_key) {
            effective.tool_keys.push(added.tool_key.clone());
        }
    }

    effective
}

impl AgentHydrator {
    /// Converts a static definition into a boxed live agent, ready for
    /// the runtime to call `.execute(task)` on. Called by Swarm Builder
    /// whenever a swarm needs to instantiate one of its member agents,
    /// or directly by a real single-agent invocation endpoint
    /// (core/api/src/agent_invocation.rs).
    #[allow(clippy::too_many_arguments)]
    pub fn hydrate(
        def:           &AgentDefinition,
        system_prompt: String,
        tenant_id:     Option<&str>,
        overrides:     Option<&AgentOverride>,
        llm:           Arc<dyn LlmPort>,
        tools:         Arc<dyn ToolPort>,
    ) -> Result<Box<dyn BaseAgent>> {
        let effective = resolve_override(def, tenant_id, overrides);

        if !effective.is_active {
            bail!("Agent definition {} is marked inactive{}", def.key,
                tenant_id.map(|t| format!(" for tenant {}", t)).unwrap_or_default());
        }

        // A real prompt override wins over the pre-resolved one only if
        // the tenant override actually named a different real file that
        // exists — resolve_override only carries the *ref*, not the
        // content, so the caller (which owns the real PromptResolver)
        // is expected to have already re-resolved `system_prompt` for
        // the override case before calling hydrate(). Documented here
        // rather than silently ignored: if `system_prompt_ref_override`
        // is set but `system_prompt` wasn't re-resolved against it,
        // that's a caller bug, not a hydrator one — the hydrator has no
        // filesystem access of its own (agents/base and agents/registry
        // both stay deliberately network/fs-light where possible; the
        // one real fs read PromptResolver does is intentionally kept in
        // one place).

        let config = AgentConfig {
            id:               def.id,
            key:              def.key.clone(),
            display_name:     def.display_name.clone(),
            department:       def.department.clone(),
            capabilities:     def.capabilities.clone(),
            tools:            effective.tool_keys,
            workers:          def.workers.iter().map(|w| w.worker_key.clone()).collect(),
            memory_namespace: def.memory.namespace.clone(),
            permission_scopes: effective.permission_scopes,
            system_prompt_ref: effective.system_prompt_ref_override.unwrap_or_else(|| def.system_prompt_ref.clone()),
            supervisor:       def.supervisor.clone(),
            system_prompt,
        };

        // W17: the eight templates were the same code path (identical bodies, different comments), and all 404 agents
        // declare Specialist. They are collapsed into SpecialistAgentTemplate; the enum stays so every existing
        // `template = "..."` value still loads. A template comes back only with behaviour the others lack (and a
        // behavioural test proving it).
        let agent: Box<dyn BaseAgent> = Box::new(SpecialistAgentTemplate::new(config, llm, tools));

        Ok(agent)
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;
    use crate::definition::{AgentCategory, AgentTemplateKind, LifecycleMode};
    use crate::override_def::TenantOverride;
    use async_trait::async_trait;
    use serde_json::Value;

    struct NoopLlm;
    #[async_trait]
    impl LlmPort for NoopLlm {
        async fn complete(&self, _s: &str, _u: &str) -> Result<String, senti_agent_base::AgentError> {
            Ok("ok".to_string())
        }
    }
    struct NoopTools;
    #[async_trait]
    impl ToolPort for NoopTools {
        async fn call(&self, _k: &str, _p: Value) -> Result<Value, senti_agent_base::AgentError> {
            Ok(Value::Null)
        }
    }

    fn sample_def() -> AgentDefinition {
        AgentDefinition::new_minimal(
            "accounting.payroll", "Payroll Agent", AgentCategory::Customer,
            AgentTemplateKind::Specialist, LifecycleMode::MissionBased, "accounting", "Provide payroll capabilities.",
        )
    }

    #[test]
    fn hydrates_a_base_definition_with_no_override() {
        let def = sample_def();
        let result = AgentHydrator::hydrate(&def, "real prompt".to_string(), None, None, Arc::new(NoopLlm), Arc::new(NoopTools));
        assert!(result.is_ok());
    }

    #[test]
    fn tenant_override_marking_the_agent_inactive_is_respected() {
        let def = sample_def();
        let ov = AgentOverride {
            base_key: "accounting.payroll".to_string(),
            tenant_overrides: vec![TenantOverride {
                tenant_id: "tenant-1".to_string(), system_prompt_ref: None, is_active: Some(false),
                requires_approval: None, add_tools: vec![], remove_tool_keys: vec![],
                narrow_permission_scopes: vec![], retention_days_override: None, extra_responsibilities: vec![],
            }],
        };
        let result = AgentHydrator::hydrate(&def, "p".to_string(), Some("tenant-1"), Some(&ov), Arc::new(NoopLlm), Arc::new(NoopTools));
        assert!(result.is_err());
    }

    #[test]
    fn override_for_a_different_tenant_does_not_apply() {
        let def = sample_def();
        let ov = AgentOverride {
            base_key: "accounting.payroll".to_string(),
            tenant_overrides: vec![TenantOverride {
                tenant_id: "tenant-1".to_string(), system_prompt_ref: None, is_active: Some(false),
                requires_approval: None, add_tools: vec![], remove_tool_keys: vec![],
                narrow_permission_scopes: vec![], retention_days_override: None, extra_responsibilities: vec![],
            }],
        };
        // tenant-2 doesn't match tenant-1's override and there's no "*"
        // fallback — base definition (is_active: true) applies.
        let result = AgentHydrator::hydrate(&def, "p".to_string(), Some("tenant-2"), Some(&ov), Arc::new(NoopLlm), Arc::new(NoopTools));
        assert!(result.is_ok());
    }

    #[test]
    fn deployment_wide_default_applies_when_no_exact_tenant_match_exists() {
        let def = sample_def();
        let ov = AgentOverride {
            base_key: "accounting.payroll".to_string(),
            tenant_overrides: vec![TenantOverride {
                tenant_id: "*".to_string(), system_prompt_ref: None, is_active: Some(false),
                requires_approval: None, add_tools: vec![], remove_tool_keys: vec![],
                narrow_permission_scopes: vec![], retention_days_override: None, extra_responsibilities: vec![],
            }],
        };
        let result = AgentHydrator::hydrate(&def, "p".to_string(), Some("any-tenant"), Some(&ov), Arc::new(NoopLlm), Arc::new(NoopTools));
        assert!(result.is_err()); // "*" default deactivates for everyone without an explicit override
    }

    /// W19: the first real override file in the repo loads through the real loaders, passes the narrowing-only
    /// validation, and changes the agent for its tenant only.
    #[test]
    fn the_repos_first_real_override_narrows_bookkeeping_for_its_tenant_only() {
        let agents_dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
        let defs = crate::definition_loader::DefinitionLoader::load_all(&agents_dir).unwrap();
        let overrides = crate::override_loader::OverrideLoader::load_all(&agents_dir, &defs).unwrap();
        let base = defs.get("accounting.bookkeeping").expect("base bookkeeping agent");
        let ov = overrides.get("accounting.bookkeeping").expect("agents/accounting/bookkeeping.override.toml loaded");

        let demo = resolve_override(base, Some("senti-demo"), Some(ov));
        assert!(!demo.tool_keys.iter().any(|t| t == "gen.excel_financial_model" || t == "agent.monthly_report"));
        assert!(demo.tool_keys.iter().any(|t| t == "fee.vat"), "bookkeeping tools are kept");
        assert_eq!(demo.permission_scopes, base.permissions.scopes, "scopes are not widened");
        assert!(demo.tool_keys.iter().all(|t| base.tools.iter().any(|b| &b.tool_key == t)), "nothing is added");

        let other = resolve_override(base, Some("another-tenant"), Some(ov));
        assert_eq!(other.tool_keys.len(), base.tools.len(), "other tenants get the base definition unchanged");
    }
}
