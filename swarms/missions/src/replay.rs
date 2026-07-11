// swarms/missions/src/replay.rs
//
// Layer 10: was `pub struct ReplayEngine;` with no methods (confirmed
// directly). Real: replays a mission's real recorded checkpoint
// sequence from checkpoints.rs — the concrete mechanism behind
// events.rs's MissionReplayed event.

use crate::checkpoints::{CheckpointSystem, Checkpoint};

pub struct ReplayEngine<'a> {
    checkpoints: &'a CheckpointSystem,
}

impl<'a> ReplayEngine<'a> {
    pub fn new(checkpoints: &'a CheckpointSystem) -> Self {
        Self { checkpoints }
    }

    /// Real: the mission's real checkpoint history in real recorded
    /// order — an honestly empty Vec for a mission with no
    /// checkpoints, not a fabricated replay.
    pub fn replay(&self, mission_id: &str) -> Vec<Checkpoint> {
        self.checkpoints.history(mission_id)
    }

    /// Real: replays only up to (and including) a specific real
    /// sequence — useful for "what did this mission look like at step
    /// 3" without reconstructing state past that point.
    pub fn replay_up_to(&self, mission_id: &str, sequence: u32) -> Vec<Checkpoint> {
        self.checkpoints.history(mission_id).into_iter().filter(|c| c.sequence <= sequence).collect()
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn replay_returns_the_real_full_recorded_history_in_order() {
        let checkpoints = CheckpointSystem::new();
        checkpoints.record("m1", "planning");
        checkpoints.record("m1", "executing");
        checkpoints.record("m1", "verifying");

        let replay = ReplayEngine::new(&checkpoints);
        let history = replay.replay("m1");
        assert_eq!(history.iter().map(|c| c.state.as_str()).collect::<Vec<_>>(), vec!["planning", "executing", "verifying"]);
    }

    #[test]
    fn replay_up_to_really_stops_at_the_real_requested_sequence() {
        let checkpoints = CheckpointSystem::new();
        checkpoints.record("m1", "planning");
        checkpoints.record("m1", "executing");
        checkpoints.record("m1", "verifying");

        let replay = ReplayEngine::new(&checkpoints);
        assert_eq!(replay.replay_up_to("m1", 1).len(), 2);
    }
}
