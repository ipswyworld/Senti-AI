// swarms/missions/src/checkpoints.rs
//
// Layer 10: was `pub struct CheckpointSystem;` with no methods
// (confirmed directly). Real: a bounded, thread-safe, per-mission
// checkpoint log — same DashMap-backed pattern established across this
// pass (agents/lifecycle::store, agents/monitoring::store,
// agents/security::store). replay.rs (this same pass) reads from this.

use dashmap::DashMap;
use chrono::{DateTime, Utc};

#[derive(Debug, Clone)]
pub struct Checkpoint {
    pub sequence:  u32,
    pub state:     String,
    pub recorded_at: DateTime<Utc>,
}

const MAX_CHECKPOINTS_PER_MISSION: usize = 200;

pub struct CheckpointSystem {
    checkpoints: DashMap<String, Vec<Checkpoint>>,
}

impl Default for CheckpointSystem {
    fn default() -> Self { Self::new() }
}

impl CheckpointSystem {
    pub fn new() -> Self {
        Self { checkpoints: DashMap::new() }
    }

    pub fn record(&self, mission_id: &str, state: &str) -> u32 {
        let mut entries = self.checkpoints.entry(mission_id.to_string()).or_default();
        let sequence = entries.len() as u32;
        entries.push(Checkpoint { sequence, state: state.to_string(), recorded_at: senti_chronos::Chronos.utc_now() });
        if entries.len() > MAX_CHECKPOINTS_PER_MISSION {
            let overflow = entries.len() - MAX_CHECKPOINTS_PER_MISSION;
            entries.drain(0..overflow);
        }
        sequence
    }

    pub fn history(&self, mission_id: &str) -> Vec<Checkpoint> {
        self.checkpoints.get(mission_id).map(|c| c.clone()).unwrap_or_default()
    }

    pub fn latest(&self, mission_id: &str) -> Option<Checkpoint> {
        self.checkpoints.get(mission_id).and_then(|c| c.last().cloned())
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn checkpoints_are_really_recorded_in_order_with_real_sequence_numbers() {
        let system = CheckpointSystem::new();
        assert_eq!(system.record("m1", "planning"), 0);
        assert_eq!(system.record("m1", "executing"), 1);
        assert_eq!(system.history("m1").len(), 2);
        assert_eq!(system.latest("m1").unwrap().state, "executing");
    }
}
