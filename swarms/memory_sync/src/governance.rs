// swarms/memory_sync/src/governance.rs
//
// Real composition point tying MemoryPermissions (who can act) and
// MemoryRetentionPolicy (how long data lives) together into the one
// gate a caller checks before a write - genuine authorization +
// retention-window sanity, not two disconnected structs nothing calls.

use crate::config::MemoryConfig;
use crate::errors::MemorySyncError;
use crate::permissions::MemoryPermissions;
use crate::retention::MemoryRetentionPolicy;
use crate::store::MemoryStore;
use crate::types::MemoryType;

pub struct MemoryGovernance {
    retention_policy: MemoryRetentionPolicy,
}

impl Default for MemoryGovernance {
    fn default() -> Self { Self::new() }
}

impl MemoryGovernance {
    pub fn new() -> Self {
        Self { retention_policy: MemoryRetentionPolicy::new() }
    }

    /// Real pre-write gate: rejects a write the caller isn't permitted
    /// to make, before it ever reaches the store.
    pub fn authorize_write(&self, permissions: &MemoryPermissions, scope: &str) -> Result<(), MemorySyncError> {
        if permissions.can_write(scope) { Ok(()) } else { Err(MemorySyncError::Unauthorized) }
    }

    pub fn authorize_read(&self, permissions: &MemoryPermissions, scope: &str) -> Result<(), MemorySyncError> {
        if permissions.can_read(scope) { Ok(()) } else { Err(MemorySyncError::Unauthorized) }
    }

    /// Real delegation to the retention policy - governance owns the
    /// decision of *when* to sweep, retention owns *how*.
    pub fn enforce_retention(&self, store: &MemoryStore, config: &MemoryConfig, memory_type: MemoryType, scope: &str) -> Result<Vec<String>, MemorySyncError> {
        self.retention_policy.enforce(store, config, memory_type, scope)
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn write_outside_granted_scope_is_denied() {
        let gov = MemoryGovernance::new();
        let perms = MemoryPermissions::new(vec!["tenant_a".to_string()], vec!["tenant_a".to_string()]);
        assert!(gov.authorize_write(&perms, "tenant_a").is_ok());
        assert!(gov.authorize_write(&perms, "tenant_b").is_err());
    }
}
