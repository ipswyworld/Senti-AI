use async_trait::async_trait;
use senti_core::ports::audit_sink::{AuditSink, OlapEvent};
use senti_core::self_model::provenance_trace::ProvenanceTrace;
use senti_core::error::AuditError;
use sqlx::PgPool;

pub struct PostgresAuditSink {
    pub pg: PgPool,
}

#[async_trait]
impl AuditSink for PostgresAuditSink {
    async fn record_trace(&self, trace: &ProvenanceTrace) -> Result<(), AuditError> {
        let metadata = serde_json::to_value(&trace.events).unwrap_or(serde_json::Value::Null);
        
        sqlx::query(
            "INSERT INTO audit_log (request_id, action, source, metadata_json) \
             VALUES ($1, $2, $3, $4)"
        )
        .bind(trace.request_id)
        .bind("process")
        .bind("core_pipeline")
        .bind(metadata)
        .execute(&self.pg)
        .await
        .map_err(|e| AuditError::WriteFailed(e.to_string()))?;

        Ok(())
    }

    async fn record_event(&self, _event: &OlapEvent) -> Result<(), AuditError> {
        Ok(())
    }
}
