-- Senti AI OLAP Events
CREATE DATABASE IF NOT EXISTS senti_olap;

CREATE TABLE IF NOT EXISTS senti_olap.events (
    event_id          UUID,
    timestamp         DateTime64(3, 'Africa/Nairobi'),
    request_id        UUID,
    user_hash         String,      -- hashed, never raw PII
    tenant_id         String,
    mode              LowCardinality(String),
    request_class     LowCardinality(String),
    intent            LowCardinality(String),
    domains           Array(String),
    language          LowCardinality(String),
    fee_triggered     UInt8,
    fee_formula       String,
    fee_rate_version  UInt32,
    swarm_triggered   UInt8,
    approval_needed   UInt8,
    latency_ms        UInt32,
    llm_latency_ms    Nullable(UInt32),
    safety_event      Nullable(String),
    truth_overrides   UInt8,
    ml_failures       UInt8,
    feedback          Nullable(Int8),
    policy_version    UInt32,
    system_version    String,
    environment       LowCardinality(String)
) ENGINE = MergeTree()
PARTITION BY toYYYYMM(timestamp)
ORDER BY (timestamp, tenant_id, intent)
TTL timestamp + INTERVAL 2 YEAR;

-- Pre-aggregated for dashboards (materialized view)
CREATE MATERIALIZED VIEW IF NOT EXISTS senti_olap.intent_hourly
ENGINE = SummingMergeTree()
PARTITION BY toYYYYMM(hour)
ORDER BY (hour, tenant_id, intent, mode)
AS SELECT
    toStartOfHour(timestamp) AS hour,
    tenant_id,
    intent,
    mode,
    count()                  AS request_count,
    sum(fee_triggered)       AS fee_count,
    avg(latency_ms)          AS avg_latency_ms,
    sum(truth_overrides)     AS total_overrides,
    sum(safety_event != '')  AS safety_events
FROM senti_olap.events
GROUP BY hour, tenant_id, intent, mode;

CREATE MATERIALIZED VIEW IF NOT EXISTS senti_olap.daily_summary
ENGINE = SummingMergeTree()
PARTITION BY toYYYYMM(day)
ORDER BY (day, tenant_id, mode)
AS SELECT
    toDate(timestamp)     AS day,
    tenant_id,
    mode,
    count()               AS requests,
    uniq(user_hash)       AS unique_users,
    avg(latency_ms)       AS avg_latency_ms,
    quantile(0.95)(latency_ms) AS p95_latency_ms,
    sum(fee_triggered)    AS fee_queries,
    sum(approval_needed)  AS approvals_needed
FROM senti_olap.events
GROUP BY day, tenant_id, mode;
