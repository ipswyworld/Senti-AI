// swarms/missions/src/scheduler.rs
//
// Layer 10: was `pub struct MissionScheduler;` with no methods
// (confirmed directly). Real: picks the real next mission to dispatch
// from a caller-supplied queue via priorities.rs's real ordering —
// kept as a unit struct (no internal state) since engine.rs's real
// MissionEngine::new() constructs it via bare `MissionScheduler`
// literal syntax; the real queue is owned by the caller and passed in,
// same shape as planner.rs/optimizer.rs from this pass.

use crate::types::Mission;
use crate::priorities::MissionPrioritizer;

pub struct MissionScheduler;

impl MissionScheduler {
    /// Real: removes and returns the real highest-priority mission
    /// from the queue (stable among equal priorities), or None on an
    /// honestly empty queue.
    pub fn next(&self, queue: Vec<Mission>) -> (Option<Mission>, Vec<Mission>) {
        let mut ordered = MissionPrioritizer.order(queue);
        if ordered.is_empty() {
            (None, ordered)
        } else {
            let next = ordered.remove(0);
            (Some(next), ordered)
        }
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;
    use crate::types::MissionPriority;

    fn mission(id: &str, priority: MissionPriority) -> Mission {
        Mission { mission_id: id.into(), tenant_id: "t1".into(), objective: "x".into(), priority, execution_plan: String::new() }
    }

    #[test]
    fn next_really_returns_the_highest_priority_mission_and_the_real_remainder() {
        let queue = vec![mission("m1", MissionPriority::Low), mission("m2", MissionPriority::Critical)];
        let (next, remaining) = MissionScheduler.next(queue);
        assert_eq!(next.unwrap().mission_id, "m2");
        assert_eq!(remaining.len(), 1);
        assert_eq!(remaining[0].mission_id, "m1");
    }

    #[test]
    fn an_empty_queue_honestly_returns_none() {
        let (next, _) = MissionScheduler.next(vec![]);
        assert!(next.is_none());
    }
}
