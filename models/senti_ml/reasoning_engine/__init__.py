"""
Senti Reasoning Engine (SRE)
============================

Package home for the pieces of the SRE described in SENTI_REASONING_ENGINE.md
that live under models/senti_ml/ (Python). Per that doc's build order, the
first piece built here is the Financial State Engine
(financial_state/) — everything else in the SIE tree (Evidence Graph, Agent
Challenge Loop, Confidence Engine, ...) depends on there being a place to put
an entity's financial reality first.

The Formula Chain Planner (models/senti_ml/tools/formula_chain_planner/) was
built before this package existed and is intentionally left in place, not
moved here — it is untouched by this package and is only imported by it (see
financial_state/demo.py). A future cleanup could relocate it under
reasoning_engine/ as a sibling of financial_state/ once more SRE pieces land,
but that is a rename, not something this change needs to do.
"""
