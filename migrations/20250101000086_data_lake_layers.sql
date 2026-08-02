-- Real Data Lake layer formalization (audit gap: "Data Lake PARTIAL -
-- data_platform.rs catalogs data (metadata only), no raw/bronze/silver/
-- gold storage layers"). The mechanics already exist and are real -
-- kafka_event_log (migrations/20250101000063) is functionally a bronze
-- layer (raw, untransformed JSONB per consumed Kafka message);
-- gl_transactions_fact (written by
-- core/api/src/adapters/finance_lakehouse_sink.rs into ClickHouse) is
-- functionally a gold layer (curated, joined, analytics-ready fact
-- table) - neither was ever labeled as such anywhere in code or schema.
-- This adds the real `layer` column and registers both real pipelines
-- as catalog entries, so "what bronze/gold data exists" becomes a real
-- query instead of tribal knowledge.
--
-- Honest gap, not papered over: there is currently no real "silver"
-- layer (a cleaned/conformed intermediate representation between raw
-- Kafka events and the GL fact table) - finance_lakehouse_sink.rs reads
-- directly from Postgres source tables (gl_journal_lines etc.), not from
-- a cleaned bronze representation. Not registering a fabricated silver
-- entry here; that's a real, separate gap left honestly open until a
-- real cleaning step exists to register.
ALTER TABLE data_catalog ADD COLUMN IF NOT EXISTS layer TEXT CHECK (layer IN ('bronze', 'silver', 'gold', 'reference'));

INSERT INTO data_catalog (dataset_name, description, owner, classification, layer, schema_definition)
VALUES (
    'kafka_event_log',
    'Raw, untransformed JSONB payload per consumed Kafka message (topic/partition/offset-keyed) - bronze layer, source-of-truth ingest log. Written by core/api/src/kafka/consumer.rs::run_audit_sink_consumer_loop.',
    'platform',
    'internal',
    'bronze',
    '{"table": "kafka_event_log"}'::jsonb
)
ON CONFLICT (tenant_id, dataset_name) DO NOTHING;

INSERT INTO data_catalog (dataset_name, description, owner, classification, layer, schema_definition)
VALUES (
    'gl_transactions_fact',
    'Curated, joined GL fact table in ClickHouse (gl_journal_lines/gl_journal_entries/gl_accounts joined and incrementally synced) - gold layer, the real analytical product a finance dashboard queries. Written by core/api/src/adapters/finance_lakehouse_sink.rs::sync_tenant.',
    'platform',
    'confidential',
    'gold',
    '{"table": "gl_transactions_fact", "database": "senti_olap"}'::jsonb
)
ON CONFLICT (tenant_id, dataset_name) DO NOTHING;
