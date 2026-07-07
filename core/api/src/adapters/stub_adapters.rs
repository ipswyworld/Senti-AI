use senti_core::ports::policy_store::{PolicyStore, PolicyPackSnapshot, AuthLevel};
use senti_core::ports::capability_registry::{CapabilityRegistry, CapabilityDef};

pub struct StubPolicyStore;

impl PolicyStore for StubPolicyStore {
    fn get_policy(&self, tenant_id: &str) -> Option<PolicyPackSnapshot> {
        Some(self.get_default_policy(tenant_id))
    }

    fn get_default_policy(&self, _mode: &str) -> PolicyPackSnapshot {
        PolicyPackSnapshot {
            tenant_id: "default".to_string(),
            version: 1,
            effective_from: senti_chronos::Chronos.utc_now(),
            max_loan_amount: Some(5_000_000.0),
            allowed_capabilities: vec![],
            blocked_tools: vec![],
            requires_approval: vec![],
            required_auth_level: AuthLevel::Basic,
            step_up_threshold_kes: None,
            memory_retention_days: 30,
            allowed_memory_domains: vec!["all".to_string()],
            audit_level: "full".to_string(),
            export_enabled: true,
            jurisdiction: vec!["KE".to_string()],
            regulatory_regime: vec!["KRA".to_string()],
            kill_switches: vec![],
        }
    }
}

pub struct StubCapabilityRegistry {
    pub caps: Vec<CapabilityDef>,
}

impl CapabilityRegistry for StubCapabilityRegistry {
    fn get(&self, id: &str) -> Option<&CapabilityDef> {
        self.caps.iter().find(|c| c.id == id)
    }

    fn list_for_tenant(&self, _tenant_id: &str) -> Vec<&CapabilityDef> {
        self.caps.iter().collect()
    }

    fn is_active(&self, id: &str) -> bool {
        self.caps.iter().any(|c| c.id == id)
    }
}
