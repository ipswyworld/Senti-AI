-- migrations/20250101000100_model_versions_checkpoint_lineage.sql
--
-- Track4 audit gap (task #123, "version model releases like software,
-- with a changelog"): model_versions (migrations/20250100000008_enterprise.sql)
-- is a real table but generic - it has no way to say WHICH curriculum
-- stage (cpt/sft-stage-N/dpo) a row is, what checkpoint it was trained
-- from (LoRA-merge/adapter lineage), or which training run produced it.
-- Without these, two Shujaa checkpoints registered here are
-- indistinguishable from two unrelated external model configs.
ALTER TABLE model_versions
    ADD COLUMN IF NOT EXISTS adapter_stage     TEXT,   -- e.g. 'cpt' | 'sft-stage-1' | 'sft-stage-2' | 'sft-stage-3' | 'dpo'
    ADD COLUMN IF NOT EXISTS parent_checkpoint TEXT,   -- artifact_path (or external ref) of the checkpoint this one was trained from, NULL for the first stage
    ADD COLUMN IF NOT EXISTS training_run_id   TEXT;   -- operator-supplied run identifier (e.g. a Kaggle notebook/session id) tying a registry row back to the real training run that produced it

CREATE INDEX IF NOT EXISTS idx_model_versions_stage ON model_versions(name, adapter_stage);
