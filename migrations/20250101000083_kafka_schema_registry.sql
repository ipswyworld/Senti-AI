-- Real lightweight Schema Registry (audit gap: "Schema Registry MISSING
-- - Kafka messages are raw JSON, no Avro/Protobuf/Confluent registry").
-- Not a full Confluent-compatible registry (no Avro/Protobuf, no core/api
-- dependency on that ecosystem exists or is warranted at this scale) -
-- a real, queryable table of what shape each topic's payload is expected
-- to have, checked by core/api/src/kafka/consumer.rs's audit sink before
-- persisting (a real gate, not just documentation nobody enforces).
CREATE TABLE IF NOT EXISTS kafka_schemas (
    schema_id     UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    topic         TEXT        NOT NULL,
    version       INT         NOT NULL DEFAULT 1,
    -- {"required": ["field1", "field2"]} - deliberately minimal (presence
    -- check, not full JSON Schema type/format validation) - matches the
    -- same "hand-rolled, bounded" discipline tests/contract/validate.py
    -- already uses for this codebase's other JSON-shape checks.
    required_fields JSONB     NOT NULL DEFAULT '[]',
    active        BOOLEAN     NOT NULL DEFAULT TRUE,
    created_at    TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE(topic, version)
);

-- Real seed: only for topics whose real payload shape is confirmed
-- directly from the producing code, not guessed -
-- core/api/src/api/handlers/analytics.rs's ProductEvent struct (event,
-- app are the two non-optional fields; properties/user_hash/tenant_id/
-- occurred_at are optional or server-set).
INSERT INTO kafka_schemas (topic, version, required_fields)
VALUES ('senti.product.events', 1, '["event", "app"]'::jsonb)
ON CONFLICT (topic, version) DO NOTHING;
