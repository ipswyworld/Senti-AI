// agents/runtime/src/queues.rs
// Implements the 7 governated runtime queues

use crate::scheduler::ScheduledTask;
use std::collections::VecDeque;
use std::sync::{Arc, Mutex};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum QueueType {
    Critical,
    High,
    Normal,
    Background,
    Retry,
    Delayed,
    DeadLetter,
}

#[derive(Debug, Default)]
struct QueuesState {
    critical_queue:   VecDeque<ScheduledTask>,
    high_queue:       VecDeque<ScheduledTask>,
    normal_queue:     VecDeque<ScheduledTask>,
    background_queue: VecDeque<ScheduledTask>,
    retry_queue:      VecDeque<ScheduledTask>,
    delayed_queue:    VecDeque<ScheduledTask>,
    dead_letter_queue:VecDeque<ScheduledTask>,
}

#[derive(Debug, Clone)]
pub struct QueueManager {
    state: Arc<Mutex<QueuesState>>,
}

impl QueueManager {
    pub fn new() -> Self {
        Self {
            state: Arc::new(Mutex::new(QueuesState::default())),
        }
    }

    pub fn push_task(&self, task: ScheduledTask, queue_type: QueueType) {
        let mut state = self.state.lock().expect("QueuesState mutex poisoned by a prior panicking holder");
        match queue_type {
            QueueType::Critical => state.critical_queue.push_back(task),
            QueueType::High => state.high_queue.push_back(task),
            QueueType::Normal => state.normal_queue.push_back(task),
            QueueType::Background => state.background_queue.push_back(task),
            QueueType::Retry => state.retry_queue.push_back(task),
            QueueType::Delayed => state.delayed_queue.push_back(task),
            QueueType::DeadLetter => state.dead_letter_queue.push_back(task),
        }
    }

    pub fn pop_next_task(&self) -> Option<(ScheduledTask, QueueType)> {
        let mut state = self.state.lock().expect("QueuesState mutex poisoned by a prior panicking holder");
        
        // Critical has highest precedence
        if let Some(task) = state.critical_queue.pop_front() {
            return Some((task, QueueType::Critical));
        }
        if let Some(task) = state.high_queue.pop_front() {
            return Some((task, QueueType::High));
        }
        if let Some(task) = state.normal_queue.pop_front() {
            return Some((task, QueueType::Normal));
        }
        if let Some(task) = state.background_queue.pop_front() {
            return Some((task, QueueType::Background));
        }
        if let Some(task) = state.retry_queue.pop_front() {
            return Some((task, QueueType::Retry));
        }
        if let Some(task) = state.delayed_queue.pop_front() {
            return Some((task, QueueType::Delayed));
        }
        
        None
    }

    pub fn get_dead_letter_task(&self) -> Option<ScheduledTask> {
        let mut state = self.state.lock().expect("QueuesState mutex poisoned by a prior panicking holder");
        state.dead_letter_queue.pop_front()
    }

    pub fn queue_len(&self, queue_type: QueueType) -> usize {
        let state = self.state.lock().expect("QueuesState mutex poisoned by a prior panicking holder");
        match queue_type {
            QueueType::Critical => state.critical_queue.len(),
            QueueType::High => state.high_queue.len(),
            QueueType::Normal => state.normal_queue.len(),
            QueueType::Background => state.background_queue.len(),
            QueueType::Retry => state.retry_queue.len(),
            QueueType::Delayed => state.delayed_queue.len(),
            QueueType::DeadLetter => state.dead_letter_queue.len(),
        }
    }
}
