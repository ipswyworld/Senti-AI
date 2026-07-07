// swarms/memory_sync/src/errors.rs
// MemorySyncError enum definition

use thiserror::Error;

#[derive(Error, Debug, Clone, Copy, PartialEq, Eq)]
pub enum MemorySyncError {
    #[error("Memory access failed")]
    AccessError,
    #[error("Tenant isolation violation")]
    IsolationViolation,
    #[error("Authorization denied")]
    Unauthorized,
    #[error("Internal memory gateway failure")]
    Internal,
}
