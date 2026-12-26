# The boot-gap fix: a real Dockerfile for brain/shujaa's cognitive layer
# (cognitive_core, api, planning, world_model, memory_bridge, reasoning,
# narration, perception, reflection, truth_validation, safety,
# personalities, prompting, prompts, templates, self_model, policy,
# tool_use, adapters, configuration, evaluation, checkpoints, runtime,
# tokenizer - ~24 real, previously-never-served modules from Phases 1-6).
# None of these had a Dockerfile before this file - only
# brain/shujaa/ml_workers/ (llm/intent/rlm/summary/embedding) was ever an
# actually-running service. Mirrors ml_workers/Dockerfile's structure
# (multi-stage, non-root runtime user, curl-based healthcheck) for
# consistency rather than inventing a second convention.
#
# Build context must be the repo root, same as every other service in
# docker-compose.yml - every brain/shujaa/*/ module (except ml_workers/,
# excluded below) is a flat sibling import
# (`import memory_bridge`, `import cognitive_core`, ...), not an
# installed package, so the whole tree needs to land at the same
# PYTHONPATH root.

FROM python:3.11-slim-bookworm AS builder
WORKDIR /build

RUN apt-get update && apt-get install -y --no-install-recommends \
    gcc g++ pkg-config \
    && rm -rf /var/lib/apt/lists/*

COPY brain/shujaa/api/requirements.txt .
# PyPI read timeouts were failing CI image builds (pip default: 15 s, 5 retries).
RUN pip install --no-cache-dir --timeout 120 --retries 10 --target=/install -r requirements.txt

# -- Runtime stage ---------------------------------------------------------
FROM python:3.11-slim-bookworm AS runtime

RUN apt-get update && apt-get install -y --no-install-recommends \
    curl \
    && rm -rf /var/lib/apt/lists/*

RUN groupadd -r shujaa --gid=1004 \
    && useradd -r -g shujaa --uid=1004 --no-create-home --shell=/sbin/nologin shujaa

COPY --from=builder /install /usr/local/lib/python3.11/site-packages/

WORKDIR /app
# Whole brain/shujaa/ tree (every module is a flat sibling import), then
# drop ml_workers/ - it's a distinct deployed service with its own
# Dockerfile/requirements (qdrant-client, sentence-transformers, redis)
# this process never imports.
COPY brain/shujaa/ ./
RUN rm -rf ./ml_workers

# Final Remediation Part 2 (task #158): server.py's new /packs/marketplace/*
# endpoints import `packs.pack_common`/`packs.marketplace.manager` (real,
# repo-root packages, confirmed by reading them in full - a working
# PackMarketplaceManager with zero HTTP callers until this fix). Same
# "build context is the repo root" reasoning as this file's own header
# comment - packs/ needs to land under /app for `import packs.x` to
# resolve, since PYTHONPATH=/app below. No __init__.py needed at packs/
# root - Python 3.3+ implicit namespace packages handle this.
COPY packs/ ./packs/

RUN chown -R shujaa:shujaa /app && chmod -R 550 /app
USER shujaa

ENV PYTHONUNBUFFERED=1 \
    PYTHONDONTWRITEBYTECODE=1 \
    PYTHONPATH=/app \
    PORT=8110

HEALTHCHECK --interval=20s --timeout=5s --start-period=25s --retries=3 \
    CMD curl -sf http://localhost:${PORT}/health || exit 1

EXPOSE ${PORT}
CMD ["sh", "-c", "python -m uvicorn api.server:app --host 0.0.0.0 --port ${PORT} --workers 1"]
