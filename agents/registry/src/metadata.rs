// agents/registry/src/metadata.rs
// AgentMetadata structure definition

use serde::{Serialize, Deserialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentMetadata {
    pub id:         Uuid,
    pub name:       String,
    pub category:   String,
    pub department: String,
    pub swarm:      String,
    pub version:    String,
    pub runtime:    String,
    pub state:      String,
}
