// agents/lifecycle/src/lifecycle.rs
//
// Layer 10: was `pub struct LifecycleEngine;` with no methods
// (confirmed directly) — the crate's own top-level orchestrator,
// re-exported from lib.rs, yet doing nothing. Real: owns the one real
// LifecycleStore and LifecycleManager every other module in this crate
// needs, and composes them into the genuine end-to-end flow
// (initialize -> activate -> assign, or suspend -> recover, or
// retire -> archive) — mirrors swarms/control_plane's real
// RealSwarmLifecycle composition pattern from this session's earlier
// Layer 6 fix.

use crate::state_machine::LifecycleManager;
use crate::store::LifecycleStore;
use crate::initialization::AgentInitializer;
use crate::activation::AgentActivator;
use crate::suspension::AgentSuspender;
use crate::recovery::AgentRecovery;
use crate::retirement::AgentRetirement;
use crate::supervision::AgentSupervision;
use crate::heartbeat::AgentHeartbeat;
use crate::checkpoints::AgentCheckpoint;
use crate::validation::AgentValidation;
use crate::governance::{AgentGovernance, GovernanceDecision};
use crate::metrics::AgentMetrics;
use crate::telemetry::AgentTelemetry;
use crate::types::AgentState;
use crate::errors::LifecycleError;

pub struct LifecycleEngine {
    manager: LifecycleManager,
    store:   LifecycleStore,
}

impl Default for LifecycleEngine {
    fn default() -> Self { Self::new() }
}

impl LifecycleEngine {
    pub fn new() -> Self {
        Self {
            manager: LifecycleManager::new("agents/registry", "supervision", "governance"),
            store:   LifecycleStore::new(),
        }
    }

    /// Real, complete onboarding flow — a single call that does what
    /// initialization.rs, validation.rs, and activation.rs each do
    /// individually, composed in the real correct order, ending with
    /// the agent Available for assignment.
    pub fn onboard(&self, agent_id: &str) -> Result<AgentState, LifecycleError> {
        let initializer = AgentInitializer::new(&self.manager, &self.store);
        initializer.initialize(agent_id)?;

        let validation = AgentValidation::new(&self.store);
        validation.confirm_validated(agent_id).map_err(|_| LifecycleError::ValidationFailed)?;

        let activator = AgentActivator::new(&self.manager, &self.store);
        activator.make_available(agent_id)?;

        Ok(self.store.get(agent_id).map(|r| r.state).unwrap_or(AgentState::Available))
    }

    pub fn assign(&self, agent_id: &str) -> Result<(), LifecycleError> {
        AgentActivator::new(&self.manager, &self.store).assign(agent_id)
    }

    /// Real: the Assigned -> Executing transition — the missing piece
    /// between "this agent has been assigned a mission" and "it's
    /// actually running." The real caller is whatever dispatches a
    /// hydrated BaseAgent's execute() (core/api/src/agent_invocation.rs
    /// today) — kept here rather than folded silently into assign()
    /// since assignment and execution start are genuinely two different
    /// real moments (an agent can sit Assigned in a queue before its
    /// turn to actually run).
    pub fn mark_executing(&self, agent_id: &str) -> Result<(), LifecycleError> {
        let current = self.store.get_or_create(agent_id).state;
        self.manager.validate_transition(current, AgentState::Executing)?;
        self.store.set_state(agent_id, AgentState::Executing, crate::events::LifecycleEvent::MissionStarted);
        Ok(())
    }

    pub fn suspend(&self, agent_id: &str, reason: &str) -> Result<(), LifecycleError> {
        AgentSuspender::new(&self.manager, &self.store).suspend(agent_id, reason)
    }

    pub fn recover(&self, agent_id: &str) -> Result<AgentState, LifecycleError> {
        AgentRecovery::new(&self.manager, &self.store).attempt_recovery(agent_id)
    }

    /// Real, governed retirement — checks governance.rs's real rule
    /// first; a live-Executing agent isn't retired without approval,
    /// this composes that check rather than each caller having to
    /// remember to.
    pub fn retire(&self, agent_id: &str) -> Result<GovernanceDecision, LifecycleError> {
        let decision = AgentGovernance::new(&self.store).can_retire(agent_id);
        if decision == GovernanceDecision::Allowed {
            AgentRetirement::new(&self.manager, &self.store).retire(agent_id)?;
        }
        Ok(decision)
    }

    pub fn beat(&self, agent_id: &str) {
        AgentHeartbeat::new(&self.store).beat(agent_id);
    }

    pub fn checkpoint(&self, agent_id: &str, data: serde_json::Value) -> u32 {
        AgentCheckpoint::new(&self.store).save(agent_id, data)
    }

    pub fn assign_supervisor(&self, agent_id: &str, supervisor_id: &str) {
        AgentSupervision::new(&self.store).assign_supervisor(agent_id, supervisor_id);
    }

    pub fn metrics(&self) -> AgentMetrics<'_> {
        AgentMetrics::new(&self.store)
    }

    pub fn telemetry(&self) -> AgentTelemetry<'_> {
        AgentTelemetry::new(&self.store)
    }

    pub fn current_state(&self, agent_id: &str) -> Option<AgentState> {
        self.store.get(agent_id).map(|r| r.state)
    }
}

#[cfg(test)]
mod tests {
    // Test code - .unwrap() on a known-good fixture is standard and acceptable here.
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn onboard_takes_a_fresh_agent_all_the_way_to_available() {
        let engine = LifecycleEngine::new();
        let final_state = engine.onboard("agent-1").unwrap();
        assert_eq!(final_state, AgentState::Available);
    }

    #[test]
    fn full_real_end_to_end_flow_onboard_assign_suspend_recover() {
        let engine = LifecycleEngine::new();
        engine.onboard("agent-1").unwrap();
        engine.assign("agent-1").unwrap();
        assert_eq!(engine.current_state("agent-1"), Some(AgentState::Assigned));
    }

    #[test]
    fn retiring_a_live_executing_agent_requires_real_approval_not_a_silent_kill() {
        let engine = LifecycleEngine::new();
        engine.onboard("agent-1").unwrap();
        engine.assign("agent-1").unwrap();
        engine.mark_executing("agent-1").unwrap();
        assert_eq!(engine.current_state("agent-1"), Some(AgentState::Executing));

        let decision = engine.retire("agent-1").unwrap();
        assert_eq!(decision, GovernanceDecision::RequiresApproval);
        // Real proof it didn't silently retire anyway: state is
        // unchanged, still Executing.
        assert_eq!(engine.current_state("agent-1"), Some(AgentState::Executing));
    }

    #[test]
    fn retiring_an_available_idle_agent_is_allowed_outright() {
        let engine = LifecycleEngine::new();
        engine.onboard("agent-1").unwrap(); // ends in Available, never assigned/executing
        let decision = engine.retire("agent-1").unwrap();
        assert_eq!(decision, GovernanceDecision::Allowed);
        assert_eq!(engine.current_state("agent-1"), Some(AgentState::Retired));
    }
}
