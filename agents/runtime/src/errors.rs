// agents/runtime/src/errors.rs
// RuntimeError enum definition

use thiserror::Error;

#[derive(Error, Debug, Clone, Copy, PartialEq, Eq)]
pub enum RuntimeError {
    #[error("Execution failed")]
    ExecutionFailed,
    #[error("Resource exhaustion")]
    ResourceExhausted,
    #[error("Sandbox violation")]
    SandboxViolation,
    #[error("Internal runtime error")]
    Internal,
}
