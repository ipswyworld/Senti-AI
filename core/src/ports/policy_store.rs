use crate::error::CoreError;

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct PolicyPackSnapshot {
    pub tenant_id:              String,
    pub version:                u32,
    pub effective_from:         chrono::DateTime<chrono::Utc>,
    pub max_loan_amount:        Option<f64>,
    pub allowed_capabilities:   Vec<String>,
    pub blocked_tools:          Vec<String>,
    pub requires_approval:      Vec<String>,
    pub required_auth_level:    AuthLevel,
    pub step_up_threshold_kes:  Option<f64>,
    pub memory_retention_days:  u32,
    pub allowed_memory_domains: Vec<String>,
    pub audit_level:            String,
    pub export_enabled:         bool,
    pub jurisdiction:           Vec<String>,
    pub regulatory_regime:      Vec<String>,
    pub kill_switches:          Vec<String>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, PartialEq)]
pub enum AuthLevel {
    Basic,
    Passkey,
    StepUp,
    Hardware,
}

pub trait PolicyStore: Send + Sync {
    fn get_policy(&self, tenant_id: &str) -> Option<PolicyPackSnapshot>;
    fn get_default_policy(&self, mode: &str) -> PolicyPackSnapshot;
}
