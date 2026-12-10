// swarms/control_plane/src/coordinator.rs
//
// SwarmCoordinator (MASTER_WORK_QUEUE W10). This was a 10-line stub; the spec named it as the one place in the control
// plane where new code was genuinely needed. It decides HOW a mission's tasks may run, and nothing else:
//
//   plan()       validates a mission's task graph before anything runs: task count, dependency indices, cycles
//                (delegated to swarms/missions::DependencyGraph, not re-implemented), a delegation depth cap, and
//                agent-level delegation cycles (A -> B -> A is rejected, not recursed). Returns the waves to run.
//   ready()      which tasks may start now, given what has finished.
//   blocked_by() every task that can no longer run because something it depends on failed.
//
// It is pure (no I/O, no clock, no agent calls), so the rules are unit-tested here; core/api/src/agent_missions.rs
// runs the tasks and persists the results.

use std::collections::{BTreeSet, HashSet};
use senti_swarm_missions::DependencyGraph;

/// Longest chain of tasks one mission may contain (a task, what it hands to, what that hands to).
pub const MAX_DELEGATION_DEPTH: usize = 3;
/// Most tasks (agent invocations) in one mission.
pub const MAX_MISSION_TASKS: usize = 8;

/// One task of a mission: which agent runs it and which earlier tasks (by index) it needs first.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CoordinatedTask {
    pub agent_key:  String,
    pub depends_on: Vec<usize>,
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum CoordinationError {
    #[error("a mission needs at least one task")]
    Empty,
    #[error("a mission may have at most {max} tasks, this one has {got}")]
    TooManyTasks { max: usize, got: usize },
    #[error("task {task} depends on task {dep}, which does not exist")]
    UnknownDependency { task: usize, dep: usize },
    #[error("task {0} depends on itself")]
    SelfDependency(usize),
    #[error("the task dependencies form a cycle")]
    Cycle,
    #[error("agent '{agent}' appears twice on one delegation chain (task {task}); A -> B -> A is not allowed")]
    DelegationCycle { agent: String, task: usize },
    #[error("the longest delegation chain is {depth} tasks; the limit is {max}")]
    TooDeep { depth: usize, max: usize },
}

/// A validated mission: tasks grouped into waves (every task in a wave depends only on earlier waves).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CoordinationPlan {
    /// `level[i]` = 0 for a task with no dependencies, else 1 + the highest level among its dependencies.
    pub level: Vec<usize>,
    pub waves: Vec<Vec<usize>>,
    /// Tasks on the longest chain (max level + 1).
    pub depth: usize,
}

pub struct SwarmCoordinator {
    max_tasks: usize,
    max_depth: usize,
}

impl Default for SwarmCoordinator {
    fn default() -> Self { Self::new() }
}

impl SwarmCoordinator {
    pub fn new() -> Self {
        Self { max_tasks: MAX_MISSION_TASKS, max_depth: MAX_DELEGATION_DEPTH }
    }

    pub fn with_limits(max_tasks: usize, max_depth: usize) -> Self {
        Self { max_tasks, max_depth }
    }

    pub fn plan(&self, tasks: &[CoordinatedTask]) -> Result<CoordinationPlan, CoordinationError> {
        if tasks.is_empty() {
            return Err(CoordinationError::Empty);
        }
        if tasks.len() > self.max_tasks {
            return Err(CoordinationError::TooManyTasks { max: self.max_tasks, got: tasks.len() });
        }
        let mut graph = DependencyGraph::new();
        for i in 0..tasks.len() {
            graph.add_task(&i.to_string());
        }
        for (i, t) in tasks.iter().enumerate() {
            for &d in &t.depends_on {
                if d >= tasks.len() {
                    return Err(CoordinationError::UnknownDependency { task: i, dep: d });
                }
                if d == i {
                    return Err(CoordinationError::SelfDependency(i));
                }
                graph.add_dependency(&i.to_string(), &d.to_string());
            }
        }
        let order: Vec<usize> = graph
            .topological_order()
            .map_err(|_| CoordinationError::Cycle)?
            .into_iter()
            .filter_map(|s| s.parse().ok())
            .collect();

        // Levels and, per task, the agents above it on any chain. Walking in topological order means every
        // dependency is computed before the task that needs it.
        let mut level = vec![0usize; tasks.len()];
        let mut ancestors: Vec<BTreeSet<String>> = vec![BTreeSet::new(); tasks.len()];
        for &i in &order {
            let mut anc = BTreeSet::new();
            let mut lvl = 0;
            for &d in &tasks[i].depends_on {
                lvl = lvl.max(level[d] + 1);
                anc.extend(ancestors[d].iter().cloned());
                anc.insert(tasks[d].agent_key.clone());
            }
            if anc.contains(&tasks[i].agent_key) {
                return Err(CoordinationError::DelegationCycle { agent: tasks[i].agent_key.clone(), task: i });
            }
            level[i] = lvl;
            ancestors[i] = anc;
        }
        let depth = level.iter().copied().max().unwrap_or(0) + 1;
        if depth > self.max_depth {
            return Err(CoordinationError::TooDeep { depth, max: self.max_depth });
        }
        let mut waves = vec![Vec::new(); depth];
        for (i, &l) in level.iter().enumerate() {
            waves[l].push(i);
        }
        Ok(CoordinationPlan { level, waves, depth })
    }

    /// Tasks that may start now: not started yet, and every dependency has completed. Ascending index order.
    pub fn ready(tasks: &[CoordinatedTask], completed: &HashSet<usize>, started: &HashSet<usize>) -> Vec<usize> {
        (0..tasks.len())
            .filter(|i| !started.contains(i) && tasks[*i].depends_on.iter().all(|d| completed.contains(d)))
            .collect()
    }

    /// Every task that depends, directly or through other tasks, on one of `failed`. Ascending index order.
    pub fn blocked_by(tasks: &[CoordinatedTask], failed: &HashSet<usize>) -> Vec<usize> {
        let mut blocked: HashSet<usize> = HashSet::new();
        loop {
            let before = blocked.len();
            for (i, t) in tasks.iter().enumerate() {
                if !failed.contains(&i) && t.depends_on.iter().any(|d| failed.contains(d) || blocked.contains(d)) {
                    blocked.insert(i);
                }
            }
            if blocked.len() == before {
                break;
            }
        }
        let mut out: Vec<usize> = blocked.into_iter().collect();
        out.sort_unstable();
        out
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    fn t(agent: &str, deps: &[usize]) -> CoordinatedTask {
        CoordinatedTask { agent_key: agent.to_string(), depends_on: deps.to_vec() }
    }

    #[test]
    fn independent_tasks_run_in_one_wave_and_a_chain_in_order() {
        let c = SwarmCoordinator::new();
        let p = c.plan(&[t("tax.vat", &[]), t("tax.paye", &[])]).unwrap();
        assert_eq!(p.waves, vec![vec![0, 1]]);
        assert_eq!(p.depth, 1);
        let p = c.plan(&[t("a", &[]), t("b", &[0]), t("c", &[1, 0])]).unwrap();
        assert_eq!(p.waves, vec![vec![0], vec![1], vec![2]]);
        assert_eq!(p.level, vec![0, 1, 2]);
    }

    #[test]
    fn a_delegation_cycle_a_to_b_to_a_is_rejected() {
        let err = SwarmCoordinator::new().plan(&[t("a", &[]), t("b", &[0]), t("a", &[1])]).unwrap_err();
        assert_eq!(err, CoordinationError::DelegationCycle { agent: "a".into(), task: 2 });
        // the same agent twice on SEPARATE branches is fine
        assert!(SwarmCoordinator::new().plan(&[t("a", &[]), t("a", &[])]).is_ok());
    }

    #[test]
    fn dependency_cycles_self_references_and_bad_indices_are_rejected() {
        let c = SwarmCoordinator::new();
        assert_eq!(c.plan(&[t("a", &[1]), t("b", &[0])]).unwrap_err(), CoordinationError::Cycle);
        assert_eq!(c.plan(&[t("a", &[0])]).unwrap_err(), CoordinationError::SelfDependency(0));
        assert_eq!(c.plan(&[t("a", &[5])]).unwrap_err(), CoordinationError::UnknownDependency { task: 0, dep: 5 });
        assert_eq!(c.plan(&[]).unwrap_err(), CoordinationError::Empty);
    }

    #[test]
    fn the_depth_cap_and_task_cap_are_enforced() {
        let c = SwarmCoordinator::new();
        assert!(c.plan(&[t("a", &[]), t("b", &[0]), t("c", &[1])]).is_ok(), "3 deep is allowed");
        assert_eq!(
            c.plan(&[t("a", &[]), t("b", &[0]), t("c", &[1]), t("d", &[2])]).unwrap_err(),
            CoordinationError::TooDeep { depth: 4, max: MAX_DELEGATION_DEPTH }
        );
        let many: Vec<_> = (0..MAX_MISSION_TASKS + 1).map(|i| t(&format!("x{i}"), &[])).collect();
        assert!(matches!(c.plan(&many), Err(CoordinationError::TooManyTasks { .. })));
    }

    #[test]
    fn ready_and_blocked_follow_the_dependencies() {
        let tasks = [t("a", &[]), t("b", &[0]), t("c", &[1]), t("d", &[])];
        let none = HashSet::new();
        assert_eq!(SwarmCoordinator::ready(&tasks, &none, &none), vec![0, 3]);
        let done: HashSet<usize> = [0].into();
        let started: HashSet<usize> = [0, 3].into();
        assert_eq!(SwarmCoordinator::ready(&tasks, &done, &started), vec![1]);
        let failed: HashSet<usize> = [0].into();
        assert_eq!(SwarmCoordinator::blocked_by(&tasks, &failed), vec![1, 2], "transitively blocked; d is unaffected");
    }
}
