-- migrations/20250101000101_ai_drift_and_shadow.sql
--
-- MLOps audit gap closed: ai_inference_log (task #307) already gave a
-- real per-call audit trail, but nothing computed whether live inference
-- behavior was drifting from a known-good baseline, and there was no way
-- to test a candidate checkpoint against real traffic without serving
-- its output. Both are real, operationally-grounded (not embedding-space
-- statistical) signals - drift here means "latency/error-rate/response-
-- length behavior has measurably shifted", which is honest given what
-- this table actually captures (no raw embeddings/logits are logged
-- anywhere in this codebase to compute distributional drift from).

ALTER TABLE ai_inference_log
    ADD COLUMN IF NOT EXISTS latency_ms INT;

-- One row per (worker, captured baseline) - a deliberate snapshot, not a
-- live rolling average, so "drift" has a stable reference point instead
-- of comparing a moving window to itself.
-- DOUBLE PRECISION (not NUMERIC) deliberately: every value here is
-- produced by and compared against float8-cast aggregate queries over
-- ai_inference_log (AVG(...)::float8) - keeping the column type the same
-- as the computed type avoids a BigDecimal<->f64 conversion layer this
-- module has no real need for (these are monitoring signals, not ledger
-- amounts where NUMERIC's exactness matters).
CREATE TABLE IF NOT EXISTS ai_drift_baselines (
    baseline_id      UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    worker           TEXT        NOT NULL,
    avg_latency_ms   DOUBLE PRECISION NOT NULL,
    avg_tokens_used  DOUBLE PRECISION NOT NULL,
    error_rate_pct   DOUBLE PRECISION NOT NULL,
    sample_size      INT         NOT NULL,
    captured_at      TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    is_active        BOOLEAN     NOT NULL DEFAULT TRUE
);
CREATE INDEX IF NOT EXISTS idx_ai_drift_baselines_worker ON ai_drift_baselines(worker) WHERE is_active = TRUE;

CREATE TABLE IF NOT EXISTS ai_drift_alerts (
    alert_id           UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    worker             TEXT        NOT NULL,
    baseline_id        UUID        REFERENCES ai_drift_baselines(baseline_id),
    metric             TEXT        NOT NULL, -- latency_ms|tokens_used|error_rate_pct
    baseline_value     DOUBLE PRECISION NOT NULL,
    current_value      DOUBLE PRECISION NOT NULL,
    pct_change         DOUBLE PRECISION NOT NULL,
    sample_size        INT         NOT NULL,
    detected_at        TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_ai_drift_alerts_time ON ai_drift_alerts(worker, detected_at DESC);

-- Real shadow-deployment record: a candidate model/backend is called
-- with the SAME prompt as the real, served request, asynchronously and
-- best-effort - its output is never returned to the user, only logged
-- here for later comparison.
CREATE TABLE IF NOT EXISTS shadow_evaluations (
    eval_id              BIGSERIAL   PRIMARY KEY,
    worker               TEXT        NOT NULL,
    primary_model_version TEXT,
    shadow_model_version  TEXT,
    primary_latency_ms    INT,
    shadow_latency_ms     INT,
    primary_tokens_used   INT,
    shadow_tokens_used    INT,
    prompt_hash           TEXT        NOT NULL, -- sha256 of the prompt, not the raw prompt - avoids duplicating sensitive query content into a second table
    shadow_status         TEXT        NOT NULL DEFAULT 'ok', -- ok|error|timeout
    occurred_at           TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_shadow_evaluations_time ON shadow_evaluations(worker, occurred_at DESC);
