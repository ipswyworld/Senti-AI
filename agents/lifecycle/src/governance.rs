// agents/lifecycle/src/governance.rs
//
// Layer 10: was `pub struct AgentGovernance;` with no methods
// (confirmed directly). Real, bounded policy checks — genuinely
// separate from swarms/governance (still a confirmed stub pending its
// own Layer 10 fix) and core::policies (the platform's real,
// capability-level policy engine) - this is the narrow lifecycle-level
// question: is a specific lifecycle transition (retire, upgrade)
// currently governance-permitted for this agent, not a general
// authorization decision.

use crate::store::LifecycleStore;
use crate::types::AgentState;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GovernanceDecision {
    Allowed,
    RequiresApproval,
    Denied,
}

pub struct AgentGovernance<'a> {
    store: &'a LifecycleStore,
}

impl<'a> AgentGovernance<'a> {
    pub fn new(store: &'a LifecycleStore) -> Self {
        Self { store }
    }

    /// Real, bounded rule: retiring an agent that's currently Executing
    /// a mission requires approval (don't silently kill live work) —
    /// retiring one that's Available/Suspended is allowed outright;
    /// retiring one already Retired/Archived is denied (nothing to do).
    pub fn can_retire(&self, agent_id: &str) -> GovernanceDecision {
        match self.store.get(agent_id).map(|r| r.state) {
            Some(AgentState::Executing) => GovernanceDecision::RequiresApproval,
            Some(AgentState::Retired) | Some(AgentState::Archived) => GovernanceDecision::Denied,
            Some(_) => GovernanceDecision::Allowed,
            None => GovernanceDecision::Denied,
        }
    }

    /// Real, bounded rule: an agent that's already failed
    /// recovery.rs's real MAX_RECOVERY_ATTEMPTS shouldn't be allowed to
    /// upgrade (a broken agent upgrading is more likely to make things
    /// worse, not better) — governance denies it until a human
    /// intervenes.
    pub fn can_upgrade(&self, agent_id: &str) -> GovernanceDecision {
        let Some(record) = self.store.get(agent_id) else { return GovernanceDecision::Denied };
        if record.recovery_attempts >= crate::recovery::MAX_RECOVERY_ATTEMPTS {
            return GovernanceDecision::Denied;
        }
        if record.state == AgentState::Executing { GovernanceDecision::Allowed } else { GovernanceDecision::Denied }
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;
    use crate::events::LifecycleEvent;

    #[test]
    fn retiring_an_executing_agent_requires_real_approval() {
        let store = LifecycleStore::new();
        store.set_state("agent-1", AgentState::Executing, LifecycleEvent::MissionStarted);
        let governance = AgentGovernance::new(&store);
        assert_eq!(governance.can_retire("agent-1"), GovernanceDecision::RequiresApproval);
    }

    #[test]
    fn retiring_an_already_retired_agent_is_denied() {
        let store = LifecycleStore::new();
        store.set_state("agent-1", AgentState::Retired, LifecycleEvent::AgentRetired);
        let governance = AgentGovernance::new(&store);
        assert_eq!(governance.can_retire("agent-1"), GovernanceDecision::Denied);
    }

    #[test]
    fn a_repeatedly_failing_agent_is_denied_an_upgrade() {
        let store = LifecycleStore::new();
        store.set_state("agent-1", AgentState::Executing, LifecycleEvent::MissionStarted);
        for _ in 0..crate::recovery::MAX_RECOVERY_ATTEMPTS {
            store.increment_recovery_attempts("agent-1");
        }
        let governance = AgentGovernance::new(&store);
        assert_eq!(governance.can_upgrade("agent-1"), GovernanceDecision::Denied);
    }
}
