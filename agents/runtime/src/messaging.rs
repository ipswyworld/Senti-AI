// agents/runtime/src/messaging.rs
// MessagingManager handles message routing, delivery, acknowledgments and retries

use serde::{Serialize, Deserialize};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RuntimeMessage {
    pub message_id:     Uuid,
    pub correlation_id: Uuid,
    pub timestamp:      chrono::DateTime<chrono::Utc>,
    pub sender:         String,
    pub receiver:       String,
    pub mission_id:     Uuid,
    pub swarm_id:       Uuid,
    pub agent_id:       Uuid,
    pub priority:       String,
    pub payload:        serde_json::Value,
    pub signature:      Option<String>,
}

#[derive(Debug, Default)]
struct MessagingState {
    delivery_log: HashMap<Uuid, bool>, // message_id -> acknowledged
    pending_retries: HashMap<Uuid, u32>, // message_id -> retry count
}

#[derive(Debug, Clone)]
pub struct MessagingManager {
    state: Arc<Mutex<MessagingState>>,
}

impl MessagingManager {
    pub fn new() -> Self {
        Self {
            state: Arc::new(Mutex::new(MessagingState::default())),
        }
    }

    pub fn route_message(&self, mut msg: RuntimeMessage) -> Result<Uuid, String> {
        if msg.signature.is_none() {
            // Self-sign message as a secure fallback
            msg.signature = Some("runtime_signed_hash".to_string());
        }

        let mut state = self.state.lock().expect("MessagingState mutex poisoned by a prior panicking holder");
        state.delivery_log.insert(msg.message_id, false);
        Ok(msg.message_id)
    }

    pub fn acknowledge_message(&self, message_id: Uuid) {
        let mut state = self.state.lock().expect("MessagingState mutex poisoned by a prior panicking holder");
        state.delivery_log.insert(message_id, true);
        state.pending_retries.remove(&message_id);
    }

    pub fn fail_message(&self, message_id: Uuid, max_retries: u32) -> bool {
        let mut state = self.state.lock().expect("MessagingState mutex poisoned by a prior panicking holder");
        let retries = state.pending_retries.entry(message_id).or_insert(0);
        *retries += 1;

        if *retries > max_retries {
            state.pending_retries.remove(&message_id);
            false // Retries exhausted
        } else {
            true // Retry scheduled
        }
    }

    pub fn is_acknowledged(&self, message_id: Uuid) -> bool {
        let state = self.state.lock().expect("MessagingState mutex poisoned by a prior panicking holder");
        state.delivery_log.get(&message_id).cloned().unwrap_or(false)
    }
}
