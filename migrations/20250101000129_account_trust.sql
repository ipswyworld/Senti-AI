-- migrations/20250101000129_account_trust.sql
--
-- Phase 13 (docs/architecture/new_additions.md): customer trust score. A score is a starting value plus the sum of
-- recorded signals, so every score can be explained row by row and one wrong signal can be corrected with an
-- adjustment instead of editing a number.
--
-- These are Senti's own risk records, not customer data to browse: row-level security is on with no app_user policy,
-- so only the owner pool (background jobs, sign-up, the staff routes) can read them.

CREATE TABLE IF NOT EXISTS account_trust_scores (
    user_hash        TEXT        PRIMARY KEY,
    score            INT         NOT NULL DEFAULT 50 CHECK (score BETWEEN 0 AND 100),
    last_country     TEXT,
    last_country_at  TIMESTAMPTZ,
    created_at       TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at       TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_account_trust_score ON account_trust_scores (score, updated_at DESC);

CREATE TABLE IF NOT EXISTS account_trust_events (
    event_id     UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    user_hash    TEXT        NOT NULL,
    signal       TEXT        NOT NULL,
    delta        INT         NOT NULL,
    -- One row per (account, dedupe_key): the same fact never counts twice.
    dedupe_key   TEXT        NOT NULL,
    note         TEXT,
    recorded_by  TEXT        NOT NULL DEFAULT 'system',
    occurred_at  TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE (user_hash, dedupe_key)
);

-- Coarse device fingerprint (browser family + network) seen at sign-up. No raw IP or user agent.
CREATE TABLE IF NOT EXISTS signup_devices (
    fingerprint  TEXT        NOT NULL,
    user_hash    TEXT        NOT NULL,
    created_at   TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    PRIMARY KEY (fingerprint, user_hash)
);
CREATE INDEX IF NOT EXISTS idx_signup_devices_recent ON signup_devices (fingerprint, created_at DESC);

CREATE TABLE IF NOT EXISTS ai_usage_daily (
    user_hash  TEXT NOT NULL,
    day        DATE NOT NULL DEFAULT CURRENT_DATE,
    requests   INT  NOT NULL DEFAULT 0,
    PRIMARY KEY (user_hash, day)
);

DO $$
DECLARE t TEXT;
BEGIN
    FOREACH t IN ARRAY ARRAY['account_trust_scores','account_trust_events','signup_devices','ai_usage_daily'] LOOP
        EXECUTE format('ALTER TABLE %I ENABLE ROW LEVEL SECURITY', t);
        EXECUTE format('DROP POLICY IF EXISTS bypass_rls ON %I', t);
        EXECUTE format('CREATE POLICY bypass_rls ON %I AS PERMISSIVE FOR ALL TO senti_rls_bypass USING (TRUE) WITH CHECK (TRUE)', t);
    END LOOP;
END $$;
