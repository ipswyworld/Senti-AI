use dashmap::DashMap;
use once_cell::sync::Lazy;
use tokio::sync::broadcast;
use uuid::Uuid;
use serde::{Deserialize, Serialize};

const CHANNEL_CAPACITY: usize = 32;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WsMessage {
    pub event:      String,
    pub thread_id:  Uuid,
    pub payload:    serde_json::Value,
}

/// Global hub: thread_id → broadcast sender
/// All WebSocket connections for a thread receive messages.
static HUB: Lazy<DashMap<Uuid, broadcast::Sender<WsMessage>>> =
    Lazy::new(DashMap::new);

pub fn subscribe(thread_id: Uuid) -> broadcast::Receiver<WsMessage> {
    HUB.entry(thread_id)
        .or_insert_with(|| broadcast::channel(CHANNEL_CAPACITY).0)
        .subscribe()
}

pub fn publish(thread_id: Uuid, msg: WsMessage) {
    if let Some(tx) = HUB.get(&thread_id) {
        // Ignore send errors — receiver may have disconnected
        let _ = tx.send(msg);
    }
}

pub fn remove_thread(thread_id: &Uuid) {
    HUB.remove(thread_id);
}

pub fn active_threads() -> usize {
    HUB.len()
}
