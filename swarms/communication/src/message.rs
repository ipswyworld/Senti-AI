// swarms/communication/src/message.rs
// AgentMessage and legacy Message structures definition

use serde::{Serialize, Deserialize};
use serde_json::Value;
use crate::types::{MessageType, Priority};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentMessage {
    pub message_id:   String,
    pub mission_id:   String,
    pub swarm_id:     String,
    pub sender:       String,
    pub receiver:     String,
    pub message_type: MessageType,
    pub priority:     Priority,
    pub payload:      Value,
    pub timestamp:    String,
}

// Legacy Message struct for compatibility
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Message {
    pub sender:    String,
    pub recipient: String,
    pub payload:   Value,
    pub signature: Option<String>,
    pub metadata:  std::collections::HashMap<String, String>,
}

impl Message {
    pub fn new(sender: &str, recipient: &str, payload: Value) -> Self {
        Self {
            sender:    sender.to_string(),
            recipient: recipient.to_string(),
            payload,
            signature: None,
            metadata:  std::collections::HashMap::new(),
        }
    }

    pub fn sign(&mut self, signature: &str) {
        self.signature = Some(signature.to_string());
    }

    pub fn verify_signature(&self) -> bool {
        self.signature.is_some()
    }

    pub fn with_metadata(mut self, key: &str, val: &str) -> Self {
        self.metadata.insert(key.to_string(), val.to_string());
        self
    }
}
