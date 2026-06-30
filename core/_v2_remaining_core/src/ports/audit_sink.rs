use async_trait::async_trait;
use crate::error::AuditError;
use crate::self_model::provenance_trace::ProvenanceTrace;

#[derive(Debug, Clone, serde::Serialize)]
pub struct OlapEvent {
    pub event_id:       uuid::Uuid,
    pub timestamp:      chrono::DateTime<chrono::Utc>,
    pub request_id:     uuid::Uuid,
    pub user_hash:      String,
    pub tenant_id:      String,
    pub mode:           String,
    pub request_class:  String,
    pub intent:         String,
    pub domains:        Vec<String>,
    pub language:       String,
    pub fee_triggered:  bool,
    pub fee_formula:    Option<String>,
    pub fee_rate_version: u32,
    pub swarm_triggered: bool,
    pub approval_needed: bool,
    pub latency_ms:     u32,
    pub llm_latency_ms: Option<u32>,
    pub safety_event:   Option<String>,
    pub truth_overrides: u8,
    pub ml_validation_failures: u8,
    pub feedback:       Option<i8>,
    pub policy_version: u32,
    pub system_version: String,
}

#[async_trait]
pub trait AuditSink: Send + Sync {
    /// Write full provenance trace to Postgres
    async fn record_trace(&self, trace: &ProvenanceTrace)
        -> Result<(), AuditError>;

    /// Write interaction event to ClickHouse (OLAP)
    async fn record_event(&self, event: &OlapEvent)
        -> Result<(), AuditError>;
}
