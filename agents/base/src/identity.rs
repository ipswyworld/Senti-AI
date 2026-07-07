// agents/base/src/identity.rs
// AgentIdentity structure definition

use serde::{Serialize, Deserialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentIdentity {
    pub id: Uuid,
    pub name: String,
    pub display_name: String,
    pub version: String,
    pub department: String,
    pub swarm: String,
    pub category: String,
    pub created_at: String,
}
