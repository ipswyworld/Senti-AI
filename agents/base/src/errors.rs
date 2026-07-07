// agents/base/src/errors.rs
// AgentError enum definition matching exact Part 3 specs

use thiserror::Error;

#[derive(Error, Debug, Clone, Copy, PartialEq, Eq)]
pub enum AgentError {
    #[error("Initialization Failed")]
    Initialization,
    #[error("Mission Failed")]
    Mission,
    #[error("Permission Denied")]
    Permission,
    #[error("Memory Failure")]
    Memory,
    #[error("Tool Failure")]
    Tool,
    #[error("Worker Failure")]
    Worker,
    #[error("Communication Failure")]
    Communication,
    #[error("Runtime Failure")]
    Runtime,
}
