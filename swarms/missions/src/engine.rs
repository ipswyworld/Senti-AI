// swarms/missions/src/engine.rs
// MissionEngine structure definition

use crate::planner::MissionPlanner;
use crate::validator::MissionValidator;
use crate::optimizer::MissionOptimizer;
use crate::scheduler::MissionScheduler;

pub struct MissionEngine {
    pub planner:   MissionPlanner,
    pub validator: MissionValidator,
    pub optimizer: MissionOptimizer,
    pub scheduler: MissionScheduler,
}

impl MissionEngine {
    pub fn new() -> Self {
        Self {
            planner:   MissionPlanner,
            validator: MissionValidator,
            optimizer: MissionOptimizer,
            scheduler: MissionScheduler,
        }
    }
}
