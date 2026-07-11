// agents/base/src/config.rs
// AgentConfig structure definition representing agent configurations

use serde::{Serialize, Deserialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentConfig {
    pub id:                Uuid,
    pub key:               String,
    pub display_name:      String,
    pub department:        String,
    pub capabilities:      Vec<String>,
    pub tools:             Vec<String>,
    pub workers:           Vec<String>,
    pub memory_namespace:  String,
    pub permission_scopes: Vec<String>,
    pub system_prompt_ref: String,
    pub supervisor:        Option<String>,
    /// Layer 10: the REAL, resolved system prompt text — either read
    /// from a real file at `system_prompt_ref`, or (today, for all 404
    /// agents, since zero system_prompt_ref files actually exist on
    /// disk — confirmed directly before this change) deterministically
    /// synthesized from this same definition's purpose/responsibilities/
    /// skills by agents/registry::PromptResolver at hydration time.
    /// Plain `String`, not `Option`/lazy - resolution happens once at
    /// hydration, not per-execute() call, so concurrent executions of
    /// the same agent never race on resolving it.
    #[serde(default)]
    pub system_prompt:     String,
}
