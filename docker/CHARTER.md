# CHARTER: docker/

**Scope:** Per-component containerization — Dockerfiles/build contexts organized by architectural layer, referenced by the root `docker-compose.yml` (which already has real services: `ollama`, `llm_worker`, `embedding_worker`, `rlm_worker`, `intent_worker`, `summary_worker`, `knowledge_worker`, etc., wired earlier this project).

**Existing sub-structure:** `backend/`, `databases/`, `frontend/`, `infrastructure/`, `monitoring/`, `workers/`, plus root-level `Dockerfile.control-plane` and `security-policy.yaml` (both real).

**Canonical decision:** Root `docker-compose.yml`'s `validation_svc` service has a broken build context (Track 1 [DevOps/Security] #5, **MEDIUM**) — check whether the fix belongs in a Dockerfile under `docker/backend/` or wherever that service's build context should point once resolved.

**Backlog reference:** `SENTI_TODO.md`, Track 1 [DevOps/Security] #5 (broken `validation_svc` build context), Track 3 addenda #6 (Helm charts alongside these raw manifests once a second region is committed to).

**Do not build here:** Service orchestration/compose logic itself (→ root `docker-compose.yml`; this folder holds the Dockerfiles it references, not a second compose file).
