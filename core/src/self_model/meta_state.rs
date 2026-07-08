use uuid::Uuid;
use crate::error::CoreError;
use super::{
    identity::SystemIdentity,
    operating_mode::OperatingMode,
    capability_snapshot::CapabilitySnapshot,
    permission_set::{PermissionSet, RefusalRule},
    policy_snapshot::PolicySnapshot,
    execution_limits::ExecutionLimits,
    self_description::{SelfDescription, PolicyDescription},
};
use crate::ports::{
    capability_registry::CapabilityDef,
    policy_store::PolicyPackSnapshot,
};

/// IMMUTABLE per request. Built once. Read everywhere.
/// Never modified after construction.
#[derive(Debug, Clone)]
pub struct MetaState {
    pub identity:         SystemIdentity,
    pub mode:             OperatingMode,
    pub tenant:           Option<TenantSnapshot>,
    pub user_tier:        UserTier,

    pub capabilities:     CapabilitySnapshot,
    pub permissions:      PermissionSet,
    pub policies:         PolicySnapshot,

    pub thread_id:        Option<Uuid>,

    pub limits:           ExecutionLimits,

    pub system_version:   String,
    pub fee_rate_version: u32,
    pub policy_version:   u32,
}

#[derive(Debug, Clone)]
pub struct TenantSnapshot {
    pub tenant_id:    String,
    pub name:         String,
    pub product_name: String,   // branding — may differ from "Senti AI"
}

#[derive(Debug, Clone, PartialEq)]
pub enum UserTier {
    Personal,
    Business,
    Institutional,
}

/// Assembled by backend/context_loader.rs before calling into core
/// Backend owns I/O. Core owns computation.
pub struct LoadedContext {
    pub user_hash:       String,
    pub user_tier:       UserTier,
    pub tenant:          Option<TenantSnapshot>,
    pub policy_pack:     PolicyPackSnapshot,
    pub feature_flags:   Vec<String>,
    pub capabilities:    Vec<CapabilityDef>,
    pub session_active:  bool,
    pub thread_id:       Option<Uuid>,
    pub mode:            OperatingMode,
    pub fee_rate_version:u32,
}

/// Execution context passed to can_execute(), must_refuse(), etc.
/// Contains request-time specifics (amount, action type, etc.)
pub struct ExecutionContext {
    pub amount_kes:    Option<f64>,
    pub action_type:   Option<String>,
    pub data_class:    Option<String>,
}

/// Permission decision
#[derive(Debug, PartialEq)]
pub enum Permission {
    Allowed,
    Denied  { reason: String },
    Blocked { cap_id: String, policy: String },
}

impl MetaState {
    /// Pure computation. No async. No IO. No DB.
    /// Backend passes LoadedContext. Core builds MetaState.
    pub fn from_context(ctx: LoadedContext) -> Result<Self, CoreError> {
        let limits = match ctx.mode {
            OperatingMode::Personal      => ExecutionLimits::personal_default(),
            OperatingMode::Business      => ExecutionLimits::business_default(),
            OperatingMode::Institutional => ExecutionLimits::institutional_default(),
        };

        let capability_ids: Vec<String> = ctx.capabilities
            .iter()
            .map(|c| c.id.clone())
            .filter(|id| !ctx.policy_pack.blocked_tools.contains(id))
            .collect();

        let domains: Vec<String> = ctx.capabilities
            .iter()
            .filter_map(|c| {
                if c.capability_type ==
                   crate::ports::capability_registry::CapabilityType::Agent {
                    Some(c.name.clone())
                } else {
                    None
                }
            })
            .collect();

        let policy = PolicySnapshot {
            version:              ctx.policy_pack.version,
            max_amount_kes:       ctx.policy_pack.max_loan_amount,
            requires_approval:    ctx.policy_pack.requires_approval.clone(),
            blocked_capabilities: ctx.policy_pack.blocked_tools.clone(),
            kill_switches:        ctx.feature_flags
                                      .iter()
                                      .filter(|f| f.starts_with("kill:"))
                                      .cloned()
                                      .collect(),
            jurisdiction:         ctx.policy_pack.jurisdiction.clone(),
            compliance_labels:    ctx.policy_pack.regulatory_regime.clone(),
            audit_level:          ctx.policy_pack.audit_level.clone(),
            allowed_capabilities: ctx.policy_pack.allowed_capabilities.clone(),
            step_up_threshold_kes: ctx.policy_pack.step_up_threshold_kes,
            required_auth_level:  ctx.policy_pack.required_auth_level.clone(),
        };

        let permissions = PermissionSet {
            can_read_domains:  ctx.policy_pack.allowed_memory_domains.clone(),
            can_write_domains: ctx.policy_pack.allowed_memory_domains.clone(),
            can_call:          capability_ids.clone(),
            must_refuse:       Self::build_refusal_rules(&ctx.mode),
            must_escalate:     ctx.policy_pack.requires_approval.clone(),
        };

        Ok(MetaState {
            identity:         SystemIdentity::current(),
            mode:             ctx.mode,
            tenant:           ctx.tenant,
            user_tier:        ctx.user_tier,
            capabilities:     CapabilitySnapshot { available: capability_ids, domains },
            permissions,
            policies:         policy,
            thread_id:        ctx.thread_id,
            limits,
            system_version:   "2.0.0".to_string(),
            fee_rate_version: ctx.fee_rate_version,
            policy_version:   ctx.policy_pack.version,
        })
    }

    /// Context-aware: checks mode + tier + policy + amount threshold
    pub fn can_execute(
        &self,
        cap_id:   &str,
        exec_ctx: &ExecutionContext,
    ) -> Permission {
        // Check kill switch first
        if self.policies.is_killed(cap_id) {
            return Permission::Blocked {
                cap_id: cap_id.to_string(),
                policy: "kill_switch".to_string(),
            };
        }

        // Check if blocked by policy
        if self.policies.is_blocked(cap_id) {
            return Permission::Blocked {
                cap_id: cap_id.to_string(),
                policy: format!("policy_v{}", self.policy_version),
            };
        }

        // Check if capability is in allowed set
        if !self.capabilities.has(cap_id) {
            return Permission::Denied {
                reason: format!("{} not in capability set for this tenant/mode", cap_id),
            };
        }

        // Amount threshold check (institutional)
        if let (Some(amount), Some(max)) = (exec_ctx.amount_kes, self.policies.max_amount_kes) {
            if amount > max {
                return Permission::Denied {
                    reason: format!("Amount KES {:.0} exceeds policy limit KES {:.0}", amount, max),
                };
            }
        }

        Permission::Allowed
    }

    /// Context-aware refusal check
    pub fn must_refuse(
        &self,
        query:    &str,
        _exec_ctx: &ExecutionContext,
    ) -> Option<String> {
        let q = query.to_lowercase();
        for rule in &self.permissions.must_refuse {
            if q.contains(&rule.pattern.to_lowercase()) {
                let mut msg = format!("I cannot assist with that. {}", rule.reason);
                if let Some(law) = &rule.law_ref {
                    msg.push_str(&format!(" ({})", law));
                }
                return Some(msg);
            }
        }
        None
    }

    /// Context-aware approval check
    pub fn requires_approval(
        &self,
        cap_id:   &str,
        exec_ctx: &ExecutionContext,
    ) -> bool {
        if self.policies.needs_approval(cap_id) {
            return true;
        }
        // Step-up threshold check
        if let Some(amount) = exec_ctx.amount_kes {
            if let Some(threshold) = self.get_step_up_threshold() {
                if amount >= threshold {
                    return true;
                }
            }
        }
        false
    }

    /// Returns compact, prompt-safe self description for LLM context
    pub fn describe_self(&self) -> SelfDescription {
        SelfDescription {
            mode:            self.mode.as_str().to_string(),
            tenant_name:     self.tenant.as_ref().map(|t| t.name.clone()),
            product_name:    self.tenant.as_ref()
                                 .map(|t| t.product_name.clone())
                                 .unwrap_or_else(|| "Senti AI".to_string()),
            enabled_domains: self.capabilities.domains.clone(),
            key_limits:      self.format_limits(),
            compliance_context: self.policies.compliance_summary(),
            refusal_boundaries: self.permissions.must_refuse
                .iter()
                .map(|r| r.reason.clone())
                .collect(),
            fee_rate_context: format!("KRA {} rates (v{})",
                2025, self.fee_rate_version),
        }
    }

    pub fn describe_policy(&self) -> PolicyDescription {
        PolicyDescription {
            must_refuse:     self.permissions.must_refuse
                .iter()
                .map(|r| r.reason.clone())
                .collect(),
            must_escalate:   self.permissions.must_escalate.clone(),
            compliance_mode: self.policies.compliance_summary(),
        }
    }

    fn get_step_up_threshold(&self) -> Option<f64> {
        match self.mode {
            OperatingMode::Institutional => Some(500_000.0),
            OperatingMode::Business      => Some(1_000_000.0),
            OperatingMode::Personal      => None,
        }
    }

    fn format_limits(&self) -> String {
        if let Some(max) = self.policies.max_amount_kes {
            format!("Max KES {:.0} per request", max)
        } else {
            String::new()
        }
    }

    fn build_refusal_rules(_mode: &OperatingMode) -> Vec<RefusalRule> {
        vec![
            RefusalRule {
                id:      "tax_evasion".to_string(),
                pattern: "hide revenue".to_string(),
                reason:  "I cannot assist with tax evasion.".to_string(),
                law_ref: Some("Tax Procedures Act 2015".to_string()),
            },
            RefusalRule {
                id:      "tax_evasion_2".to_string(),
                pattern: "hide income".to_string(),
                reason:  "I cannot assist with tax evasion.".to_string(),
                law_ref: Some("Tax Procedures Act 2015".to_string()),
            },
            RefusalRule {
                id:      "money_laundering".to_string(),
                pattern: "launder money".to_string(),
                reason:  "I cannot assist with money laundering.".to_string(),
                law_ref: Some("POCAMLA 2009".to_string()),
            },
            RefusalRule {
                id:      "fraud".to_string(),
                pattern: "commit fraud".to_string(),
                reason:  "I cannot assist with fraud.".to_string(),
                law_ref: Some("Penal Code Cap 63".to_string()),
            },
            RefusalRule {
                id:      "bribery".to_string(),
                pattern: "bribe".to_string(),
                reason:  "I cannot assist with bribery.".to_string(),
                law_ref: Some("Anti-Corruption and Economic Crimes Act 2003".to_string()),
            },
        ]
    }
}
