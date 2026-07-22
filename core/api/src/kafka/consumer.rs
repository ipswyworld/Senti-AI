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
use std::time::Duration;
use tracing::{info, warn, error};

use crate::kafka::topics;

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
];

/// Real, resilient consume loop: creates its own consumer group
/// ("senti-audit-sink"), subscribes to SINK_TOPICS, and persists every
/// message it receives. Never panics on a bad message or a transient
/// Kafka error - logs and continues, matching this codebase's standing
/// discipline that background loops must not crash the whole process
/// over a single bad event.
pub async fn run_audit_sink_consumer_loop(pg: PgPool, brokers: String) {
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
                        continue;
                    }
                };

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
                }
            }
            Err(e) => {
                warn!("Kafka audit-sink consumer recv error: {} — retrying", e);
                tokio::time::sleep(Duration::from_secs(2)).await;
            }
        }
    }
}
