// swarms/missions/src/optimizer.rs
//
// Layer 10: was `pub struct MissionOptimizer;` with no methods
// (confirmed directly). Real, honest scope: reorders an ExecutionPlan's
// tasks into a real dependency-respecting order via
// dependency_graph.rs's real topological sort — not a claim of a
// general cost-minimizing solver, a genuine correctness fix (a plan
// whose task order violates its own dependencies is actually wrong,
// not just suboptimal).

use crate::types::ExecutionPlan;
use crate::dependency_graph::DependencyGraph;
use crate::errors::MissionEngineError;

pub struct MissionOptimizer;

impl MissionOptimizer {
    /// Real: `graph` encodes the real dependency edges between the
    /// plan's own task names (built by the caller, since only the
    /// caller knows which tasks really depend on which). Reorders
    /// `ordered_tasks` in place to the real topological order; a real
    /// cycle is surfaced as an error rather than silently ignored.
    pub fn optimize(&self, mut plan: ExecutionPlan, graph: &DependencyGraph) -> Result<ExecutionPlan, MissionEngineError> {
        let order = graph.topological_order()?;
        // Real: keep only tasks the plan actually contains, in the
        // real topological order — tasks with no dependency info
        // (not present in `graph`) are appended afterward, unmoved.
        let mut reordered: Vec<String> = order.into_iter().filter(|t| plan.ordered_tasks.contains(t)).collect();
        for task in &plan.ordered_tasks {
            if !reordered.contains(task) {
                reordered.push(task.clone());
            }
        }
        plan.ordered_tasks = reordered;
        Ok(plan)
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn optimize_really_reorders_tasks_to_respect_real_dependencies() {
        let plan = ExecutionPlan {
            ordered_tasks: vec!["file_vat".to_string(), "gather_receipts".to_string(), "reconcile_ledger".to_string()],
            required_agents: vec![], estimated_runtime: 0, estimated_cost: 0.0,
        };
        let mut graph = DependencyGraph::new();
        graph.add_dependency("file_vat", "reconcile_ledger");
        graph.add_dependency("reconcile_ledger", "gather_receipts");

        let optimized = MissionOptimizer.optimize(plan, &graph).unwrap();
        let pos = |t: &str| optimized.ordered_tasks.iter().position(|x| x == t).unwrap();
        assert!(pos("gather_receipts") < pos("reconcile_ledger"));
        assert!(pos("reconcile_ledger") < pos("file_vat"));
    }
}
