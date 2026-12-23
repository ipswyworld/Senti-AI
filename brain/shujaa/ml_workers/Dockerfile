# Generic Dockerfile for every worker in this directory (llm/embedding/rlm/
# intent/summary). WORKER_MODULE env var determines which one starts —
# mirrors the ENTRYPOINT_MODULE pattern already used by
# models/senti_ml/Dockerfile.worker, kept consistent rather than inventing a
# second convention for a second family of Python workers.
#
# Build context must be the repo root (same as every other service in
# docker-compose.yml), because contracts.py and model_backends/ need to be
# copied alongside whichever worker script runs — they're same-directory
# imports (`from contracts import ...`, `from model_backends import ...`),
# not a separate installed package.

FROM python:3.11-slim-bookworm AS builder
WORKDIR /build

RUN apt-get update && apt-get install -y --no-install-recommends \
    gcc g++ pkg-config \
    && rm -rf /var/lib/apt/lists/*

COPY brain/shujaa/ml_workers/requirements.txt .
# PyPI read timeouts were failing CI image builds (pip default: 15 s, 5 retries).
RUN pip install --no-cache-dir --timeout 120 --retries 10 --target=/install -r requirements.txt

# -- Runtime stage ---------------------------------------------------------
FROM python:3.11-slim-bookworm AS runtime

RUN apt-get update && apt-get install -y --no-install-recommends \
    curl \
    && rm -rf /var/lib/apt/lists/*

RUN groupadd -r shujaa --gid=1003 \
    && useradd -r -g shujaa --uid=1003 --no-create-home --shell=/sbin/nologin shujaa

COPY --from=builder /install /usr/local/lib/python3.11/site-packages/

WORKDIR /app
COPY brain/shujaa/ml_workers/ ./

# Fact-Handle Protocol (fhp_bridge.py, used by llm_worker's /narrate and /fhp/render): the renderer, handles and
# replay records, the shared statutory rule files they bind figures to, and the SMS length rules. Only these files:
# the rest of senti_ml is not needed and is not copied. All stdlib; no extra requirements.
COPY models/senti_ml/__init__.py                      ./senti_ml/__init__.py
COPY models/senti_ml/reasoning_engine/                ./senti_ml/reasoning_engine/
COPY models/senti_ml/tools/__init__.py                ./senti_ml/tools/__init__.py
COPY models/senti_ml/tools/formulas/__init__.py       ./senti_ml/tools/formulas/__init__.py
COPY models/senti_ml/tools/formulas/rule_versions.py  ./senti_ml/tools/formulas/rule_versions.py
COPY fee/jurisdictions/                               ./fee/jurisdictions/
COPY channels/sms/                                    ./channels/sms/
# R-5 Agent Challenge Loop (challenge_bridge.py): the specialist agents' system prompts.
COPY registry/prompts/                                ./registry/prompts/

RUN chown -R shujaa:shujaa /app && chmod -R 550 /app
USER shujaa

ENV PYTHONUNBUFFERED=1 \
    PYTHONDONTWRITEBYTECODE=1 \
    PYTHONPATH=/app \
    PORT=8100 \
    WORKER_MODULE=llm_worker

HEALTHCHECK --interval=20s --timeout=5s --start-period=25s --retries=3 \
    CMD curl -sf http://localhost:${PORT}/health || exit 1

EXPOSE ${PORT}
CMD ["sh", "-c", "python -m uvicorn ${WORKER_MODULE}:app --host 0.0.0.0 --port ${PORT} --workers 1"]
