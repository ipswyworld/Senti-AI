// core/src/state_machine/mod.rs
//
// Track 2 Wave 1.6: generic, dynamically-defined finite state machine.
//
// Named as a prerequisite in workflows/CHARTER.md for the Automation &
// Workflow Engine ("invoice -> OCR -> approval -> post -> pay -> notify ->
// archive"), and reusable wherever anything else in the codebase needs a
// named-state lifecycle: agent execution status, compliance case status
// (compliance_cases.status: open/investigating/escalated/closed — Track 1),
// customer_onboarding.status, digital worker task status, etc.
//
// Deliberately string-keyed rather than a Rust enum: workflow definitions
// here are meant to be authored/configured (eventually DB-backed, one row
// per named workflow type) rather than compiled in, so the state set has
// to be a runtime value, not a fixed type. This mirrors how `fee::types`
// enums are fixed at compile time for FEE calculators (a genuinely fixed,
// small set) while this needs to support arbitrary new workflow
// definitions without a Rust recompile.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use crate::error::CoreError;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct Transition {
    pub from:  String,
    pub event: String,
    pub to:    String,
    /// Named guard condition, evaluated by the caller (this engine has no
    /// business-rule evaluation of its own — it just tracks whether a
    /// transition is *structurally* legal, not whether e.g. "invoice
    /// amount is under the auto-approval threshold" holds). A caller
    /// checks the guard itself before calling `apply_event`, or passes
    /// pre-checked guard results in via `apply_event_if`.
    pub guard: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StateMachineDefinition {
    pub name:          String,
    pub states:        Vec<String>,
    pub initial_state: String,
    pub terminal_states: Vec<String>,
    pub transitions:   Vec<Transition>,
}

impl StateMachineDefinition {
    pub fn validate(&self) -> Result<(), CoreError> {
        if !self.states.contains(&self.initial_state) {
            return Err(CoreError::ValidationError {
                field: "initial_state".to_string(),
                reason: format!("'{}' is not in the declared states list", self.initial_state),
            });
        }
        for t in &self.transitions {
            if !self.states.contains(&t.from) {
                return Err(CoreError::ValidationError {
                    field: "transitions".to_string(),
                    reason: format!("transition references undeclared state '{}'", t.from),
                });
            }
            if !self.states.contains(&t.to) {
                return Err(CoreError::ValidationError {
                    field: "transitions".to_string(),
                    reason: format!("transition references undeclared state '{}'", t.to),
                });
            }
        }
        Ok(())
    }

    fn find_transition(&self, from: &str, event: &str) -> Option<&Transition> {
        self.transitions.iter().find(|t| t.from == from && t.event == event)
    }

    pub fn is_terminal(&self, state: &str) -> bool {
        self.terminal_states.iter().any(|s| s == state)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TransitionRecord {
    pub from:        String,
    pub event:       String,
    pub to:          String,
    pub occurred_at: chrono::DateTime<chrono::Utc>,
    pub actor:       Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StateMachineInstance {
    pub definition_name: String,
    pub current_state:   String,
    pub history:         Vec<TransitionRecord>,
    /// Free-form data carried alongside the instance (e.g. an invoice_id,
    /// the amount being approved) — this engine doesn't interpret it,
    /// just carries it so a caller doesn't need a separate lookup.
    pub context:         HashMap<String, serde_json::Value>,
}

impl StateMachineInstance {
    pub fn new(definition: &StateMachineDefinition) -> Result<Self, CoreError> {
        definition.validate()?;
        Ok(Self {
            definition_name: definition.name.clone(),
            current_state:   definition.initial_state.clone(),
            history:         Vec::new(),
            context:         HashMap::new(),
        })
    }

    pub fn can_apply(&self, definition: &StateMachineDefinition, event: &str) -> bool {
        definition.find_transition(&self.current_state, event).is_some()
    }

    pub fn is_terminal(&self, definition: &StateMachineDefinition) -> bool {
        definition.is_terminal(&self.current_state)
    }

    /// Apply an event, moving to the transition's target state if one is
    /// declared for (current_state, event). `actor` is recorded in the
    /// history for audit purposes (who/what triggered this transition —
    /// a user_hash, a system job name, etc.), not used in transition logic.
    pub fn apply_event(
        &mut self,
        definition: &StateMachineDefinition,
        event: &str,
        actor: Option<&str>,
        now: chrono::DateTime<chrono::Utc>,
    ) -> Result<&str, CoreError> {
        if self.is_terminal(definition) {
            return Err(CoreError::ValidationError {
                field: "event".to_string(),
                reason: format!("state machine '{}' is already in terminal state '{}'", definition.name, self.current_state),
            });
        }

        let transition = definition.find_transition(&self.current_state, event)
            .ok_or_else(|| CoreError::ValidationError {
                field: "event".to_string(),
                reason: format!("no transition from '{}' on event '{}'", self.current_state, event),
            })?;

        self.history.push(TransitionRecord {
            from:        self.current_state.clone(),
            event:       event.to_string(),
            to:          transition.to.clone(),
            occurred_at: now,
            actor:       actor.map(|s| s.to_string()),
        });
        self.current_state = transition.to.clone();
        Ok(&self.current_state)
    }

    /// Every event name the current state has at least one transition for
    /// — useful for a UI/API to show "what can happen next" without
    /// hardcoding it per workflow.
    pub fn available_events(&self, definition: &StateMachineDefinition) -> Vec<String> {
        definition.transitions.iter()
            .filter(|t| t.from == self.current_state)
            .map(|t| t.event.clone())
            .collect()
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    // Test code - .unwrap() on a known-good fixture is standard and acceptable here.
    use super::*;

    fn invoice_workflow() -> StateMachineDefinition {
        StateMachineDefinition {
            name: "invoice_processing".to_string(),
            states: vec![
                "uploaded", "ocr_extracting", "pending_approval",
                "approved", "rejected", "posted", "paid", "notified", "archived",
            ].into_iter().map(String::from).collect(),
            initial_state: "uploaded".to_string(),
            terminal_states: vec!["rejected".to_string(), "archived".to_string()],
            transitions: vec![
                Transition { from: "uploaded".into(), event: "ocr_complete".into(), to: "pending_approval".into(), guard: None },
                Transition { from: "pending_approval".into(), event: "approve".into(), to: "approved".into(), guard: Some("under_approval_threshold".into()) },
                Transition { from: "pending_approval".into(), event: "reject".into(), to: "rejected".into(), guard: None },
                Transition { from: "approved".into(), event: "post_to_gl".into(), to: "posted".into(), guard: None },
                Transition { from: "posted".into(), event: "pay".into(), to: "paid".into(), guard: None },
                Transition { from: "paid".into(), event: "notify".into(), to: "notified".into(), guard: None },
                Transition { from: "notified".into(), event: "archive".into(), to: "archived".into(), guard: None },
            ],
        }
    }

    #[test]
    fn walks_the_full_happy_path() {
        let def = invoice_workflow();
        let mut instance = StateMachineInstance::new(&def).expect("valid definition");
        let now = chrono::Utc::now();

        for event in ["ocr_complete", "approve", "post_to_gl", "pay", "notify", "archive"] {
            instance.apply_event(&def, event, Some("test_actor"), now).expect("valid transition");
        }

        assert_eq!(instance.current_state, "archived");
        assert!(instance.is_terminal(&def));
        assert_eq!(instance.history.len(), 6);
    }

    #[test]
    fn rejects_illegal_transitions() {
        let def = invoice_workflow();
        let mut instance = StateMachineInstance::new(&def).expect("valid definition");
        let now = chrono::Utc::now();

        // Can't approve before OCR completes
        let result = instance.apply_event(&def, "approve", None, now);
        assert!(result.is_err());
        assert_eq!(instance.current_state, "uploaded");
    }

    #[test]
    fn terminal_state_blocks_further_events() {
        let def = invoice_workflow();
        let mut instance = StateMachineInstance::new(&def).expect("valid definition");
        let now = chrono::Utc::now();
        instance.apply_event(&def, "ocr_complete", None, now).unwrap();
        instance.apply_event(&def, "reject", None, now).unwrap();

        assert!(instance.is_terminal(&def));
        let result = instance.apply_event(&def, "approve", None, now);
        assert!(result.is_err());
    }
}
