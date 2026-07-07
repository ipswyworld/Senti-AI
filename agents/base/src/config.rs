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
}
