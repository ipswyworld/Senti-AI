-- Real durable sink for the first Kafka consumer this codebase has ever
-- had. core/api/src/kafka/ was confirmed producer-only before this -
-- real event structs, real publishing (producer.rs), zero consumers
-- anywhere in the repo. This table is what core/api/src/kafka/consumer.rs
-- writes into: a lightweight, queryable record of every event actually
-- published, independent of the primary OLTP tables (useful for
-- analytics, debugging, and replay - not a replacement for any
-- table-specific write path, which still happens synchronously as
-- before; this is additive).

CREATE TABLE IF NOT EXISTS kafka_event_log (
    log_id        BIGSERIAL   PRIMARY KEY,
    topic         TEXT        NOT NULL,
    partition_id  INT         NOT NULL,
    kafka_offset  BIGINT      NOT NULL,
    event_key     TEXT,
    payload       JSONB       NOT NULL,
    consumed_at   TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_kafka_event_log_topic_time
    ON kafka_event_log(topic, consumed_at DESC);

-- Idempotency: a topic/partition/offset triple is unique per Kafka
-- semantics, so re-processing the same message (e.g. after a consumer
-- restart before committing an offset) is a safe no-op, not a duplicate
-- row.
CREATE UNIQUE INDEX IF NOT EXISTS idx_kafka_event_log_dedup
    ON kafka_event_log(topic, partition_id, kafka_offset);
