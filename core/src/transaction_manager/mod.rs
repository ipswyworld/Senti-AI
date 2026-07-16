// core/src/transaction_manager/mod.rs
//
// Track 2 Wave 1.6: saga-style multi-step transaction coordination with
// compensation (rollback) — the second of the four `workflows/CHARTER.md`
// prerequisites for the Automation & Workflow Engine.
//
// This is pure state-tracking, not an execution engine: it decides *what
// should happen next* (run step N, or start compensating from step N-1
// backwards) but the actual side-effecting work (calling a tool, posting
// to the GL, sending a notification) stays with the caller — consistent
// with `core` being pure logic and `core/api`/the tool executor owning
// I/O. A caller drives this in a loop: ask `next_action()`, do the work
// with whatever async executor it has, then report back via
// `record_success`/`record_failure`.

use serde::{Deserialize, Serialize};
use crate::error::CoreError;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SagaStep {
    pub name:        String,
    /// Opaque to this engine — typically a tool name (e.g.
    /// "payments.mpesa_stk_push") or workflow-specific handler key the
    /// caller knows how to dispatch.
    pub action:      String,
    /// If set, this action's inverse is invoked during compensation
    /// (e.g. "payments.mpesa_reverse" for "payments.mpesa_stk_push").
    /// Steps with no compensation are treated as already-safe-to-leave
    /// (e.g. a read-only lookup step) — compensation simply skips them.
    pub compensation: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum SagaStatus {
    Running,
    Completed,
    Compensating,
    Failed,
    /// A compensation action itself failed — the worst case: partial
    /// side effects exist and couldn't be automatically undone. This
    /// needs a human (surfaced the same way Track 1's compliance case
    /// management surfaces things needing investigation), not a silent
    /// retry loop.
    CompensationFailed,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum NextAction {
    /// Run this step's `action` next.
    RunStep { index: usize, step: SagaStep },
    /// Compensate this step's `compensation` (already-completed step,
    /// running in reverse order during rollback).
    CompensateStep { index: usize, step: SagaStep },
    /// Nothing left to do — check `status` for the terminal outcome.
    Done,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SagaExecution {
    pub saga_id:         uuid::Uuid,
    pub steps:           Vec<SagaStep>,
    pub completed_steps: Vec<usize>,
    pub compensated_steps: Vec<usize>,
    pub status:          SagaStatus,
    pub failure_reason:  Option<String>,
}

impl SagaExecution {
    pub fn new(steps: Vec<SagaStep>) -> Self {
        Self {
            saga_id: uuid::Uuid::new_v4(),
            steps,
            completed_steps: Vec::new(),
            compensated_steps: Vec::new(),
            status: SagaStatus::Running,
            failure_reason: None,
        }
    }

    /// What should happen next, given current state.
    pub fn next_action(&self) -> NextAction {
        match self.status {
            SagaStatus::Running => {
                let next_index = self.completed_steps.len();
                match self.steps.get(next_index) {
                    Some(step) => NextAction::RunStep { index: next_index, step: step.clone() },
                    None => NextAction::Done, // all steps completed — caller should call finish()
                }
            }
            SagaStatus::Compensating => {
                // Compensate the most recently completed step that hasn't
                // been compensated yet, walking backwards.
                let next = self.completed_steps.iter().rev()
                    .find(|idx| !self.compensated_steps.contains(idx));
                match next {
                    Some(&idx) => NextAction::CompensateStep { index: idx, step: self.steps[idx].clone() },
                    None => NextAction::Done, // fully compensated
                }
            }
            SagaStatus::Completed | SagaStatus::Failed | SagaStatus::CompensationFailed => NextAction::Done,
        }
    }

    /// Call once every step has completed successfully.
    pub fn finish_if_done(&mut self) {
        if self.status == SagaStatus::Running && self.completed_steps.len() == self.steps.len() {
            self.status = SagaStatus::Completed;
        }
    }

    pub fn record_step_success(&mut self, index: usize) -> Result<(), CoreError> {
        if index >= self.steps.len() {
            return Err(CoreError::ValidationError {
                field: "index".to_string(),
                reason: format!("step index {} out of range (saga has {} steps)", index, self.steps.len()),
            });
        }
        if !self.completed_steps.contains(&index) {
            self.completed_steps.push(index);
        }
        self.finish_if_done();
        Ok(())
    }

    /// A step failed — begin compensating everything already completed,
    /// in reverse order. This is the trigger point: nothing rolls back
    /// automatically just because one step errored, the caller must
    /// explicitly report the failure so it's an auditable decision, not
    /// implicit engine behavior.
    pub fn record_step_failure(&mut self, index: usize, reason: String) {
        self.failure_reason = Some(reason);
        if self.completed_steps.is_empty() {
            // Nothing to compensate — first step failed.
            self.status = SagaStatus::Failed;
        } else {
            self.status = SagaStatus::Compensating;
        }
        let _ = index; // recorded via failure_reason; index kept for future per-step diagnostics
    }

    pub fn record_compensation_success(&mut self, index: usize) {
        if !self.compensated_steps.contains(&index) {
            self.compensated_steps.push(index);
        }
        if self.status == SagaStatus::Compensating
            && self.compensated_steps.len() == self.completed_steps.len()
        {
            self.status = SagaStatus::Failed; // fully rolled back, but the saga overall still failed
        }
    }

    /// A compensation itself failed — the worst-case outcome. Stops
    /// automatic rollback entirely; this needs human intervention.
    pub fn record_compensation_failure(&mut self, index: usize, reason: String) {
        self.failure_reason = Some(format!("compensation for step {} failed: {}", index, reason));
        self.status = SagaStatus::CompensationFailed;
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    // Test code - .unwrap() on a known-good fixture is standard and acceptable here.
    use super::*;

    fn sample_steps() -> Vec<SagaStep> {
        vec![
            SagaStep { name: "reserve_inventory".into(), action: "inventory.reserve".into(), compensation: Some("inventory.release".into()) },
            SagaStep { name: "charge_payment".into(), action: "payments.mpesa_stk_push".into(), compensation: Some("payments.mpesa_reverse".into()) },
            SagaStep { name: "send_receipt".into(), action: "notifications.send".into(), compensation: None },
        ]
    }

    #[test]
    fn happy_path_completes() {
        let mut saga = SagaExecution::new(sample_steps());
        for i in 0..3 {
            match saga.next_action() {
                NextAction::RunStep { index, .. } => {
                    assert_eq!(index, i);
                    saga.record_step_success(index).unwrap();
                }
                other => panic!("expected RunStep, got {:?}", other),
            }
        }
        assert_eq!(saga.status, SagaStatus::Completed);
        assert!(matches!(saga.next_action(), NextAction::Done));
    }

    #[test]
    fn failure_triggers_reverse_order_compensation() {
        let mut saga = SagaExecution::new(sample_steps());
        // Steps 0 and 1 succeed, step 2 fails.
        saga.record_step_success(0).unwrap();
        saga.record_step_success(1).unwrap();
        saga.record_step_failure(2, "notification service down".to_string());

        assert_eq!(saga.status, SagaStatus::Compensating);

        // Compensation runs in reverse order: step 1 first (has a
        // compensation), then step 0.
        match saga.next_action() {
            NextAction::CompensateStep { index, .. } => assert_eq!(index, 1),
            other => panic!("expected CompensateStep(1), got {:?}", other),
        }
        saga.record_compensation_success(1);

        match saga.next_action() {
            NextAction::CompensateStep { index, .. } => assert_eq!(index, 0),
            other => panic!("expected CompensateStep(0), got {:?}", other),
        }
        saga.record_compensation_success(0);

        assert_eq!(saga.status, SagaStatus::Failed);
        assert!(matches!(saga.next_action(), NextAction::Done));
    }

    #[test]
    fn compensation_failure_is_terminal_and_flagged() {
        let mut saga = SagaExecution::new(sample_steps());
        saga.record_step_success(0).unwrap();
        saga.record_step_failure(1, "payment gateway timeout".to_string());
        saga.record_compensation_failure(0, "inventory service unreachable".to_string());

        assert_eq!(saga.status, SagaStatus::CompensationFailed);
        assert!(saga.failure_reason.unwrap().contains("inventory service unreachable"));
    }
}
