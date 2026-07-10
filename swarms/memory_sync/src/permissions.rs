// swarms/memory_sync/src/permissions.rs
//
// Real scope-based authorization - mirrors agents/registry's
// AgentDefinition::MemoryScope (read_scopes/write_scopes) shape so the
// same convention applies here: a caller's granted scopes are checked
// against the scope a memory operation targets, real allow/deny, not a
// no-op stub.

#[derive(Debug, Clone, Default)]
pub struct MemoryPermissions {
    pub read_scopes:    Vec<String>,
    pub write_scopes:      Vec<String>,
}

impl MemoryPermissions {
    pub fn new(read_scopes: Vec<String>, write_scopes: Vec<String>) -> Self {
        Self { read_scopes, write_scopes }
    }

    pub fn full_access() -> Self {
        Self { read_scopes: vec!["*".to_string()], write_scopes: vec!["*".to_string()] }
    }

    pub fn can_read(&self, scope: &str) -> bool {
        self.read_scopes.iter().any(|s| s == "*" || s == scope)
    }

    pub fn can_write(&self, scope: &str) -> bool {
        self.write_scopes.iter().any(|s| s == "*" || s == scope)
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn scoped_permissions_deny_access_to_other_scopes() {
        let perms = MemoryPermissions::new(vec!["tenant_a".to_string()], vec!["tenant_a".to_string()]);
        assert!(perms.can_read("tenant_a"));
        assert!(!perms.can_read("tenant_b"));
        assert!(!perms.can_write("tenant_b"));
    }

    #[test]
    fn wildcard_grants_universal_access() {
        let perms = MemoryPermissions::full_access();
        assert!(perms.can_read("anything"));
        assert!(perms.can_write("anything"));
    }
}
