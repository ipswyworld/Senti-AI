// agents/registry/src/definition.rs

use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum AgentCategory {
    Team,
    Platform,
    Customer,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum AgentTemplateKind {
    Customer,
    Team,
    Platform,
    Coordinator,
    Planner,
    Supervisor,
    Reviewer,
    Specialist,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum LifecycleMode {
    Persistent,      // team + platform agents
    MissionBased,    // spawned per mission, destroyed after
    Scheduled,       // cron-triggered
    EventDriven,     // triggered by event bus message
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MemoryScope {
    pub namespace:        String,          // e.g. "tax_memory", "market_memory"
    pub read_scopes:      Vec<String>,
    pub write_scopes:     Vec<String>,
    pub retention_days:   Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolBinding {
    pub tool_key:        String,
    pub required:        bool,
    pub max_retries:      u8,
    pub timeout_ms:       u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkerBinding {
    pub worker_key:      String,
    pub endpoint:        String,           // internal service URL/topic
    pub is_async:        bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PermissionSet {
    pub scopes:          Vec<String>,      // e.g. "customer_tax", "markets", "internal_finance"
    pub tier_required:   Option<String>,   // personal|business|institutional|internal
    pub requires_approval: bool,
}

/// The single canonical definition every one of the 413 agents is built from.
/// This struct IS the "agent" at rest — the runtime hydrates a BaseAgent
/// instance from this definition at spawn time.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentDefinition {
    #[serde(default = "Uuid::new_v4")]
    pub id:                Uuid,
    pub key:               String,             // "tax.vat", "team.cfo", "platform.mission_planner"
    pub display_name:      String,
    pub category:          AgentCategory,
    pub template:          AgentTemplateKind,
    pub lifecycle:         LifecycleMode,
    pub department:        String,
    pub purpose:           String,
    #[serde(default)]
    pub responsibilities:  Vec<String>,

    #[serde(default)]
    pub skills:            Vec<String>,        // keys into shared/skills registry
    #[serde(default)]
    pub capabilities:      Vec<String>,        // "can_reason","can_calculate",...
    #[serde(default)]
    pub tools:             Vec<ToolBinding>,
    #[serde(default)]
    pub workers:           Vec<WorkerBinding>,
    pub memory:            MemoryScope,
    pub permissions:       PermissionSet,

    pub supervisor:        Option<String>,      // key of supervising agent
    #[serde(default)]
    pub collaborators:     Vec<String>,         // typical co-agents

    pub system_prompt_ref: String,              // path/key into prompt store
    pub version:           String,
    pub is_active:         bool,
}

impl AgentDefinition {
    pub fn new_minimal(
        key: &str,
        display_name: &str,
        category: AgentCategory,
        template: AgentTemplateKind,
        lifecycle: LifecycleMode,
        department: &str,
        purpose: &str,
    ) -> Self {
        Self {
            id: Uuid::new_v4(),
            key: key.to_string(),
            display_name: display_name.to_string(),
            category,
            template,
            lifecycle,
            department: department.to_string(),
            purpose: purpose.to_string(),
            responsibilities: vec![],
            skills: vec![],
            capabilities: vec![
                "can_reason".into(),
                "can_use_tools".into(),
                "can_store_memory".into(),
            ],
            tools: vec![],
            workers: vec![],
            memory: MemoryScope {
                namespace: format!("{}_memory", department.to_lowercase()),
                read_scopes: vec![department.to_lowercase()],
                write_scopes: vec![department.to_lowercase()],
                retention_days: Some(365),
            },
            permissions: PermissionSet {
                scopes: vec![department.to_lowercase()],
                tier_required: None,
                requires_approval: false,
            },
            supervisor: None,
            collaborators: vec![],
            system_prompt_ref: format!("prompts/{}.md", key.replace('.', "_")),
            version: "1.0.0".into(),
            is_active: true,
        }
    }
}
