-- Range partitioning for the five append-only, unbounded-growth tables
-- identified during the architecture review: audit_log, messages,
-- decision_records, pack_events, personal_transactions. None of these
-- were partitioned before (confirmed: zero `PARTITION BY` statements
-- anywhere in migrations/). Doing this now, while every table is small,
-- avoids the much more painful retrofit of partitioning a live table
-- with real production volume later.
--
-- None of these five tables is ever referenced as a foreign-key target
-- by any other table (confirmed by grep across all migrations), so this
-- migration doesn't need to touch any dependent FKs on the *child* side -
-- only the FKs these tables themselves hold outward (messages -> threads,
-- pack_events -> plugins), which are recreated on the new partitioned
-- tables below.
--
-- Postgres requires the partition key to be part of any PRIMARY KEY/
-- UNIQUE constraint on a partitioned table, so each table's PK becomes a
-- composite (original_pk_column, partition_column) instead of the
-- original_pk_column alone. original_pk_column itself remains unique in
-- practice (UUIDs / a reused BIGSERIAL sequence) - this is a Postgres
-- partitioning requirement, not a behavior change any query in this
-- codebase relies on (none of the five tables is ever selected/joined
-- by a bare non-partition-aware unique lookup across this repo).
--
-- Old tables are renamed to `<name>_pre_partition_backup` rather than
-- dropped, so this migration is safely reviewable/reversible before
-- that backup is dropped in a later, separate migration.

-- ═══════════════════════════════════════════════════════════════════
-- 1. messages
-- ═══════════════════════════════════════════════════════════════════

ALTER TABLE messages RENAME TO messages_pre_partition_backup;
ALTER INDEX idx_messages_thread RENAME TO idx_messages_thread_pre_partition_backup;

CREATE TABLE messages (
    message_id      UUID         NOT NULL DEFAULT gen_random_uuid(),
    thread_id       UUID         NOT NULL REFERENCES threads(thread_id) ON DELETE CASCADE,
    role            TEXT         NOT NULL CHECK (role IN ('user','assistant','system')),
    content         TEXT         NOT NULL,
    structured_json JSONB,
    intent          TEXT,
    latency_ms      INT,
    created_at      TIMESTAMPTZ  NOT NULL DEFAULT NOW(),
    PRIMARY KEY (message_id, created_at)
) PARTITION BY RANGE (created_at);

CREATE INDEX idx_messages_thread ON messages(thread_id, created_at);

-- RLS on messages is real and live today (verified directly against
-- the running database before applying this migration: relrowsecurity
-- = true, with a real `messages_via_thread` RESTRICTIVE policy joining
-- through threads.user_hash, plus the standard `bypass_rls` policy for
-- the senti_rls_bypass role). This table's original CREATE TABLE
-- (20250100000001_init.sql) predates that policy and never had a
-- user_hash column of its own - scoping is via thread_id, not a direct
-- column - so this recreates the exact real policy already enforced
-- live, not a guessed/simplified one. Without this block, partitioning
-- would silently strip active row-level security from messages.
ALTER TABLE messages ENABLE ROW LEVEL SECURITY;

CREATE POLICY messages_via_thread ON messages
    AS RESTRICTIVE FOR ALL TO app_user
    USING (EXISTS (
        SELECT 1 FROM threads t
        WHERE t.thread_id = messages.thread_id AND t.user_hash = current_user_id()
    ));

CREATE POLICY bypass_rls ON messages
    AS PERMISSIVE FOR ALL TO senti_rls_bypass
    USING (true) WITH CHECK (true);

-- ═══════════════════════════════════════════════════════════════════
-- 2. audit_log (BIGSERIAL PK - reuse the existing sequence so new rows
--    continue the same id space instead of restarting at 1)
-- ═══════════════════════════════════════════════════════════════════

ALTER TABLE audit_log RENAME TO audit_log_pre_partition_backup;
ALTER INDEX idx_audit_request RENAME TO idx_audit_request_pre_partition_backup;
ALTER INDEX idx_audit_user RENAME TO idx_audit_user_pre_partition_backup;

CREATE TABLE audit_log (
    id              BIGINT       NOT NULL DEFAULT nextval('audit_log_id_seq'),
    request_id      UUID         NOT NULL,
    user_hash       TEXT,
    tenant_id       TEXT,
    action          TEXT         NOT NULL,
    source          TEXT,
    pipeline_id     TEXT,
    tier_used       TEXT,
    experts_used    TEXT,
    metadata_json   JSONB,
    created_at      TIMESTAMPTZ  NOT NULL DEFAULT NOW(),
    PRIMARY KEY (id, created_at)
) PARTITION BY RANGE (created_at);

ALTER SEQUENCE audit_log_id_seq OWNED BY audit_log.id;

CREATE INDEX idx_audit_request ON audit_log(request_id);
CREATE INDEX idx_audit_user ON audit_log(user_hash, created_at DESC);

-- ═══════════════════════════════════════════════════════════════════
-- 3. decision_records
-- ═══════════════════════════════════════════════════════════════════

ALTER TABLE decision_records RENAME TO decision_records_pre_partition_backup;
ALTER INDEX idx_decisions_user RENAME TO idx_decisions_user_pre_partition_backup;

CREATE TABLE decision_records (
    id          UUID         NOT NULL DEFAULT gen_random_uuid(),
    user_hash   TEXT         NOT NULL,
    tenant_id   TEXT,
    intent      TEXT         NOT NULL,
    inputs      JSONB        NOT NULL DEFAULT '{}',
    outputs     JSONB        NOT NULL DEFAULT '{}',
    source      TEXT         NOT NULL,
    created_at  TIMESTAMPTZ  NOT NULL DEFAULT NOW(),
    PRIMARY KEY (id, created_at)
) PARTITION BY RANGE (created_at);

CREATE INDEX idx_decisions_user ON decision_records(user_hash, intent, created_at DESC);

-- ═══════════════════════════════════════════════════════════════════
-- 4. pack_events
-- ═══════════════════════════════════════════════════════════════════

ALTER TABLE pack_events RENAME TO pack_events_pre_partition_backup;
ALTER INDEX idx_pack_events_pack_time RENAME TO idx_pack_events_pack_time_pre_partition_backup;

CREATE TABLE pack_events (
    event_id      UUID        NOT NULL DEFAULT gen_random_uuid(),
    pack_id       UUID        NOT NULL REFERENCES plugins(plugin_id) ON DELETE CASCADE,
    kind          TEXT        NOT NULL,
    detail        JSONB,
    actor         TEXT,
    occurred_at   TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    PRIMARY KEY (event_id, occurred_at)
) PARTITION BY RANGE (occurred_at);

CREATE INDEX idx_pack_events_pack_time ON pack_events(pack_id, occurred_at DESC);

-- ═══════════════════════════════════════════════════════════════════
-- 5. personal_transactions (RLS policies must be recreated - PG
--    propagates policies defined on a partitioned parent to all its
--    partitions automatically, so this only needs to be done once here,
--    not per-partition)
-- ═══════════════════════════════════════════════════════════════════

ALTER TABLE personal_transactions RENAME TO personal_transactions_pre_partition_backup;
ALTER INDEX idx_personal_txn_user_date RENAME TO idx_personal_txn_user_date_pre_partition_backup;

CREATE TABLE personal_transactions (
    transaction_id UUID          NOT NULL DEFAULT gen_random_uuid(),
    user_hash      TEXT          NOT NULL,
    amount_kes     NUMERIC(14,2) NOT NULL,
    direction      TEXT          NOT NULL DEFAULT 'expense',
    category       TEXT          NOT NULL DEFAULT 'other',
    description    TEXT          NOT NULL DEFAULT '',
    source         TEXT          NOT NULL DEFAULT 'manual',
    occurred_at    TIMESTAMPTZ   NOT NULL DEFAULT NOW(),
    created_at     TIMESTAMPTZ   NOT NULL DEFAULT NOW(),
    PRIMARY KEY (transaction_id, occurred_at)
) PARTITION BY RANGE (occurred_at);

CREATE INDEX idx_personal_txn_user_date ON personal_transactions (user_hash, occurred_at DESC);

ALTER TABLE personal_transactions ENABLE ROW LEVEL SECURITY;

CREATE POLICY user_self_access ON personal_transactions
    AS RESTRICTIVE FOR ALL TO app_user
    USING (user_hash = current_user_id())
    WITH CHECK (user_hash = current_user_id());

CREATE POLICY bypass_rls ON personal_transactions
    AS PERMISSIVE FOR ALL TO senti_rls_bypass
    USING (true) WITH CHECK (true);

-- ═══════════════════════════════════════════════════════════════════
-- 6. Create monthly partitions for every table above, spanning
--    2025-01-01 through 2026-12-31 (covers this project's build
--    timeline with margin), plus a DEFAULT partition per table as a
--    safety net for any row outside that explicit range - inserts never
--    fail outright even for an out-of-range timestamp. Must run before
--    the data-copy INSERTs below: a partitioned table with zero
--    partitions and no DEFAULT partition rejects every insert.
-- ═══════════════════════════════════════════════════════════════════

DO $$
DECLARE
    tbl TEXT;
    part_start DATE;
    part_end DATE;
    part_name TEXT;
BEGIN
    FOREACH tbl IN ARRAY ARRAY['audit_log', 'messages', 'decision_records', 'pack_events', 'personal_transactions']
    LOOP
        part_start := DATE '2025-01-01';
        WHILE part_start < DATE '2027-01-01' LOOP
            part_end := part_start + INTERVAL '1 month';
            part_name := format('%s_y%sm%s', tbl, to_char(part_start, 'YYYY'), to_char(part_start, 'MM'));
            EXECUTE format(
                'CREATE TABLE IF NOT EXISTS %I PARTITION OF %I FOR VALUES FROM (%L) TO (%L)',
                part_name, tbl, part_start, part_end
            );
            part_start := part_end;
        END LOOP;
        EXECUTE format('CREATE TABLE IF NOT EXISTS %I PARTITION OF %I DEFAULT', tbl || '_default', tbl);
    END LOOP;
END $$;

-- ═══════════════════════════════════════════════════════════════════
-- 7. Copy data from each backup table into its new partitioned parent -
--    Postgres routes each row into the correct monthly partition (or
--    the DEFAULT partition) automatically based on its timestamp.
-- ═══════════════════════════════════════════════════════════════════

INSERT INTO messages (message_id, thread_id, role, content, structured_json, intent, latency_ms, created_at)
    SELECT message_id, thread_id, role, content, structured_json, intent, latency_ms, created_at
    FROM messages_pre_partition_backup;

INSERT INTO audit_log (id, request_id, user_hash, tenant_id, action, source, pipeline_id, tier_used, experts_used, metadata_json, created_at)
    SELECT id, request_id, user_hash, tenant_id, action, source, pipeline_id, tier_used, experts_used, metadata_json, created_at
    FROM audit_log_pre_partition_backup;

INSERT INTO decision_records (id, user_hash, tenant_id, intent, inputs, outputs, source, created_at)
    SELECT id, user_hash, tenant_id, intent, inputs, outputs, source, created_at
    FROM decision_records_pre_partition_backup;

INSERT INTO pack_events (event_id, pack_id, kind, detail, actor, occurred_at)
    SELECT event_id, pack_id, kind, detail, actor, occurred_at
    FROM pack_events_pre_partition_backup;

INSERT INTO personal_transactions (transaction_id, user_hash, amount_kes, direction, category, description, source, occurred_at, created_at)
    SELECT transaction_id, user_hash, amount_kes, direction, category, description, source, occurred_at, created_at
    FROM personal_transactions_pre_partition_backup;

-- Backup tables (messages_pre_partition_backup, etc.) are intentionally
-- left in place for manual verification, not dropped by this migration.
-- Drop them in a later, separate migration once verified.
