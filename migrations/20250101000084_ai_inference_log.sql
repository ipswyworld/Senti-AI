-- Real AI Audit Trail for raw inference calls (audit gap: "AI Audit
-- Trail PARTIAL - decision_log.rs covers human/workflow decisions, not
-- every raw model inference"). decision_log is real but explicitly
-- governance-decision-scoped (architecture/policy/hiring/product/
-- incident_postmortem/strategic - confirmed via its own category CHECK
-- constraint); ML_CALLS/AI_TOKENS_TOTAL (Prometheus) are real but
-- aggregate-only counters with no per-call row anyone can query later
-- ("which specific inference calls happened at 14:32 on the 3rd?" has
-- no answer today). This table is that missing durable, queryable,
-- per-call record.
CREATE TABLE IF NOT EXISTS ai_inference_log (
    log_id         BIGSERIAL   PRIMARY KEY,
    worker         TEXT        NOT NULL,  -- llm_worker|embedding_worker|rlm_worker|intent_worker|summary_worker
    model_version  TEXT,
    tokens_used    INT,
    status         TEXT        NOT NULL DEFAULT 'ok',
    occurred_at    TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX idx_ai_inference_log_time ON ai_inference_log(occurred_at DESC);
CREATE INDEX idx_ai_inference_log_worker ON ai_inference_log(worker, occurred_at DESC);
