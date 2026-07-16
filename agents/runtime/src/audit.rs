// agents/runtime/src/audit.rs
// AuditManager tracks auditable events and compliance records

use std::sync::{Arc, Mutex};
use uuid::Uuid;
use senti_chronos::Chronos;

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct AuditRecord {
    pub audit_id:   Uuid,
    pub timestamp:  chrono::DateTime<chrono::Utc>,
    pub actor_id:   String,
    pub action:     String,
    pub details:    String,
    pub compliance: bool,
}

#[derive(Debug, Default)]
struct AuditState {
    records: Vec<AuditRecord>,
}

#[derive(Debug, Clone)]
pub struct AuditManager {
    state: Arc<Mutex<AuditState>>,
}

impl AuditManager {
    pub fn new() -> Self {
        Self {
            state: Arc::new(Mutex::new(AuditState::default())),
        }
    }

    pub fn log_event(&self, actor: &str, action: &str, details: &str, compliance: bool) {
        let mut state = self.state.lock().expect("AuditState mutex poisoned by a prior panicking holder");
        state.records.push(AuditRecord {
            audit_id:   Uuid::new_v4(),
            timestamp:  Chronos.utc_now(),
            actor_id:   actor.to_string(),
            action:     action.to_string(),
            details:    details.to_string(),
            compliance,
        });
    }

    pub fn get_history(&self) -> Vec<AuditRecord> {
        let state = self.state.lock().expect("AuditState mutex poisoned by a prior panicking holder");
        state.records.clone()
    }
}
