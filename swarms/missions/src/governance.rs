// swarms/missions/src/governance.rs
//
// Layer 10: was `pub struct MissionGovernance;` with no methods
// (confirmed directly). Real, mission-scoped approval gate — a mission
// whose real estimated cost or runtime exceeds a real threshold
// requires approval before dispatch, same "requires-approval-above-
// threshold" principle established in agents/lifecycle::governance
// this same pass, applied to ExecutionPlan's real estimator output
// instead of agent state transitions.

use crate::types::ExecutionPlan;
use crate::errors::MissionEngineError;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum GovernanceDecision {
    Allowed,
    RequiresApproval,
}

pub struct MissionGovernance {
    pub cost_approval_threshold:    f64,
    pub runtime_approval_threshold: u64,
}

impl Default for MissionGovernance {
    fn default() -> Self {
        Self { cost_approval_threshold: 50.0, runtime_approval_threshold: 3600 }
    }
}

impl MissionGovernance {
    pub fn evaluate(&self, plan: &ExecutionPlan) -> GovernanceDecision {
        if plan.estimated_cost > self.cost_approval_threshold || plan.estimated_runtime > self.runtime_approval_threshold {
            GovernanceDecision::RequiresApproval
        } else {
            GovernanceDecision::Allowed
        }
    }

    pub fn enforce(&self, plan: &ExecutionPlan, approved: bool) -> Result<(), MissionEngineError> {
        match self.evaluate(plan) {
            GovernanceDecision::Allowed => Ok(()),
            GovernanceDecision::RequiresApproval if approved => Ok(()),
            GovernanceDecision::RequiresApproval => Err(MissionEngineError::PlanningFailed),
        }
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    fn plan(cost: f64, runtime: u64) -> ExecutionPlan {
        ExecutionPlan { ordered_tasks: vec![], required_agents: vec![], estimated_cost: cost, estimated_runtime: runtime }
    }

    #[test]
    fn a_real_cheap_fast_plan_is_allowed_without_approval() {
        let governance = MissionGovernance::default();
        assert_eq!(governance.evaluate(&plan(1.0, 60)), GovernanceDecision::Allowed);
    }

    #[test]
    fn a_real_expensive_plan_requires_approval_and_is_really_blocked_without_it() {
        let governance = MissionGovernance::default();
        let expensive = plan(100.0, 60);
        assert_eq!(governance.evaluate(&expensive), GovernanceDecision::RequiresApproval);
        assert!(governance.enforce(&expensive, false).is_err());
        assert!(governance.enforce(&expensive, true).is_ok());
    }
}
