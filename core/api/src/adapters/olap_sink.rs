use async_trait::async_trait;
use clickhouse::Client as ClickhouseClient;
use senti_core::ports::audit_sink::{AuditSink, OlapEvent};
use senti_core::self_model::provenance_trace::ProvenanceTrace;
use senti_core::error::AuditError;
use serde::Serialize;

#[derive(Debug, Serialize, clickhouse::Row)]
pub struct ClickhouseEvent {
    event_id:         String,
    timestamp:        u64,     // epoch ms
    request_id:       String,
    user_hash:        String,
    tenant_id:        String,
    mode:             String,
    request_class:    String,
    intent:           String,
    domains:          Vec<String>,
    language:         String,
    fee_triggered:    u8,
    fee_formula:      String,
    fee_rate_version: u32,
    swarm_triggered:  u8,
    approval_needed:  u8,
    latency_ms:       u32,
    llm_latency_ms:   u32,
    safety_event:     String,
    truth_overrides:  u8,
    ml_failures:      u8,
    feedback:         i8,
    policy_version:   u32,
    system_version:   String,
    environment:      String,
}

pub struct ClickhouseAuditSink {
    client:      ClickhouseClient,
    environment: String,
}

impl ClickhouseAuditSink {
    pub fn new(url: &str, env: &str) -> Self {
        let client = ClickhouseClient::default()
            .with_url(url)
            .with_database("senti_olap");

        Self { client, environment: env.to_string() }
    }
}

#[async_trait]
impl AuditSink for ClickhouseAuditSink {
    async fn record_trace(&self, _trace: &ProvenanceTrace)
        -> Result<(), AuditError>
    {
        // Trace still goes to Postgres (Phase 3 implementation)
        // ClickHouse gets summary events only
        Ok(())
    }

    async fn record_event(&self, event: &OlapEvent)
        -> Result<(), AuditError>
    {
        let ch_event = ClickhouseEvent {
            event_id:         event.event_id.to_string(),
            timestamp:        event.timestamp.timestamp_millis() as u64,
            request_id:       event.request_id.to_string(),
            user_hash:        event.user_hash.clone(),
            tenant_id:        event.tenant_id.clone(),
            mode:             event.mode.clone(),
            request_class:    event.request_class.clone(),
            intent:           event.intent.clone(),
            domains:          event.domains.clone(),
            language:         event.language.clone(),
            fee_triggered:    event.fee_triggered as u8,
            fee_formula:      event.fee_formula.clone().unwrap_or_default(),
            fee_rate_version: event.fee_rate_version,
            swarm_triggered:  event.swarm_triggered as u8,
            approval_needed:  event.approval_needed as u8,
            latency_ms:       event.latency_ms,
            llm_latency_ms:   event.llm_latency_ms.unwrap_or(0),
            safety_event:     event.safety_event.clone().unwrap_or_default(),
            truth_overrides:  event.truth_overrides,
            ml_failures:      event.ml_validation_failures,
            feedback:         event.feedback.unwrap_or(0),
            policy_version:   event.policy_version,
            system_version:   event.system_version.clone(),
            environment:      self.environment.clone(),
        };

        let mut insert = self.client.insert("events")
            .map_err(|e| AuditError::WriteFailed(e.to_string()))?;

        insert.write(&ch_event).await
            .map_err(|e| AuditError::WriteFailed(e.to_string()))?;

        insert.end().await
            .map_err(|e| AuditError::WriteFailed(e.to_string()))?;

        Ok(())
    }
}
