use std::sync::Mutex;
use chrono::Utc;
use once_cell::sync::Lazy;
use serde_json::Value;

#[derive(Debug, Clone, serde::Serialize)]
pub struct AuditLog {
    pub formula_id: String,
    pub version: String,
    pub input_redacted: Value,
    pub output: Value,
    pub timestamp: String,
}

static AUDIT_LOGS: Lazy<Mutex<Vec<AuditLog>>> = Lazy::new(|| Mutex::new(Vec::new()));

pub fn log_execution(formula_id: &str, version: &str, input: &Value, output: &Value) {
    let mut input_redacted = input.clone();
    if let Value::Object(ref mut map) = input_redacted {
        for key in ["password", "pin", "api_key", "secret"] {
            if map.contains_key(key) {
                map.insert(key.to_string(), Value::String("[REDACTED]".to_string()));
            }
        }
    }

    let log = AuditLog {
        formula_id: formula_id.to_string(),
        version: version.to_string(),
        input_redacted,
        output: output.clone(),
        timestamp: senti_chronos::Chronos.utc_now().to_rfc3339(),
    };

    if let Ok(mut logs) = AUDIT_LOGS.lock() {
        logs.push(log);
    }
}

pub fn get_audit_logs() -> Vec<AuditLog> {
    if let Ok(logs) = AUDIT_LOGS.lock() {
        logs.clone()
    } else {
        Vec::new()
    }
}
