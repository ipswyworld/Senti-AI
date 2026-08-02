# Hallucination Detection, Drift Detection, Continuous Training, HITL — DESIGN-ONLY

Per Phase 5 of `nested-swimming-milner.md`: these four are each substantial
enough to be their own future planning session, not a line item folded
into this build pass. Flagged here as the next major initiative after
this plan lands, with what already exists (so the next pass doesn't
start from zero) and what a real first slice of each would need.

## What already exists that these would build on

- **Trust & Explainability Layer** (Track 2 AI/LLM #52, built) — the real
  foundation a hallucination detector would sit on top of; check its
  current scope before scoping new work here.
- **`truth_validation/`** (Phase 3 #22, built) — a real numeric-consistency
  checker. This is adjacent to hallucination detection but narrower
  (checks numbers agree, not that claims are grounded) — a real
  hallucination detector is a distinct, larger scope.
- **AI Cost Tracker** (Phase 2, built) — `ai_token_totals_by_model()` and
  the `AI_TOKENS_TOTAL` Prometheus metric already give per-model,
  per-tenant usage visibility, which a drift-detection pass would need as
  an input (comparing model behavior across time requires knowing which
  model version served which request).
- **Continuous Learning System** (Track 2 AI/LLM #60, built) — "operational
  rules" scope (learning from operational feedback like tool-call
  success/failure), not model retraining. Distinct from "continuous
  training" below — don't conflate the two when scoping.

## Hallucination Detection

**What it would add**: a real check that a model's factual claims are
grounded in retrieved context/tool output, not fabricated — distinct from
`truth_validation/`'s narrower numeric-consistency check.

**A real first slice would need**: a labeled evaluation set of known
hallucination cases (none exists yet — Track 4's dataset work is training
data, not an eval set for this specific purpose), and a decision on
detection approach (a second LLM-as-judge call, a retrieval-grounding
check comparing claims against `world_model`/RAG context, or both).

**Trigger**: a measured hallucination rate from real production traffic
that's actually a problem — building a detector before there's a baseline
rate to compare against means tuning it blind.

## Drift Detection

**What it would add**: tracking whether a model's real-world output
quality is degrading over time (data drift, concept drift, or a silent
provider-side model swap changing behavior).

**A real first slice would need**: a stable set of canary
prompts/expected-answer pairs run on a schedule against production
traffic, with a defined "quality" metric to track over time — this is
where `evaluation/` (Phase 1, built) becomes directly reusable rather
than needing something new.

**Trigger**: running multiple model versions or providers in production
long enough that drift is a real risk (single-model, single-provider
deployments have less to drift against).

## Continuous Training

**What it would add**: a real pipeline that retrains/fine-tunes a model
from production feedback signals (not the operational-rules learning
Continuous Learning System already does).

**A real first slice would need**: Track 4's CPT→SFT→DPO curriculum
(tasks #118-123, still pending) to be running and stable first — continuous
training from production data is the step after a working training
pipeline exists, not a parallel effort to build alongside it.

**Trigger**: Track 4's curriculum reaching a stable, repeatable state.

## Human-in-the-Loop (HITL) Workflows

**What it would add**: a formal escalation path where a model defers to a
human reviewer for specific decision classes (high-value transactions,
low-confidence classifications, compliance edge cases) — distinct from
the existing `approvals` module (Track 2 Backend, built), which is
workflow-approval (a human approves an action already decided), not
model-uncertainty-triggered review (a human resolves something the model
itself flagged as uncertain).

**A real first slice would need**: a confidence/uncertainty signal from
the model worth routing on (this is itself downstream of the Trust &
Explainability Layer's real scope — check what confidence signals it
already exposes before building a new one), and a real reviewer queue/UI
(the Control Centre's existing `ReviewQueue.tsx` and staged/preview
approval flow, task #223, are the closest existing pattern to extend
rather than duplicate).

**Trigger**: a specific decision class where a wrong model decision has
high enough real-world cost to justify the review latency (e.g. large
loan disbursements, AML case escalation) — HITL as a blanket policy
everywhere would defeat the point of automation; it only pays off scoped
to genuinely high-stakes decisions.

## Why these are grouped

All four are measurement-and-feedback capabilities that depend on
production traffic and real usage data to build correctly — building any
of them now, without that data, means guessing at thresholds and
evaluation criteria instead of grounding them in real behavior. This is
the same discipline as `docs/architecture/sharding_strategy.md`'s
trigger-condition approach, applied to ML-ops rather than infra scaling.
