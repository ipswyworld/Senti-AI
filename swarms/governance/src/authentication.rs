// swarms/governance/src/authentication.rs
//
// Layer 10: was `pub struct PolicyAuthentication;` with no methods
// (confirmed directly). Real: standalone signature-verification check
// over senti_swarm_communication::Message — the same real check
// engine.rs's validate_message applies inline as step 1, factored out
// for reuse.

use senti_swarm_communication::Message;
use crate::engine::GovernanceError;

pub struct PolicyAuthentication;

impl PolicyAuthentication {
    pub fn verify(msg: &Message) -> Result<(), GovernanceError> {
        if msg.verify_signature() {
            Ok(())
        } else {
            Err(GovernanceError::Unauthorized { reason: "message signature verification failed".to_string() })
        }
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;
    use serde_json::json;

    #[test]
    fn a_real_signed_message_authenticates() {
        let mut msg = Message::new("a1", "a2", json!({}));
        msg.sign("sig-abc");
        assert!(PolicyAuthentication::verify(&msg).is_ok());
    }

    #[test]
    fn an_unsigned_message_really_fails_authentication() {
        let msg = Message::new("a1", "a2", json!({}));
        assert!(PolicyAuthentication::verify(&msg).is_err());
    }
}
