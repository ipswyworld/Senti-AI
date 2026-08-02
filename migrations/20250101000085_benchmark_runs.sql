-- Real AI Benchmark model-vs-model historical comparison (audit gap: "AI
-- Benchmark Suite MISSING - one eval set, not a model-vs-model
-- historical comparison"). models/senti_ml/training/evaluate.py already
-- ran real evaluations but only ever wrote a JSON file - no history was
-- queryable, so "how does today's fine-tune compare to last week's"
-- required manually diffing two JSON files by hand. This table is the
-- durable run history; core/api's benchmark comparison endpoint queries
-- it directly.
CREATE TABLE IF NOT EXISTS benchmark_runs (
    run_id                 UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    backend_name           TEXT        NOT NULL,   -- "ollama" | "openai_compatible"
    model_name              TEXT        NOT NULL,   -- SENTI_MODEL value at run time
    total_examples           INT         NOT NULL,
    errors                    INT         NOT NULL,
    scored                     INT         NOT NULL,
    format_compliance_pct       NUMERIC(5,2),
    intent_match_pct             NUMERIC(5,2),
    domain_match_pct              NUMERIC(5,2),
    avg_content_overlap            NUMERIC(6,4),
    avg_latency_s                   NUMERIC(8,3),
    by_domain                        JSONB       NOT NULL DEFAULT '{}',
    run_at                            TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX idx_benchmark_runs_model ON benchmark_runs(model_name, run_at DESC);
