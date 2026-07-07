// swarms/control_plane/src/mission_planner.rs
// MissionPlanner definition and planning logic

use crate::errors::SwarmControlError;
use crate::types::SwarmType;
use serde_json::{json, Value};

pub struct MissionPlanner;

impl MissionPlanner {
    pub fn new() -> Self {
        Self
    }

    pub fn break_mission_into_tasks(&self, mission_goal: &str) -> Vec<String> {
        vec![
            format!("Decompose goal: {}", mission_goal),
            "Assign roles".to_string(),
            "Execute and verify results".to_string(),
        ]
    }

    pub fn estimate_resources(&self, _tasks: &[String]) -> Value {
        json!({
            "estimated_cpu_seconds": 120,
            "estimated_gpu_seconds": 0,
            "estimated_tokens_limit": 100000,
        })
    }

    pub fn determine_swarm_type(&self, mission_goal: &str) -> SwarmType {
        if mission_goal.contains("platform") {
            SwarmType::Platform
        } else if mission_goal.contains("customer") {
            SwarmType::Customer
        } else {
            SwarmType::Team
        }
    }

    pub fn estimate_duration(&self, tasks_count: usize) -> u64 {
        (tasks_count as u64) * 30 // 30 seconds per task estimation
    }

    pub fn produce_execution_plan(&self, mission_goal: &str) -> Result<Value, SwarmControlError> {
        let tasks = self.break_mission_into_tasks(mission_goal);
        let resources = self.estimate_resources(&tasks);
        let swarm_type = self.determine_swarm_type(mission_goal);
        let duration = self.estimate_duration(tasks.len());

        Ok(json!({
            "goal": mission_goal,
            "tasks": tasks,
            "resources": resources,
            "swarm_type": format!("{:?}", swarm_type),
            "estimated_duration_seconds": duration,
        }))
    }
}
