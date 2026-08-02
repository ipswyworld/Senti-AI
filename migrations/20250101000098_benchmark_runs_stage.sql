-- migrations/20250101000098_benchmark_runs_stage.sql
--
-- Track4 audit gap (task #122): evaluate.py scored every checkpoint with
-- the same SFT-shaped metrics (format_compliance/intent_match/domain_match,
-- which assume a <think>...Intent:...Domain:...</think> chat output) even
-- for CPT (raw completion, no chat structure at all) and DPO (needs a
-- pairwise chosen-vs-rejected preference signal, not a single-answer
-- overlap score) checkpoints. This adds the columns the new --stage-aware
-- evaluate.py run needs: which curriculum stage a run evaluated, and the
-- real DPO-specific preference win-rate/margin metric.
ALTER TABLE benchmark_runs
    ADD COLUMN IF NOT EXISTS stage TEXT NOT NULL DEFAULT 'sft', -- cpt|sft|dpo
    ADD COLUMN IF NOT EXISTS preference_win_rate_pct NUMERIC(5,2), -- dpo only: % where model's own output overlaps 'chosen' more than 'rejected'
    ADD COLUMN IF NOT EXISTS avg_preference_margin   NUMERIC(6,4); -- dpo only: avg(overlap(chosen) - overlap(rejected))

CREATE INDEX IF NOT EXISTS idx_benchmark_runs_stage ON benchmark_runs(stage, run_at DESC);
