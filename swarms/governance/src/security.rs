// swarms/governance/src/security.rs
//
// Layer 10: was `pub struct SecurityEnforcer;` with no methods
// (confirmed directly). Real: composes authentication.rs +
// authorization.rs + isolation.rs's real checks into the single gate
// a caller runs before letting a Message proceed — mirrors
// agents/security::SecurityEngine::authorize_call's composed-pipeline
// shape from this same pass, at the swarm-governance layer instead of
// the agent-runtime layer.

use senti_swarm_communication::Message;
use crate::authentication::PolicyAuthentication;
use crate::authorization::PolicyAuthorization;
use crate::isolation::IsolationManager;
use crate::permissions::Permission;
use crate::engine::GovernanceError;

pub struct SecurityEnforcer<'a> {
    authz: &'a PolicyAuthorization,
}

impl<'a> SecurityEnforcer<'a> {
    pub fn new(authz: &'a PolicyAuthorization) -> Self {
        Self { authz }
    }

    pub fn enforce(&self, msg: &Message, tenant_id: &str, required: Permission) -> Result<(), GovernanceError> {
        PolicyAuthentication::verify(msg)?;
        let sender_tenant = msg.metadata.get("tenant_id").map(|s| s.as_str());
        IsolationManager::check(sender_tenant, Some(tenant_id))?;
        self.authz.check(tenant_id, required)
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;
    use serde_json::json;

    #[test]
    fn a_real_signed_isolated_and_authorized_message_passes_every_check() {
        let authz = PolicyAuthorization::new();
        authz.grant("t1", Permission::Write);
        let enforcer = SecurityEnforcer::new(&authz);

        let mut msg = Message::new("a1", "a2", json!({})).with_metadata("tenant_id", "t1");
        msg.sign("sig");
        assert!(enforcer.enforce(&msg, "t1", Permission::Write).is_ok());
    }

    #[test]
    fn missing_authorization_really_blocks_even_a_signed_isolated_message() {
        let authz = PolicyAuthorization::new();
        let enforcer = SecurityEnforcer::new(&authz);

        let mut msg = Message::new("a1", "a2", json!({})).with_metadata("tenant_id", "t1");
        msg.sign("sig");
        assert!(enforcer.enforce(&msg, "t1", Permission::Write).is_err());
    }
}
