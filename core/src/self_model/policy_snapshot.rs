/// Local copy of policy state for immutable MetaState
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct PolicySnapshot {
    pub version:             u32,
    pub max_amount_kes:      Option<f64>,
    pub requires_approval:   Vec<String>,
    pub blocked_capabilities:Vec<String>,
    pub kill_switches:       Vec<String>,
    pub jurisdiction:        Vec<String>,
    pub compliance_labels:   Vec<String>,
    pub audit_level:         String,
    // Track 2 Wave 1.10: added so `core::policies::evaluate` (the new
    // Policy Engine) has everything it needs from just `MetaState`,
    // without callers needing to separately thread the richer
    // `PolicyPackSnapshot` through the pipeline. Previously `MetaState`
    // construction only ever checked `blocked_capabilities` against a
    // capability list — the tenant's `allowed_capabilities` allow-list
    // itself was loaded into `LoadedContext.policy_pack` but never
    // actually enforced anywhere downstream.
    pub allowed_capabilities:   Vec<String>,
    pub step_up_threshold_kes:  Option<f64>,
    pub required_auth_level:    crate::ports::policy_store::AuthLevel,
}

impl PolicySnapshot {
    pub fn is_killed(&self, item: &str) -> bool {
        self.kill_switches.contains(&item.to_string())
    }

    pub fn needs_approval(&self, cap_id: &str) -> bool {
        self.requires_approval.contains(&cap_id.to_string())
    }

    pub fn is_blocked(&self, cap_id: &str) -> bool {
        self.blocked_capabilities.contains(&cap_id.to_string())
    }

    pub fn compliance_summary(&self) -> String {
        if self.compliance_labels.is_empty() {
            return String::new();
        }
        format!("{} compliance active", self.compliance_labels.join(", "))
    }
}
