// swarms/governance/src/authorization.rs
//
// Layer 10: was `pub struct PolicyAuthorization;` with no methods
// (confirmed directly). Real: per-tenant granted Permission set — the
// permissions.rs Permission enum finally has somewhere real to be
// checked against, rather than existing only as an unused type.

use dashmap::DashMap;
use std::collections::HashSet;
use crate::permissions::Permission;
use crate::engine::GovernanceError;

pub struct PolicyAuthorization {
    granted: DashMap<String, HashSet<Permission>>,
}

impl Default for PolicyAuthorization {
    fn default() -> Self { Self::new() }
}

impl PolicyAuthorization {
    pub fn new() -> Self {
        Self { granted: DashMap::new() }
    }

    pub fn grant(&self, tenant_id: &str, permission: Permission) {
        self.granted.entry(tenant_id.to_string()).or_default().insert(permission);
    }

    pub fn revoke(&self, tenant_id: &str, permission: Permission) {
        if let Some(mut perms) = self.granted.get_mut(tenant_id) {
            perms.remove(&permission);
        }
    }

    pub fn check(&self, tenant_id: &str, permission: Permission) -> Result<(), GovernanceError> {
        let has_it = self.granted.get(tenant_id).map(|p| p.contains(&permission)).unwrap_or(false);
        if has_it {
            Ok(())
        } else {
            Err(GovernanceError::Unauthorized { reason: format!("{:?} not granted", permission) })
        }
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn a_real_granted_permission_authorizes() {
        let auth = PolicyAuthorization::new();
        auth.grant("t1", Permission::Approve);
        assert!(auth.check("t1", Permission::Approve).is_ok());
        assert!(auth.check("t1", Permission::SuperAdmin).is_err());
    }

    #[test]
    fn revoke_really_removes_a_previously_granted_permission() {
        let auth = PolicyAuthorization::new();
        auth.grant("t1", Permission::Write);
        auth.revoke("t1", Permission::Write);
        assert!(auth.check("t1", Permission::Write).is_err());
    }
}
