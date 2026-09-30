# Algorithm Recommendations

Captured from a codebase survey on 2026-09-14. Not yet implemented — parking lot for future work.

Companion docs: [SENTI_REASONING_ENGINE.md](SENTI_REASONING_ENGINE.md) (the
reasoning protocol items 7-9 below evolved into) and
[FINANCE_ALGORITHM_CATALOG.md](FINANCE_ALGORITHM_CATALOG.md) (survey of
standard finance algorithms vs. what this repo has today).

## Current state (for reference)

Senti's real algorithmic strength today is hand-coded quantitative finance (~766 formulas), plus a thin layer of real ML (MiniLM embeddings + Qdrant, one small PyTorch MLP classifier) and a lot of scaffolding that's currently just LLM prompt-forwarding (the "reasoning solvers": causal, deductive, inductive, legal, mathematical, temporal, etc.) or fully empty (RL, routing, classifiers, rerankers, OCR, speech, translation, vision). No classical graph algorithms exist despite the `knowledge_graph` / `world_model/graph` naming.

## General-purpose additions

1. **Gradient-boosted models (XGBoost/LightGBM)** to replace LLM zero-shot prompting for high-volume classification (intent classification, domain routing) — cheaper, faster, more auditable than a per-request LLM call.
2. **A real statistical forecasting model** (ARIMA/Prophet, or gradient-boosted time-series) — today's "forecasting" is a deterministic scenario replay, not a model fit to historical data, so it can't express uncertainty learned from patterns.
3. **Graph algorithms on the existing knowledge graph** — PageRank/centrality for entity importance, shortest-path and community detection for relationship discovery. The data model already exists; nothing currently traverses it algorithmically (it's a KV/entity store today).
4. **Anomaly detection** (isolation forest, or statistical control charts) for fraud/compliance monitoring — notably absent from a fintech platform this size.
5. **A learned reranker** (cross-encoder) on top of the existing MiniLM embeddings — retrieval today is pure cosine similarity with no second-stage ranking.
6. **A contextual bandit (e.g. LinUCB)** for the still-greenfield capability router — better fit than hardcoded rules or an LLM call per routing decision.

## Senti-specific algorithms (bespoke to this architecture)

These aren't generic ML additions — they're shaped around things only Senti's design actually has.

7. **Formula composition/planning algorithm.** Senti has ~766 independently-verified formulas in a registry (`formula_registry.py` / `formulas_audit.json`), each with its own verification wrapper (see the FEE Engine pattern in `fee_engine.py`). Right now formula selection appears to be direct/manual per call site. A planning algorithm that takes a query, decomposes it into a chain of registry formulas (e.g. compound interest → tax withholding → net payout), and verifies the composed pipeline end-to-end before returning a result would be unique leverage on an asset (a large verified formula library) most fintech platforms don't have. Think of it as a constrained search/planner over a DAG of typed formula inputs/outputs, with the existing verification wrappers as the correctness oracle.

8. **Confidence-weighted multi-solver consensus.** The domain "reasoning solvers" (causal, deductive, inductive, legal, mathematical, temporal, ...) currently each independently forward a prompt to an LLM with no reconciliation between them. Since a domain-relevance classifier already exists (the small PyTorch MLP in `base_classifier.py`), a bespoke arbitration algorithm could run the relevant solvers in parallel and combine their outputs via confidence-weighted voting/consensus (with disagreement flagged for escalation) — turning today's single-solver-per-query design into an ensemble with a formal reconciliation step, instead of relying on picking "the right" solver upfront.

9. **Role-adaptive workspace ranking.** The whole product is one shell that assembles differently per role/department/permission/context (~140 roles). Surfacing which widgets, quick actions, and formulas to show first is currently presumably rule-based. A lightweight per-role/per-session bandit (contextual bandit over widget/action choices, reward = engagement or task completion) tailored to this specific role graph would let the workspace personalize itself over time — genuinely Senti-shaped since it depends on the adaptive-workspace model described in `PRODUCT.md`.

## Next step

Pick one to scope in detail (data requirements, integration points, and a minimal implementation plan) before building.
