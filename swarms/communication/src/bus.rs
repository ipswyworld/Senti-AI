// swarms/communication/src/bus.rs
// Low-latency async message broker using Tokio broadcast channels

use crate::message::Message;
use tokio::sync::broadcast;
use std::sync::{Arc, Mutex};
use std::collections::HashMap;

#[derive(Debug, Clone)]
pub struct MessageBus {
    sender: broadcast::Sender<Message>,
    history: Arc<Mutex<HashMap<String, Vec<Message>>>>, // receiver_id -> messages
}

impl MessageBus {
    pub fn new(capacity: usize) -> Self {
        let (sender, _) = broadcast::channel(capacity);
        Self {
            sender,
            history: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    pub fn publish(&self, message: Message) -> Result<usize, broadcast::error::SendError<Message>> {
        // Record in receiver history for audit
        {
            let mut history = self.history.lock().expect("history mutex poisoned by a panicking holder; no panics occur while holding this lock");
            history.entry(message.recipient.clone())
                .or_default()
                .push(message.clone());
        }
        self.sender.send(message)
    }

    pub fn subscribe(&self) -> broadcast::Receiver<Message> {
        self.sender.subscribe()
    }

    pub fn get_received_messages(&self, receiver_id: &str) -> Vec<Message> {
        let history = self.history.lock().expect("history mutex poisoned by a panicking holder; no panics occur while holding this lock");
        history.get(receiver_id).cloned().unwrap_or_default()
    }
}
