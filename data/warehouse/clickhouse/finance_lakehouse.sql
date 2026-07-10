-- data/warehouse/clickhouse/finance_lakehouse.sql
--
-- SENTI_TODO.md Track 2 [Data/Analytics] #2: Finance Data Lakehouse -
-- "distinct analytical product surface, extending existing ClickHouse
-- warehouse." init.sql's senti_olap.events is platform request/usage
-- telemetry (intent, latency, fee triggers) - genuinely useful, but not
-- financial data. Nothing in the existing warehouse analyzes actual money
-- movement. This adds that: a real fact table sourced from Postgres's
-- double-entry ledger (gl_journal_entries + gl_journal_lines,
-- migrations/20250100000012_extended_sentibusiness.sql), synced by
-- core/api/src/adapters/finance_lakehouse_sink.rs, plus the aggregation
-- views a finance analytics surface actually needs (daily net position,
-- monthly rollups by source, account-level summaries) - the same
-- pre-aggregated-materialized-view pattern senti_olap.intent_hourly/
-- daily_summary already established for operational telemetry, applied
-- to financial data instead.

CREATE TABLE IF NOT EXISTS senti_olap.gl_transactions_fact (
    line_id       UUID,
    journal_id    UUID,
    tenant_id     String,
    date          Date,
    period        LowCardinality(String),  -- YYYY-MM
    source        LowCardinality(String),  -- manual|pos|payroll|bank|erp|mpesa|invoice|depreciation
    account_id    UUID,
    account_name  String,
    account_type  LowCardinality(String),  -- asset|liability|equity|revenue|expense
    debit         Decimal(18, 2),
    credit        Decimal(18, 2),
    currency      LowCardinality(String),
    cost_center   String,
    project_code  String,
    status        LowCardinality(String),  -- posted|reversed|void - carried through so reversed
                                             -- entries can be excluded from analytics without a
                                             -- separate exclusion table
    synced_at     DateTime64(3)
) ENGINE = MergeTree()
PARTITION BY toYYYYMM(date)
ORDER BY (tenant_id, date, account_type)
TTL date + INTERVAL 7 YEAR;  -- financial records need a longer retention
                              -- window than the 2-year operational telemetry TTL

-- Daily net position per tenant - the single most common "how's the
-- business doing" query, pre-aggregated rather than summed on every
-- dashboard load.
CREATE MATERIALIZED VIEW IF NOT EXISTS senti_olap.finance_daily_net_position
ENGINE = SummingMergeTree()
PARTITION BY toYYYYMM(date)
ORDER BY (tenant_id, date)
AS SELECT
    tenant_id,
    date,
    currency,
    sum(debit)                     AS total_debit,
    sum(credit)                    AS total_credit,
    sum(credit) - sum(debit)       AS net_position,
    count()                        AS line_count
FROM senti_olap.gl_transactions_fact
WHERE status = 'posted'
GROUP BY tenant_id, date, currency;

-- Monthly rollup by source - "how much of our activity is coming from
-- POS vs payroll vs bank vs M-Pesa vs manual entry," a real question this
-- platform's own multi-source GL (source column above) makes meaningful
-- in a way a single-source ledger wouldn't need.
CREATE MATERIALIZED VIEW IF NOT EXISTS senti_olap.finance_monthly_by_source
ENGINE = SummingMergeTree()
PARTITION BY period
ORDER BY (tenant_id, period, source)
AS SELECT
    tenant_id,
    period,
    source,
    currency,
    sum(debit)   AS total_debit,
    sum(credit)  AS total_credit,
    count()      AS transaction_count
FROM senti_olap.gl_transactions_fact
WHERE status = 'posted'
GROUP BY tenant_id, period, source, currency;

-- Account-type-level monthly summary - the closest thing to a
-- lightweight P&L/balance-sheet rollup queryable without hitting
-- Postgres's gl_account_balances table for every dashboard render.
CREATE MATERIALIZED VIEW IF NOT EXISTS senti_olap.finance_monthly_by_account_type
ENGINE = SummingMergeTree()
PARTITION BY period
ORDER BY (tenant_id, period, account_type)
AS SELECT
    tenant_id,
    period,
    account_type,
    currency,
    sum(debit)   AS total_debit,
    sum(credit)  AS total_credit,
    sum(credit) - sum(debit) AS net
FROM senti_olap.gl_transactions_fact
WHERE status = 'posted'
GROUP BY tenant_id, period, account_type, currency;
