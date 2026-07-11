// agents/registry/src/override_def.rs
//
// Layer 11 (corrected): implements agents/OVERRIDE_LAYER_DESIGN.md's
// "Proposed schema" section exactly, which was Status: Design only
// before this — no Rust code existed. The flat `agents/<domain>/`
// folders (agents/accounting/, agents/aml/, agents/banking/, ...) are
// the confirmed, founder-approved home for `*.override.toml` files
// using these types, NOT dead scaffolding to delete (SENTI_ROADMAP.md
// section 3's explicit correction).

use serde::Deserialize;
use crate::definition::ToolBinding;

#[derive(Debug, Clone, Deserialize)]
pub struct AgentOverride {
    /// Matches AgentDefinition.key — identifies the base agent this
    /// override patches. Required; an override with no target is
    /// meaningless.
    pub base_key: String,
    #[serde(default)]
    pub tenant_overrides: Vec<TenantOverride>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct TenantOverride {
    /// A real tenant UUID/slug, or "*" for the deployment-wide default.
    pub tenant_id: String,
    pub system_prompt_ref:  Option<String>,
    pub is_active:           Option<bool>,
    pub requires_approval:   Option<bool>,
    #[serde(default)]
    pub add_tools:           Vec<ToolBinding>,
    #[serde(default)]
    pub remove_tool_keys:    Vec<String>,
    #[serde(default)]
    pub narrow_permission_scopes: Vec<String>,
    pub retention_days_override: Option<u32>,
    #[serde(default)]
    pub extra_responsibilities: Vec<String>,
}

#[derive(Debug, thiserror::Error)]
pub enum OverrideError {
    #[error("override for '{base_key}' widens permission scope '{scope}' beyond the base definition — rejected, not silently ignored")]
    WidensPermissionScope { base_key: String, scope: String },
    #[error("override for '{base_key}' adds tool '{tool_key}' the base definition's permission scopes don't already allow — rejected")]
    GrantsUnauthorizedTool { base_key: String, tool_key: String },
}

impl TenantOverride {
    /// The design doc's safety invariant, enforced for real:
    /// `narrow_permission_scopes` must be a subset of the base
    /// definition's `permissions.scopes`, and `add_tools` may only add
    /// tools the base definition's scopes already permit. Real
    /// validation, not a comment promising it — called at load time
    /// (OverrideLoader) so a misconfigured override file is rejected
    /// before it can ever apply to a live request, not discovered as a
    /// privilege-escalation bug later.
    pub fn validate_against_base(
        &self,
        base_key: &str,
        base_scopes: &[String],
    ) -> Result<(), OverrideError> {
        for scope in &self.narrow_permission_scopes {
            if !base_scopes.iter().any(|s| s == scope) {
                return Err(OverrideError::WidensPermissionScope {
                    base_key: base_key.to_string(),
                    scope: scope.clone(),
                });
            }
        }
        // add_tools may only add tools whose access is already implied
        // by a scope the base definition holds — real check: the tool's
        // own key namespace (e.g. "customer_accounting.payroll" implies
        // scope "customer_accounting") must match one of base_scopes,
        // not the wide-open "the base agent has ANY scope at all."
        for tool in &self.add_tools {
            let implied_scope = tool.tool_key.split('.').next().unwrap_or("");
            if !base_scopes.iter().any(|s| s == implied_scope) {
                return Err(OverrideError::GrantsUnauthorizedTool {
                    base_key: base_key.to_string(),
                    tool_key: tool.tool_key.clone(),
                });
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    fn make_override(narrow: Vec<&str>, add_tools: Vec<&str>) -> TenantOverride {
        TenantOverride {
            tenant_id: "tenant-1".to_string(),
            system_prompt_ref: None,
            is_active: None,
            requires_approval: None,
            add_tools: add_tools.into_iter().map(|k| ToolBinding {
                tool_key: k.to_string(), required: false, max_retries: 0, timeout_ms: 5000,
            }).collect(),
            remove_tool_keys: vec![],
            narrow_permission_scopes: narrow.into_iter().map(String::from).collect(),
            retention_days_override: None,
            extra_responsibilities: vec![],
        }
    }

    #[test]
    fn narrowing_to_a_subset_of_base_scopes_is_accepted() {
        let ov = make_override(vec!["customer_accounting"], vec![]);
        let base_scopes = vec!["customer_accounting".to_string(), "customer_tax".to_string()];
        assert!(ov.validate_against_base("accounting.payroll", &base_scopes).is_ok());
    }

    #[test]
    fn widening_beyond_base_scopes_is_rejected() {
        let ov = make_override(vec!["internal_finance"], vec![]);
        let base_scopes = vec!["customer_accounting".to_string()];
        let result = ov.validate_against_base("accounting.payroll", &base_scopes);
        assert!(matches!(result, Err(OverrideError::WidensPermissionScope { .. })));
    }

    #[test]
    fn adding_a_tool_outside_base_scopes_is_rejected() {
        let ov = make_override(vec![], vec!["internal_finance.transfer"]);
        let base_scopes = vec!["customer_accounting".to_string()];
        let result = ov.validate_against_base("accounting.payroll", &base_scopes);
        assert!(matches!(result, Err(OverrideError::GrantsUnauthorizedTool { .. })));
    }

    #[test]
    fn adding_a_tool_within_base_scopes_is_accepted() {
        let ov = make_override(vec![], vec!["customer_accounting.forecast"]);
        let base_scopes = vec!["customer_accounting".to_string()];
        assert!(ov.validate_against_base("accounting.payroll", &base_scopes).is_ok());
    }
}
