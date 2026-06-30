use crate::error::CoreError;

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct CapabilityDef {
    pub id:               String,
    pub name:             String,       // canonical name
    pub version:          String,
    pub capability_type:  CapabilityType,
    pub input_schema:     serde_json::Value,
    pub output_schema:    serde_json::Value,
    pub side_effects:     SideEffects,
    pub requires_approval:bool,
    pub audit_level:      AuditLevel,
    pub latency_budget_ms:u64,
    pub max_tool_calls:   u32,
    pub max_agent_depth:  u32,
    pub idempotent:       bool,
    pub rollback_capable: bool,
    pub effective_from:   chrono::DateTime<chrono::Utc>,
    pub effective_to:     Option<chrono::DateTime<chrono::Utc>>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, PartialEq)]
pub enum CapabilityType {
    Tool,
    Agent,
    Swarm,
    Workflow,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub enum SideEffects {
    ReadOnly,
    Write,
    External,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub enum AuditLevel {
    None,
    Basic,
    Full,
    Compliance,
}

pub trait CapabilityRegistry: Send + Sync {
    fn get(&self, id: &str) -> Option<&CapabilityDef>;
    fn list_for_tenant(&self, tenant_id: &str) -> Vec<&CapabilityDef>;
    fn is_active(&self, id: &str) -> bool;
}
