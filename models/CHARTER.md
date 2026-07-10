# CHARTER: models/

**Scope:** Two genuinely different things share this folder, kept as-is per the same "don't migrate working code for tidiness" reasoning applied to `swarms/memory_sync` and `platform/`:

1. **The versioned artifact registry** (Track 4's confirmed canonical split: `ai_lab/` = training pipeline/process, `models/` = artifact output). `registry/` (built this session — see `models/registry/__init__.py`), `classifiers/`, `embeddings/`, `evaluation/`, `fine_tuning/`, `shujaa/` (checkpoints, tokenizer, config — where a real trained Shujaa checkpoint lands once training produces one; currently empty, the bootstrap Ollama tag `senti-shujaa:latest` is tracked in `registry/` since it's a tag pointing at stock `qwen2.5:7b`, not a checkpoint file), plus `datasets/`, `ocr/`, `rerankers/`, `speech/`, `translation/`, `vision/` (empty, same artifact-registry pattern for other model types as they're trained).
2. **`senti_ml/`** — real, working Python application code (`bank_import/`, `business/`, `fee_engine/`, `knowledge_worker/`, `markets/`, `training/`, etc.) that predates this charter and lives here for historical reasons, not because it's a model artifact. `training/` specifically is the real pipeline `ai_lab/{datasets,synthetic_data,evaluations,fine_tuning,experiments}/` now facade over — see `ai_lab/CHARTER.md`.

**Canonical decision (Track 4, already confirmed):** `models/` is artifact output, not pipeline code. New training-pipeline work belongs in `ai_lab/`, not here. `models/rules/{business_rules, risk_rules, compliance_rules}/` is planned (Track 2 [AI/LLM Infrastructure] #11 enrichment — the Policy Engine's concrete rule-data home) but not yet created.

**Backlog reference:** `SENTI_TODO.md` Track 4 (registry — done this session), Track 2 [AI/LLM Infrastructure] #11 enrichment (`models/rules/`).

**Do not build here:** The training pipeline/process itself (→ `ai_lab/`). New non-artifact business logic (the `senti_ml/` split is legacy, not a pattern to extend — new application code belongs in its actual owning module, not `models/`).
