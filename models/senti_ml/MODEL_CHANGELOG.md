# Senti Shujaa — Model Changelog

Real gap closed (task #123, "version model releases like software, with a
changelog — the model's own, not this repo's"). This tracks actual Shujaa
checkpoint releases: what stage they are, what they were trained from, and
where the artifact lives. Register each real checkpoint here AND in the
`model_versions` table (`core/api/src/enterprise/model_registry.rs`,
`POST /api/v2/admin/models` — `adapter_stage`/`parent_checkpoint`/
`training_run_id` fields added alongside this file) — this file is the
human-readable release history, the table is the queryable one; keep both
in sync by hand until a CI step does it automatically (no such automation
exists yet, and isn't being fabricated here).

Base model: `unsloth/Qwen2.5-7B-Instruct-bnb-4bit` (Apache-2.0), QLoRA via
Unsloth. Curriculum: CPT (not yet run — see Track4 #119/#120 status below) →
3-stage SFT → DPO. Training notebook:
`senti-datasets/training/kaggle_qlora_sft_dpo.ipynb`.

## Unreleased / in progress

- **sft-stage-2** — training in progress on Kaggle (T4 x2), continuing
  from `shujaa-sft-adapter-stage1`. Not yet a completed artifact; do not
  register in `model_versions` until the stage's adapter save completes
  and is downloaded.

- **fhp-narrator** — prepared, not trained yet. QLoRA on `Qwen/Qwen2.5-7B-Instruct` for the
  Fact-Handle Protocol; code, data builder and evaluation in `ai_lab/fine_tuning/fhp/`. Starts from
  the base model, not from stage 1: the stage-1 to stage-3 data has no handles, and its audit
  (`ai_lab/evaluations/DATASET_AUDIT.md`) found about 209 effective answer templates.

## Released

### shujaa-sft-adapter-stage1
- **Stage**: sft-stage-1
- **Parent checkpoint**: none (first stage, trained directly from the base model)
- **Training run**: Kaggle QLoRA SFT, Stage 1 of 3 (2,396 steps, ~1 epoch-equivalent slice)
- **Evidence**: `trainer_state.json` — `epoch: 1.0`, `global_step: 2396` (clean completion, confirmed before advancing to Stage 2)
- **Artifact**: `shujaa-sft-adapter-stage1.zip` (LoRA adapter, not merged weights)
- **Status**: completed, used as the input to sft-stage-2

---

## How to add a new entry

1. Finish a stage (adapter save with `adapter_config.json`, not just a mid-run checkpoint).
2. Validate the downloaded artifact zip: `python senti-datasets/training/stage_orchestrator.py validate <zip>` (task #119).
3. Add a section here: stage, parent checkpoint, training run reference, artifact location, status.
4. Register it via `POST /api/v2/admin/models` (staff-only) with the same `adapter_stage`/`parent_checkpoint`/`training_run_id` values, so it's queryable alongside every other registered model.
5. Run `evaluate.py --stage <cpt|sft|dpo> ...` (task #122) against it and record the summary here or link the report.
