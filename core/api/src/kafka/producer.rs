use rdkafka::config::ClientConfig;
use rdkafka::producer::{FutureProducer, FutureRecord};
use rdkafka::util::Timeout;
use std::sync::Arc;
use std::time::Duration;
use tracing::{info, warn, error};
use serde::Serialize;

/// Senti Kafka Producer.
/// Non-blocking. Fire-and-forget for analytics events.
/// Blocking with timeout for critical workflow events.
#[derive(Clone)]
pub struct KafkaProducer {
    producer: Arc<FutureProducer>,
}

impl KafkaProducer {
    pub fn new(brokers: &str) -> anyhow::Result<Self> {
        let producer: FutureProducer = ClientConfig::new()
            .set("bootstrap.servers", brokers)
            .set("message.timeout.ms",     "5000")
            .set("queue.buffering.max.ms", "50")
            .set("queue.buffering.max.messages", "100000")
            .set("compression.type",       "lz4")
            .set("acks",                   "1")      // Leader ack only (speed)
            .create()?;

        info!("Kafka producer connected to: {}", brokers);
        Ok(Self { producer: Arc::new(producer) })
    }

    /// Publish an event. Non-blocking. Errors logged, never propagated.
    /// Analytics events should never block the request path.
    pub async fn publish<T: Serialize>(
        &self,
        topic:     &str,
        key:       &str,
        event:     &T,
    ) {
        let payload = match serde_json::to_string(event) {
            Ok(p)  => p,
            Err(e) => { warn!("Kafka serialize error: {}", e); return; }
        };

        // Fire and forget — don't await in hot path
        let producer = self.producer.clone();
        let topic    = topic.to_string();
        let key      = key.to_string();
        tokio::spawn(async move {
            let record = FutureRecord::to(&topic)
                .payload(payload.as_bytes())
                .key(key.as_bytes());
            match producer.send(record, Timeout::After(Duration::from_secs(5))).await {
                Ok((partition, offset)) => {
                    tracing::trace!("Kafka: {} p={} o={}", topic, partition, offset);
                }
                Err((e, _)) => {
                    warn!("Kafka publish failed on {}: {}", topic, e);
                }
            }
        });
    }

    /// Publish and wait for confirmation.
    /// Use for critical events (workflow state, compliance).
    pub async fn publish_sync<T: Serialize>(
        &self,
        topic:  &str,
        key:    &str,
        event:  &T,
    ) -> Result<(), String> {
        let payload = serde_json::to_string(event)
            .map_err(|e| e.to_string())?;

        let record = FutureRecord::to(topic)
            .payload(payload.as_bytes())
            .key(key.as_bytes());

        self.producer
            .send(record, Timeout::After(Duration::from_secs(10)))
            .await
            .map(|_| ())
            .map_err(|(e, _)| format!("Kafka sync publish failed: {}", e))
    }
}
