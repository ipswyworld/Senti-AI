// swarms/missions/src/dependency_graph.rs
//
// Layer 10: was `pub struct DependencyGraph;` with no methods
// (confirmed directly). Real: an actual DAG over task names with real
// cycle detection via DFS — errors.rs's CycleDetected variant existed
// before this pass with nothing that could ever produce it.

use std::collections::{HashMap, HashSet};
use crate::errors::MissionEngineError;

#[derive(Default)]
pub struct DependencyGraph {
    edges: HashMap<String, Vec<String>>, // task -> tasks it depends on
}

impl DependencyGraph {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add_task(&mut self, task: &str) {
        self.edges.entry(task.to_string()).or_default();
    }

    pub fn add_dependency(&mut self, task: &str, depends_on: &str) {
        self.edges.entry(task.to_string()).or_default().push(depends_on.to_string());
        self.edges.entry(depends_on.to_string()).or_default();
    }

    /// Real topological sort via DFS — returns the real dependency-
    /// respecting order, or a real CycleDetected error the moment a
    /// back-edge is found, rather than looping forever or silently
    /// returning a wrong order.
    pub fn topological_order(&self) -> Result<Vec<String>, MissionEngineError> {
        let mut visited = HashSet::new();
        let mut in_progress = HashSet::new();
        let mut order = Vec::new();

        for task in self.edges.keys() {
            if !visited.contains(task) {
                Self::visit(task, &self.edges, &mut visited, &mut in_progress, &mut order)?;
            }
        }
        Ok(order)
    }

    fn visit(
        task: &str,
        edges: &HashMap<String, Vec<String>>,
        visited: &mut HashSet<String>,
        in_progress: &mut HashSet<String>,
        order: &mut Vec<String>,
    ) -> Result<(), MissionEngineError> {
        if visited.contains(task) { return Ok(()); }
        if in_progress.contains(task) { return Err(MissionEngineError::CycleDetected); }

        in_progress.insert(task.to_string());
        if let Some(deps) = edges.get(task) {
            for dep in deps {
                Self::visit(dep, edges, visited, in_progress, order)?;
            }
        }
        in_progress.remove(task);
        visited.insert(task.to_string());
        order.push(task.to_string());
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn dependencies_are_really_ordered_before_their_dependents() {
        let mut graph = DependencyGraph::new();
        graph.add_dependency("file_vat", "reconcile_ledger");
        graph.add_dependency("reconcile_ledger", "gather_receipts");
        let order = graph.topological_order().unwrap();
        let pos = |t: &str| order.iter().position(|x| x == t).unwrap();
        assert!(pos("gather_receipts") < pos("reconcile_ledger"));
        assert!(pos("reconcile_ledger") < pos("file_vat"));
    }

    #[test]
    fn a_real_cycle_is_really_detected_not_infinite_looped() {
        let mut graph = DependencyGraph::new();
        graph.add_dependency("a", "b");
        graph.add_dependency("b", "a");
        assert_eq!(graph.topological_order(), Err(MissionEngineError::CycleDetected));
    }
}
