use thiserror::Error;

#[derive(Error, Debug)]
pub enum CoreError {
    #[error("Safety violation: {reason}")]
    SafetyViolation { reason: String },

    #[error("Intent classification failed: {0}")]
    IntentError(String),

    #[error("Permission denied: {0}")]
    PermissionDenied(String),

    #[error("Policy violation: {policy} blocked {action}")]
    PolicyViolation { policy: String, action: String },

    #[error("FEE computation error: {0}")]
    FeeError(String),

    #[error("Memory error: {0}")]
    MemoryError(String),

    #[error("Inference error: {0}")]
    InferenceError(String),

    #[error("Validation error: {field} - {reason}")]
    ValidationError { field: String, reason: String },

    #[error("Capability not found: {0}")]
    CapabilityNotFound(String),

    #[error("Tenant not found: {0}")]
    TenantNotFound(String),

    #[error("Rate version not found: {0}")]
    RateVersionNotFound(u32),

    #[error("Budget exhausted: {resource}")]
    BudgetExhausted { resource: String },

    #[error("Approval required: capability {cap_id} requires approval")]
    ApprovalRequired { cap_id: String },

    #[error("Execution timeout: {0}ms exceeded")]
    Timeout(u64),

    #[error("Internal error: {0}")]
    Internal(String),
}

#[derive(Error, Debug)]
pub enum MemoryError {
    #[error("Write policy denied: source {source_name} cannot write {fact}")]
    WriteDenied { source_name: String, fact: String },

    #[error("Read error: {0}")]
    ReadError(String),

    #[error("Write error: {0}")]
    WriteError(String),

    #[error("Domain not found: {0}")]
    DomainNotFound(String),
}

#[derive(Error, Debug)]
pub enum InferenceError {
    #[error("Worker unavailable: {worker}")]
    WorkerUnavailable { worker: String },

    #[error("Schema validation failed: {field} - {reason}")]
    SchemaValidation { field: String, reason: String },

    #[error("Timeout after {ms}ms")]
    Timeout { ms: u64 },

    #[error("Invalid response: {0}")]
    InvalidResponse(String),
}

#[derive(Error, Debug)]
pub enum AuditError {
    #[error("Audit write failed: {0}")]
    WriteFailed(String),
}
