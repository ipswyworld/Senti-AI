// agents/runtime/src/scheduler.rs
// Deterministic agent task scheduler

use std::collections::{BinaryHeap, HashMap};
use std::cmp::Ordering;
use std::sync::{Arc, Mutex};
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum SchedulingType {
    Immediate,
    Scheduled,
    EventDriven,
    Periodic,
    Manual,
    Retry,
    Priority,
    Batch,
    LongRunning,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum TaskPriority {
    Background,
    Low,
    Normal,
    High,
    Critical,
}

impl TaskPriority {
    pub fn to_score(&self) -> u8 {
        match self {
            Self::Background => 1,
            Self::Low => 2,
            Self::Normal => 3,
            Self::High => 4,
            Self::Critical => 5,
        }
    }
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ScheduledTask {
    pub task_id: Uuid,
    pub mission_id: Uuid,
    pub priority: TaskPriority,
    pub scheduling_type: SchedulingType,
    pub agent_role: String,
    pub command: String,
    pub payload: serde_json::Value,
}

impl Eq for ScheduledTask {}

impl PartialEq for ScheduledTask {
    fn eq(&self, other: &Self) -> bool {
        self.priority.to_score() == other.priority.to_score()
    }
}

impl Ord for ScheduledTask {
    fn cmp(&self, other: &Self) -> Ordering {
        self.priority.to_score().cmp(&other.priority.to_score())
    }
}

impl PartialOrd for ScheduledTask {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

#[derive(Debug, Default)]
pub struct SchedulerState {
    queue: BinaryHeap<ScheduledTask>,
    active_assignments: HashMap<Uuid, String>, // task_id -> agent_id
}

#[derive(Debug, Clone)]
pub struct AgentScheduler {
    state: Arc<Mutex<SchedulerState>>,
}

impl AgentScheduler {
    pub fn new() -> Self {
        Self {
            state: Arc::new(Mutex::new(SchedulerState::default())),
        }
    }

    pub fn schedule_task(&self, task: ScheduledTask) {
        let mut state = self.state.lock().expect("SchedulerState mutex poisoned by a prior panicking holder");
        state.queue.push(task);
    }

    pub fn pop_next_task(&self) -> Option<ScheduledTask> {
        let mut state = self.state.lock().expect("SchedulerState mutex poisoned by a prior panicking holder");
        state.queue.pop()
    }

    pub fn assign_task(&self, task_id: Uuid, agent_id: &str) {
        let mut state = self.state.lock().expect("SchedulerState mutex poisoned by a prior panicking holder");
        state.active_assignments.insert(task_id, agent_id.to_string());
    }

    pub fn complete_task(&self, task_id: Uuid) {
        let mut state = self.state.lock().expect("SchedulerState mutex poisoned by a prior panicking holder");
        state.active_assignments.remove(&task_id);
    }

    pub fn is_active(&self, task_id: Uuid) -> bool {
        let state = self.state.lock().expect("SchedulerState mutex poisoned by a prior panicking holder");
        state.active_assignments.contains_key(&task_id)
    }

    pub fn queue_len(&self) -> usize {
        let state = self.state.lock().expect("SchedulerState mutex poisoned by a prior panicking holder");
        state.queue.len()
    }
}
