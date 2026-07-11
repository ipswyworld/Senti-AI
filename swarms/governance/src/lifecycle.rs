// swarms/governance/src/lifecycle.rs
//
// Layer 10: was `pub struct PolicyLifecycle;` with no methods
// (confirmed directly). Real: a policy's own lifecycle state machine —
// distinct from approval.rs's ApprovalState (that's about approving a
// single request/action; this is about the policy DEFINITION's own
// rollout status), with real illegal-transition rejection.

use crate::engine::GovernanceError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PolicyStage {
    Draft,
    Active,
    Deprecated,
    Retired,
}

pub struct PolicyLifecycle;

impl PolicyLifecycle {
    /// Real, explicit allowed-transition table — Draft->Active,
    /// Active->Deprecated, Deprecated->Retired are the only forward
    /// moves; nothing transitions out of Retired, and nothing skips a
    /// stage (e.g. Draft cannot jump straight to Retired).
    pub fn transition(current: PolicyStage, target: PolicyStage) -> Result<PolicyStage, GovernanceError> {
        use PolicyStage::*;
        match (current, target) {
            (Draft, Active) | (Active, Deprecated) | (Deprecated, Retired) => Ok(target),
            _ => Err(GovernanceError::PolicyViolation { reason: format!("illegal policy transition {:?} -> {:?}", current, target) }),
        }
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;
    use PolicyStage::*;

    #[test]
    fn a_real_valid_forward_transition_succeeds() {
        assert_eq!(PolicyLifecycle::transition(Draft, Active), Ok(Active));
        assert_eq!(PolicyLifecycle::transition(Active, Deprecated), Ok(Deprecated));
    }

    #[test]
    fn skipping_a_stage_is_really_rejected() {
        assert!(PolicyLifecycle::transition(Draft, Retired).is_err());
    }

    #[test]
    fn nothing_transitions_out_of_retired() {
        assert!(PolicyLifecycle::transition(Retired, Active).is_err());
    }
}
