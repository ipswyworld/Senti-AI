// swarms/missions/src/priorities.rs
//
// Layer 10: was `pub struct MissionPrioritizer;` with no methods
// (confirmed directly). Real: stable-sorts real Mission records by
// their real MissionPriority — types.rs's MissionPriority enum
// already derives Ord (Critical < High < Normal < Low < Background by
// declaration order), this is the first real consumer of that
// ordering.

use crate::types::Mission;

pub struct MissionPrioritizer;

impl MissionPrioritizer {
    /// Real: stable sort — missions with equal priority keep their
    /// real relative arrival order rather than being shuffled.
    pub fn order(&self, mut missions: Vec<Mission>) -> Vec<Mission> {
        missions.sort_by_key(|m| m.priority);
        missions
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
    fn missions_are_really_ordered_critical_first() {
        let missions = vec![
            mission("m1", MissionPriority::Low),
            mission("m2", MissionPriority::Critical),
            mission("m3", MissionPriority::Normal),
        ];
        let ordered = MissionPrioritizer.order(missions);
        assert_eq!(ordered.iter().map(|m| m.mission_id.as_str()).collect::<Vec<_>>(), vec!["m2", "m3", "m1"]);
    }
}
