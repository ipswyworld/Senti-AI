// core/src/command_processor/mod.rs
//
// Track 2 Wave 1.6: command-pattern queue — the third `workflows/
// CHARTER.md` prerequisite. Encapsulates a requested action as a durable,
// inspectable object (who asked for it, what it is, has it run yet) rather
// than executing things inline and losing the request the moment it's
// handled. Shared plumbing for the Automation & Workflow Engine now, and
// the Semantic Command System later (Track 2 Backend #28 — "Pay salaries,"
// "Close books" — is exactly "turn a natural-language request into one of
// these Commands and enqueue it").

use serde::{Deserialize, Serialize};
use std::collections::VecDeque;
use crate::error::CoreError;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum CommandStatus {
    Pending,
    Executing,
    Completed,
    Failed,
    /// Explicitly undone after having completed — distinct from a
    /// `SagaExecution` compensation (that's for multi-step transactions
    /// failing partway through); this is a single already-succeeded
    /// command being deliberately reversed later (e.g. "undo my last
    /// journal entry").
    Undone,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Command {
    pub command_id:   uuid::Uuid,
    pub command_type: String,
    pub payload:      serde_json::Value,
    pub issued_by:     String,
    pub tenant_id:     Option<String>,
    pub status:        CommandStatus,
    pub result:        Option<serde_json::Value>,
    pub error:         Option<String>,
    pub issued_at:     chrono::DateTime<chrono::Utc>,
    pub completed_at:  Option<chrono::DateTime<chrono::Utc>>,
}

impl Command {
    pub fn new(command_type: &str, payload: serde_json::Value, issued_by: &str, tenant_id: Option<&str>, now: chrono::DateTime<chrono::Utc>) -> Self {
        Self {
            command_id: uuid::Uuid::new_v4(),
            command_type: command_type.to_string(),
            payload,
            issued_by: issued_by.to_string(),
            tenant_id: tenant_id.map(|s| s.to_string()),
            status: CommandStatus::Pending,
            result: None,
            error: None,
            issued_at: now,
            completed_at: None,
        }
    }
}

/// In-memory FIFO command queue. A real deployment backs this with a
/// table (mirroring `scheduled_jobs`'s pattern) for durability across
/// process restarts — this struct is the queueing/status-transition
/// *logic*, independent of where the commands are actually persisted.
#[derive(Debug, Default)]
pub struct CommandQueue {
    pending: VecDeque<Command>,
    in_flight: Vec<Command>,
    history: Vec<Command>,
}

impl CommandQueue {
    pub fn new() -> Self {
        Self { pending: VecDeque::new(), in_flight: Vec::new(), history: Vec::new() }
    }

    pub fn enqueue(&mut self, command: Command) -> uuid::Uuid {
        let id = command.command_id;
        self.pending.push_back(command);
        id
    }

    /// Pull the next pending command and mark it executing. Returns
    /// `None` if the queue is empty.
    pub fn dequeue(&mut self) -> Option<Command> {
        let mut command = self.pending.pop_front()?;
        command.status = CommandStatus::Executing;
        self.in_flight.push(command.clone());
        Some(command)
    }

    pub fn mark_completed(&mut self, id: uuid::Uuid, result: serde_json::Value, now: chrono::DateTime<chrono::Utc>) -> Result<(), CoreError> {
        self.resolve(id, |c| {
            c.status = CommandStatus::Completed;
            c.result = Some(result);
            c.completed_at = Some(now);
        })
    }

    pub fn mark_failed(&mut self, id: uuid::Uuid, error: String, now: chrono::DateTime<chrono::Utc>) -> Result<(), CoreError> {
        self.resolve(id, |c| {
            c.status = CommandStatus::Failed;
            c.error = Some(error);
            c.completed_at = Some(now);
        })
    }

    pub fn mark_undone(&mut self, id: uuid::Uuid) -> Result<(), CoreError> {
        // Undoing looks at history (already-completed commands), not
        // in_flight — you can't undo something still executing.
        if let Some(c) = self.history.iter_mut().find(|c| c.command_id == id) {
            if c.status != CommandStatus::Completed {
                return Err(CoreError::ValidationError {
                    field: "status".to_string(),
                    reason: format!("command {} is '{:?}', only Completed commands can be undone", id, c.status),
                });
            }
            c.status = CommandStatus::Undone;
            return Ok(());
        }
        Err(CoreError::ValidationError {
            field: "command_id".to_string(),
            reason: format!("command {} not found in history", id),
        })
    }

    fn resolve(&mut self, id: uuid::Uuid, apply: impl FnOnce(&mut Command)) -> Result<(), CoreError> {
        let pos = self.in_flight.iter().position(|c| c.command_id == id)
            .ok_or_else(|| CoreError::ValidationError {
                field: "command_id".to_string(),
                reason: format!("command {} is not in-flight (already resolved, or never dequeued)", id),
            })?;
        let mut command = self.in_flight.remove(pos);
        apply(&mut command);
        self.history.push(command);
        Ok(())
    }

    pub fn pending_count(&self) -> usize { self.pending.len() }
    pub fn in_flight_count(&self) -> usize { self.in_flight.len() }
    pub fn history(&self) -> &[Command] { &self.history }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    // Test code - .unwrap() on a known-good fixture is standard and acceptable here.
    use super::*;

    #[test]
    fn enqueue_dequeue_complete_lifecycle() {
        let mut queue = CommandQueue::new();
        let now = chrono::Utc::now();
        let cmd = Command::new("gl.post_journal", serde_json::json!({"amount": 1000}), "accountant_1", Some("tenant_a"), now);
        let id = queue.enqueue(cmd);

        assert_eq!(queue.pending_count(), 1);
        let dequeued = queue.dequeue().expect("should dequeue");
        assert_eq!(dequeued.command_id, id);
        assert_eq!(dequeued.status, CommandStatus::Executing);
        assert_eq!(queue.pending_count(), 0);
        assert_eq!(queue.in_flight_count(), 1);

        queue.mark_completed(id, serde_json::json!({"journal_id": "j1"}), now).unwrap();
        assert_eq!(queue.in_flight_count(), 0);
        assert_eq!(queue.history().len(), 1);
        assert_eq!(queue.history()[0].status, CommandStatus::Completed);
    }

    #[test]
    fn undo_requires_completed_status() {
        let mut queue = CommandQueue::new();
        let now = chrono::Utc::now();
        let cmd = Command::new("gl.post_journal", serde_json::json!({}), "accountant_1", None, now);
        let id = queue.enqueue(cmd);
        queue.dequeue();
        queue.mark_failed(id, "insufficient funds".to_string(), now).unwrap();

        let result = queue.mark_undone(id);
        assert!(result.is_err());
    }
}
