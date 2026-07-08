// core/src/event_processor/mod.rs
//
// Track 2 Wave 1.6: event routing — the fourth `workflows/CHARTER.md`
// prerequisite. Matches an emitted `Event` against a set of registered
// rules (e.g. "invoice.ocr_completed" -> trigger the "invoice_processing"
// workflow's next transition) and returns which handlers care, without
// this crate needing to know what a "handler" actually does — actual
// dispatch (calling into `core::tools::executor`, publishing to Kafka via
// `core/api`'s `KafkaProducer`, etc.) stays with the caller, matching the
// same pure-logic/no-I/O split used in `transaction_manager` above.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Event {
    pub event_id:    uuid::Uuid,
    pub event_type:  String,
    pub source:      String,
    pub tenant_id:   Option<String>,
    pub payload:     serde_json::Value,
    pub occurred_at: chrono::DateTime<chrono::Utc>,
}

impl Event {
    pub fn new(event_type: &str, source: &str, payload: serde_json::Value, tenant_id: Option<&str>, now: chrono::DateTime<chrono::Utc>) -> Self {
        Self {
            event_id: uuid::Uuid::new_v4(),
            event_type: event_type.to_string(),
            source: source.to_string(),
            tenant_id: tenant_id.map(|s| s.to_string()),
            payload,
            occurred_at: now,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EventRule {
    pub rule_id:            String,
    /// Matches `event_type` exactly, or as a prefix if it ends in `.*`
    /// (e.g. "invoice.*" matches "invoice.uploaded", "invoice.ocr_completed",
    /// ... — the same convention `core::tools::registry`'s dotted tool
    /// names already establish, e.g. "fee.*"/"compliance.*").
    pub event_type_pattern: String,
    pub handler_key:        String,
    pub is_active:          bool,
}

impl EventRule {
    fn matches(&self, event_type: &str) -> bool {
        if !self.is_active {
            return false;
        }
        if let Some(prefix) = self.event_type_pattern.strip_suffix(".*") {
            event_type == prefix || event_type.starts_with(&format!("{}.", prefix))
        } else {
            self.event_type_pattern == event_type
        }
    }
}

#[derive(Debug, Default)]
pub struct EventRouter {
    rules: Vec<EventRule>,
}

impl EventRouter {
    pub fn new() -> Self {
        Self { rules: Vec::new() }
    }

    pub fn add_rule(&mut self, rule: EventRule) {
        self.rules.push(rule);
    }

    pub fn remove_rule(&mut self, rule_id: &str) {
        self.rules.retain(|r| r.rule_id != rule_id);
    }

    /// Every active rule's `handler_key` whose pattern matches this
    /// event's type, in registration order. Multiple rules can match the
    /// same event (e.g. both an audit-logging handler and a workflow
    /// handler subscribe to "payment.completed") — this is deliberately
    /// fan-out, not first-match-wins.
    pub fn matching_handlers(&self, event: &Event) -> Vec<&str> {
        self.rules.iter()
            .filter(|r| r.matches(&event.event_type))
            .map(|r| r.handler_key.as_str())
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exact_and_wildcard_matching() {
        let mut router = EventRouter::new();
        router.add_rule(EventRule { rule_id: "r1".into(), event_type_pattern: "invoice.ocr_completed".into(), handler_key: "invoice_workflow_advance".into(), is_active: true });
        router.add_rule(EventRule { rule_id: "r2".into(), event_type_pattern: "invoice.*".into(), handler_key: "audit_log_all_invoice_events".into(), is_active: true });
        router.add_rule(EventRule { rule_id: "r3".into(), event_type_pattern: "payment.*".into(), handler_key: "audit_log_all_payment_events".into(), is_active: true });

        let now = chrono::Utc::now();
        let event = Event::new("invoice.ocr_completed", "ocr_engine", serde_json::json!({}), Some("tenant_a"), now);

        let handlers = router.matching_handlers(&event);
        assert_eq!(handlers.len(), 2);
        assert!(handlers.contains(&"invoice_workflow_advance"));
        assert!(handlers.contains(&"audit_log_all_invoice_events"));
        assert!(!handlers.contains(&"audit_log_all_payment_events"));
    }

    #[test]
    fn inactive_rules_are_skipped() {
        let mut router = EventRouter::new();
        router.add_rule(EventRule { rule_id: "r1".into(), event_type_pattern: "invoice.*".into(), handler_key: "disabled_handler".into(), is_active: false });

        let now = chrono::Utc::now();
        let event = Event::new("invoice.uploaded", "upload_service", serde_json::json!({}), None, now);
        assert!(router.matching_handlers(&event).is_empty());
    }
}
