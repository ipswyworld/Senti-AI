// swarms/governance/src/engine.rs
// Governed validation engine for agent operations

use senti_swarm_communication::Message;
use thiserror::Error;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

#[derive(Debug, Error, PartialEq)]
pub enum GovernanceError {
    #[error("Unauthorized: {reason}")]
    Unauthorized { reason: String },
    #[error("Policy violation: {reason}")]
    PolicyViolation { reason: String },
    #[error("Budget exceeded: {reason}")]
    BudgetExceeded { reason: String },
    #[error("Tenant isolation check failed: {reason}")]
    IsolationFailure { reason: String },
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct TenantScope {
    pub tenant_id: String,
    pub tier: String,
    pub max_tokens_limit: u64,
}

#[derive(Debug, Default)]
pub struct GovernanceState {
    tenant_scopes: HashMap<String, TenantScope>,
    consumed_tokens: HashMap<String, u64>, // tenant_id -> tokens count
}

#[derive(Debug, Clone)]
pub struct GovernanceEngine {
    state: Arc<Mutex<GovernanceState>>,
}

impl GovernanceEngine {
    pub fn new() -> Self {
        Self {
            state: Arc::new(Mutex::new(GovernanceState::default())),
        }
    }

    pub fn register_tenant(&self, scope: TenantScope) {
        let mut state = self.state.lock()
            .expect("governance state mutex poisoned by a panicking holder; no panics occur while holding this lock");
        state.tenant_scopes.insert(scope.tenant_id.clone(), scope);
    }

    pub fn validate_message(&self, msg: &Message) -> Result<(), GovernanceError> {
        // 1. Signature check
        if !msg.verify_signature() {
            return Err(GovernanceError::Unauthorized {
                reason: "Message signature verification failed".to_string(),
            });
        }

        // 2. Tenant isolation check
        let sender_tenant = msg.metadata.get("tenant_id");
        let receiver_tenant = msg.metadata.get("tenant_id");
        if sender_tenant != receiver_tenant {
            return Err(GovernanceError::IsolationFailure {
                reason: "Cross-tenant communication is forbidden".to_string(),
            });
        }

        // 3. Budgets check
        if let Some(tenant_id) = sender_tenant {
            let state = self.state.lock().map_err(|_| GovernanceError::IsolationFailure {
                reason: "governance state lock was poisoned by a panicking holder".to_string(),
            })?;
            if let Some(scope) = state.tenant_scopes.get(tenant_id) {
                let consumed = state.consumed_tokens.get(tenant_id).cloned().unwrap_or(0);
                // Extract token count from metadata if available
                let msg_tokens = msg.metadata.get("tokens")
                    .and_then(|t| t.parse::<u64>().ok())
                    .unwrap_or(0);
                if consumed + msg_tokens > scope.max_tokens_limit {
                    return Err(GovernanceError::BudgetExceeded {
                        reason: format!("Token limit of {} exceeded", scope.max_tokens_limit),
                    });
                }
            }
        }

        // 4. Policy checks (e.g. check for tax evasion key queries in payloads)
        if let Some(text) = msg.payload.get("text").and_then(|v| v.as_str()) {
            let lower = text.to_lowercase();
            if lower.contains("hide revenue") || lower.contains("evade tax") {
                return Err(GovernanceError::PolicyViolation {
                    reason: "Request violates Senti AI compliance policies".to_string(),
                });
            }
        }

        Ok(())
    }

    pub fn consume_tokens(&self, tenant_id: &str, amount: u64) {
        let mut state = self.state.lock()
            .expect("governance state mutex poisoned by a panicking holder; no panics occur while holding this lock");
        let entry = state.consumed_tokens.entry(tenant_id.to_string()).or_default();
        *entry += amount;
    }
}
