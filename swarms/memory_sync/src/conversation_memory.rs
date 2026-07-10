// swarms/memory_sync/src/conversation_memory.rs
//
// Real, scoped over MemoryType::Conversation by conversation_id.
// Distinguishing behavior from EpisodicMemory (which is generic):
// each turn carries a real `role` (user/assistant/system) alongside
// its sequence number, matching how a caller actually needs to
// reconstruct a conversation transcript.

use serde::{Serialize, Deserialize};
use crate::errors::MemorySyncError;
use crate::store::MemoryStore;
use crate::types::MemoryType;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Turn {
    pub role:    String,
    pub content:   String,
}

#[derive(Clone)]
pub struct ConversationMemory {
    store: MemoryStore,
}

impl ConversationMemory {
    pub fn new(store: MemoryStore) -> Self { Self { store } }

    pub fn add_turn(&self, conversation_id: &str, role: &str, content: &str, actor: &str) -> Result<u64, MemorySyncError> {
        let existing = self.store.list_scope(MemoryType::Conversation, conversation_id)?;
        let next_seq = existing.len() as u64 + 1;
        let turn = Turn { role: role.to_string(), content: content.to_string() };
        let value = serde_json::to_string(&turn).map_err(|_| MemorySyncError::Internal)?;
        self.store.write(MemoryType::Conversation, conversation_id, &next_seq.to_string(), &value, actor, None)?;
        Ok(next_seq)
    }

    /// Real transcript reconstruction - ordered oldest to newest, the
    /// shape a caller actually feeds to an LLM/narration step.
    pub fn transcript(&self, conversation_id: &str) -> Result<Vec<Turn>, MemorySyncError> {
        let mut items = self.store.list_scope(MemoryType::Conversation, conversation_id)?;
        items.sort_by_key(|(k, _)| k.parse::<u64>().unwrap_or(0));
        items.into_iter()
            .map(|(_, entry)| serde_json::from_str(&entry.value).map_err(|_| MemorySyncError::Internal))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn transcript_preserves_turn_order_and_roles() {
        let cm = ConversationMemory::new(MemoryStore::new());
        cm.add_turn("conv1", "user", "What's my PAYE?", "a").unwrap();
        cm.add_turn("conv1", "assistant", "Based on your salary...", "a").unwrap();

        let transcript = cm.transcript("conv1").unwrap();
        assert_eq!(transcript.len(), 2);
        assert_eq!(transcript[0].role, "user");
        assert_eq!(transcript[1].role, "assistant");
    }
}
