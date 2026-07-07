// agents/base/src/profile.rs
// AgentProfile structure definition

use serde::{Serialize, Deserialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentProfile {
    pub description: String,
    pub purpose: String,
    pub owner: String,
    pub supervisor: String,
    pub tags: Vec<String>,
}
