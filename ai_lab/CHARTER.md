# CHARTER: ai_lab/

**Scope:** The Shujaa training pipeline home — where the Kaggle-TPU CPT→SFT→DPO curriculum actually runs. Part of Track 4 (Shujaa Training), explicitly parallel to and non-blocking on Track 1-3's engineering timeline.

**Existing sub-structure** (pre-scaffolded, no implementation yet): `datasets/`, `synthetic_data/`, `fine_tuning/`, `evaluations/`, `distillation/`, `reinforcement_learning/`, `red_team/`, `experiments/`, `benchmarking/`, `research/` (ML research, distinct from the customer-facing `research/` pack).

**Canonical decision (Track 4):** `ai_lab/` = training pipeline/process. `models/` = versioned artifact registry (checkpoints, tokenizer, eval reports) — the output of what runs here. `brain/shujaa/` = the thin runtime wrapper that loads whatever `models/` produces — not part of this folder's scope.

**Backlog reference:** `SENTI_TODO.md`, Track 4, full curriculum sequencing (7 steps: real+synthetic data curation, staged curriculum, Time as first-class, political-science factual-not-partisan data, per-stage evaluation suites, semver-style release versioning).

**Do not build here:** Trained model artifacts/checkpoints (→ `models/`), the runtime wrapper that serves the trained model (→ `brain/shujaa/`).
