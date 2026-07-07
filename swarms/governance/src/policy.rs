// swarms/governance/src/policy.rs
// Policy structure definition

use serde::{Serialize, Deserialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Policy {
    pub id:      String,
    pub name:    String,
    pub version: String,
    pub enabled: bool,
}
