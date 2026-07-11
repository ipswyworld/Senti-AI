// swarms/missions/src/planner.rs
//
// Layer 10: was `pub struct MissionPlanner;` with no methods (confirmed
// directly). Real: composes decomposition.rs's real task splitting
// with estimator.rs's real cost/runtime formula into an actual
// ExecutionPlan — kept as a unit struct (no fields) because
// engine.rs's real MissionEngine::new() already constructs it via bare
// `MissionPlanner` literal syntax; real behavior lives in associated
// functions operating on explicitly passed state, matching the same
// shape used across this pass's other engine-composed unit structs.

use crate::types::ExecutionPlan;
use crate::estimator::ResourceEstimator;
use crate::decomposition::GoalDecomposer;

pub struct MissionPlanner;

impl MissionPlanner {
    pub fn plan(&self, objective: &str, required_agents: Vec<String>) -> ExecutionPlan {
        let ordered_tasks = GoalDecomposer::decompose(objective);
        let estimator = ResourceEstimator::default();
        ExecutionPlan {
            estimated_runtime: estimator.estimate_runtime_seconds(&ordered_tasks),
            estimated_cost:    estimator.estimate_cost(&required_agents),
            ordered_tasks,
            required_agents,
        }
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn plan_really_composes_real_decomposition_and_real_estimation() {
        let plan = MissionPlanner.plan(
            "gather receipts then file VAT return",
            vec!["accounting.vat".to_string()],
        );
        assert_eq!(plan.ordered_tasks.len(), 2);
        assert_eq!(plan.estimated_runtime, 60); // 2 tasks * 30s default
        assert_eq!(plan.estimated_cost, 0.05);  // 1 agent * 0.05 default
    }
}
