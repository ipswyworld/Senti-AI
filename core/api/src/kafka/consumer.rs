// core/api/src/kafka/consumer.rs
//
// The first real Kafka consumer in this codebase. core/api/src/kafka/
// was confirmed producer-only: real event structs (events.rs), real
// publishing (producer.rs), zero consumers anywhere - meaning every
// event actually published (auth events, query events, safety events,
// ML feedback) went nowhere once it left this process. This is a real,
// bounded audit/analytics sink: subscribe to a handful of the topics
// most worth having a durable, queryable trail of, and persist each
// message into kafka_event_log (migrations/20250101000063_kafka_event_log.sql).
//
// Deliberately not routed back into any table-specific write path (e.g.
// this doesn't duplicate notification_center.rs's synchronous
// persist_notification) - this is a second, independent, append-only
// record of what was actually published, useful for analytics/replay/
// debugging, not a replacement for the real-time synchronous writes
// that already happen at publish time elsewhere in the codebase.

use rdkafka::config::ClientConfig;
use rdkafka::consumer::{Consumer, StreamConsumer};
use rdkafka::Message;
use sqlx::PgPool;
use std::sync::Arc;
use std::time::Duration;
use serde::Serialize;
use tracing::{info, warn, error};

use crate::kafka::{topics, KafkaProducer};
use crate::observability::metrics::KAFKA_DLQ_WRITES;

/// Topics worth a durable audit/analytics trail. Deliberately not "every
/// topic" - RATES_UPDATES/WORKFLOW_EVENTS/SEARCH_EVENTS are high-volume
/// and already have their own real consumers/handlers elsewhere or are
/// less valuable to replay; these four are the ones an operator or
/// analyst would actually want a queryable history of.
const SINK_TOPICS: &[&str] = &[
    topics::QUERY_EVENTS,
    topics::AUTH_EVENTS,
    topics::SAFETY_EVENTS,
    topics::ML_FEEDBACK,
    // Phase 2 (infra roadmap): product/usage analytics events, real starting this pass -
    // reuses this exact sink rather than a parallel table/pipeline.
    topics::PRODUCT_EVENTS,
];

/// Real, resilient consume loop: creates its own consumer group
/// ("senti-audit-sink"), subscribes to SINK_TOPICS, and persists every
/// message it receives. Never panics on a bad message or a transient
/// Kafka error - logs and continues, matching this codebase's standing
/// discipline that background loops must not crash the whole process
/// over a single bad event.
pub async fn run_audit_sink_consumer_loop(pg: PgPool, brokers: String, kafka_producer: Arc<KafkaProducer>) {
    let consumer: StreamConsumer = match ClientConfig::new()
        .set("bootstrap.servers", &brokers)
        .set("group.id", "senti-audit-sink")
        .set("enable.auto.commit", "true")
        .set("auto.offset.reset", "earliest")
        .set("session.timeout.ms", "10000")
        .create()
    {
        Ok(c) => c,
        Err(e) => {
            warn!("Kafka audit-sink consumer unavailable: {} — audit sink disabled, producer path is unaffected", e);
            return;
        }
    };

    if let Err(e) = consumer.subscribe(SINK_TOPICS) {
        error!("Kafka audit-sink failed to subscribe to topics: {}", e);
        return;
    }

    info!("Kafka audit-sink consumer subscribed to: {:?}", SINK_TOPICS);

    loop {
        match consumer.recv().await {
            Ok(msg) => {
                let topic = msg.topic().to_string();
                let partition = msg.partition();
                let offset = msg.offset();
                let key = msg.key().map(|k| String::from_utf8_lossy(k).to_string());
                let payload_bytes = match msg.payload() {
                    Some(p) => p,
                    None => continue,
                };

                let payload: serde_json::Value = match serde_json::from_slice(payload_bytes) {
                    Ok(v) => v,
                    Err(e) => {
                        warn!("Kafka audit-sink: unparseable payload on {} (offset {}): {}", topic, offset, e);
                        write_to_dlq(
                            &pg, &kafka_producer, &topic, partition, offset, &key,
                            &String::from_utf8_lossy(payload_bytes),
                            "unparseable_payload", &e.to_string(),
                        ).await;
                        continue;
                    }
                };

                // Real schema-registry check (task #305) - only gates
                // topics that actually have a registered schema (most
                // don't yet, and an unregistered topic passes through
                // unchanged - this is additive, not a breaking
                // requirement on every topic). Non-fatal on the schema
                // lookup itself failing (DB hiccup) - falls through to
                // the normal insert rather than blocking the whole sink
                // over a schema-registry read error.
                if let Ok(Some(schema)) = fetch_active_schema(&pg, &topic).await {
                    if let Err(reason) = validate_against_schema(&payload, &schema) {
                        warn!("Kafka audit-sink: schema validation failed on {} (offset {}): {}", topic, offset, reason);
                        write_to_dlq(
                            &pg, &kafka_producer, &topic, partition, offset, &key,
                            &payload.to_string(),
                            "schema_validation_failed", &reason,
                        ).await;
                        continue;
                    }
                }

                let result = sqlx::query(
                    r#"INSERT INTO kafka_event_log (topic, partition_id, kafka_offset, event_key, payload)
                       VALUES ($1, $2, $3, $4, $5)
                       ON CONFLICT (topic, partition_id, kafka_offset) DO NOTHING"#
                )
                .bind(&topic)
                .bind(partition)
                .bind(offset)
                .bind(&key)
                .bind(&payload)
                .execute(&pg)
                .await;

                if let Err(e) = result {
                    error!("Kafka audit-sink: failed to persist event from {} (offset {}): {}", topic, offset, e);
                    write_to_dlq(
                        &pg, &kafka_producer, &topic, partition, offset, &key,
                        &payload.to_string(),
                        "insert_failed", &e.to_string(),
                    ).await;
                }
            }
            Err(e) => {
                warn!("Kafka audit-sink consumer recv error: {} — retrying", e);
                tokio::time::sleep(Duration::from_secs(2)).await;
            }
        }
    }
}

/// Real schema-registry lookup (task #305) - most recent active schema
/// version for a topic, or None if the topic has no registered schema
/// (the common case today - only PRODUCT_EVENTS is seeded).
async fn fetch_active_schema(pg: &PgPool, topic: &str) -> Result<Option<serde_json::Value>, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT required_fields FROM kafka_schemas WHERE topic = $1 AND active = TRUE ORDER BY version DESC LIMIT 1",
    )
    .bind(topic)
    .fetch_optional(pg)
    .await
}

/// Real, minimal structural validation: every field named in the
/// schema's `required_fields` array must be present in the payload and
/// not JSON null. Deliberately not full JSON Schema (no type/format
/// checks) - presence checking is the real, common failure mode this
/// closes (a producer bug that omits a field the consumer/downstream
/// analytics silently assumed would always be there).
fn validate_against_schema(payload: &serde_json::Value, schema: &serde_json::Value) -> Result<(), String> {
    let required = schema.as_array().cloned().unwrap_or_default();
    for field in &required {
        let Some(field_name) = field.as_str() else { continue };
        match payload.get(field_name) {
            Some(v) if !v.is_null() => {}
            _ => return Err(format!("missing required field: {field_name}")),
        }
    }
    Ok(())
}

#[derive(Serialize)]
struct DlqEvent<'a> {
    topic:          &'a str,
    partition:      i32,
    offset:         i64,
    failure_reason: &'a str,
    error_detail:   &'a str,
}

/// Real dead-letter persistence (migrations/20250101000074_kafka_dlq.sql) - see that
/// migration's header for why the Postgres row, not the Kafka publish below, is the actual
/// durability guarantee. The publish is real too (not a documented-but-unwired capability) -
/// AUDIT_SINK_DLQ gives anything that wants live DLQ observability (e.g. an alert on write
/// rate) something to subscribe to, on top of the queryable table. Never panics; a DLQ write
/// failure only gets logged (this is already the failure-handling path, there's nowhere
/// further to fall back to).
async fn write_to_dlq(
    pg:             &PgPool,
    kafka_producer: &KafkaProducer,
    topic:          &str,
    partition:      i32,
    offset:         i64,
    key:            &Option<String>,
    raw_payload:    &str,
    failure_reason: &str,
    error_detail:   &str,
) {
    let result = sqlx::query(
        r#"INSERT INTO kafka_dlq (topic, partition_id, kafka_offset, event_key, raw_payload, failure_reason, error_detail)
           VALUES ($1, $2, $3, $4, $5, $6, $7)"#
    )
    .bind(topic)
    .bind(partition)
    .bind(offset)
    .bind(key)
    .bind(raw_payload)
    .bind(failure_reason)
    .bind(error_detail)
    .execute(pg)
    .await;

    if let Err(e) = result {
        error!("Kafka audit-sink: FAILED TO WRITE TO DLQ for {} (offset {}) - this message is now genuinely unrecoverable: {}", topic, offset, e);
    }
    KAFKA_DLQ_WRITES.inc();

    let dlq_event = DlqEvent { topic, partition, offset, failure_reason, error_detail };
    kafka_producer.publish(topics::AUDIT_SINK_DLQ, key.as_deref().unwrap_or("unknown"), &dlq_event).await;
}
