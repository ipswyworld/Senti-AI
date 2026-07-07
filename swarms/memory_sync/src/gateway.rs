// swarms/memory_sync/src/gateway.rs
// MemoryGateway structure definition

use crate::errors::MemorySyncError;
use uuid::Uuid;

pub struct MemoryGateway;

impl MemoryGateway {
    pub fn new() -> Self {
        Self
    }

    pub fn validate_request(&self, tenant_id: Uuid, caller_id: Uuid) -> Result<(), MemorySyncError> {
        if tenant_id == Uuid::nil() || caller_id == Uuid::nil() {
            Err(MemorySyncError::Unauthorized)
        } else {
            Ok(())
        }
    }
}
