// agents/base/src/types.rs
// AgentCategory and AgentType enum definitions

use serde::{Serialize, Deserialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AgentCategory {
    Team,
    Platform,
    Customer,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AgentType {
    Executive,
    Specialist,
    Coordinator,
    Supervisor,
    WorkerManager,
    Observer,
}
