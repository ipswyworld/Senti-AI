-- migrations/20250101000048_continuous_learning_frequency.sql
--
-- Open Items: Continuous Learning System - the "operational rule
-- learning" piece the original migration named but never built: rule
-- candidates before this could only be created one at a time by a
-- caller who already knew the exact rule to propose (propose_rule) -
-- nothing tracked whether the *same* correction kept recurring, which
-- is the actual "continuous learning" signal (repeated human
-- corrections earn a rule, one-off corrections don't). occurrence_count
-- + normalized_rule_key give record_correction (core/api/src/
-- continuous_learning.rs) a real dedup key and a real frequency
-- counter to promote against.

ALTER TABLE rule_candidates ADD COLUMN IF NOT EXISTS occurrence_count INT NOT NULL DEFAULT 1;
ALTER TABLE rule_candidates ADD COLUMN IF NOT EXISTS normalized_rule_key TEXT;

-- Backfill existing rows so the new lookup index has something sane for
-- rows created before this migration - lowercased/trimmed proposed_rule
-- text, the same normalization record_correction applies to new rows.
UPDATE rule_candidates SET normalized_rule_key = lower(trim(proposed_rule)) WHERE normalized_rule_key IS NULL;

CREATE INDEX IF NOT EXISTS idx_rule_candidates_dedup
    ON rule_candidates(tenant_id, source_type, normalized_rule_key)
    WHERE current_state = 'observed';
