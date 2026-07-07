// agents/base/src/scheduler.rs
// ScheduleMode enum and SchedulerAccess trait definitions

use async_trait::async_trait;
use crate::errors::AgentError;
use serde::{Serialize, Deserialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ScheduleMode {
    Immediate,
    Scheduled,
    Periodic,
    EventDriven,
    Manual,
}

#[async_trait]
pub trait SchedulerAccess {
    async fn schedule(&mut self) -> Result<(), AgentError>;
    async fn unschedule(&mut self) -> Result<(), AgentError>;
}
