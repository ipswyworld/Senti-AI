-- Real dead-letter queue for the audit-sink Kafka consumer
-- (core/api/src/kafka/consumer.rs). Real gap this closes: a message that
-- failed to parse (malformed JSON) or failed to insert into
-- kafka_event_log (a transient DB error) was previously just logged via
-- `warn!`/`error!` and dropped - no record anywhere that it had ever
-- existed, unrecoverable once the log line scrolled away.
--
-- Deliberately a table, not just a Kafka topic nobody consumes: publishing
-- to a topic with no real consumer would just move the "silently lost"
-- problem one hop over, not fix it. This table is the actual durability
-- guarantee - immediately queryable, no second consumer loop required.
-- core/src/kafka/topics.rs's AUDIT_SINK_DLQ topic constant still exists
-- alongside this for anything else that wants to observe DLQ events live
-- (e.g. an alert on DLQ write rate), but the row here is the source of
-- truth for "what got dropped and why."
CREATE TABLE kafka_dlq (
    id             UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    topic          TEXT        NOT NULL,
    partition_id   INT         NOT NULL,
    kafka_offset   BIGINT      NOT NULL,
    event_key      TEXT,
    raw_payload    TEXT        NOT NULL,  -- kept as raw text, not JSONB - the whole point is it may not be valid JSON
    failure_reason TEXT        NOT NULL,  -- 'unparseable_payload' | 'insert_failed'
    error_detail   TEXT        NOT NULL,
    failed_at      TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    reprocessed_at TIMESTAMPTZ            -- set once someone has manually replayed/resolved this row
);

CREATE INDEX idx_kafka_dlq_unresolved ON kafka_dlq(failed_at DESC) WHERE reprocessed_at IS NULL;
