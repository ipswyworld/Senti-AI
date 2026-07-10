# CHARTER: tests/

**Scope:** Cross-cutting test suites that span multiple services/crates — not a place for unit tests scoped to a single module (those stay colocated with their code, e.g. `fee/tests/`, `sdk/rust/tests/`).

**Existing sub-structure** (fully empty): `acceptance/`, `chaos/` (chaos engineering / resilience testing), `integration/`, `load/`, `performance/`, `regression/`, `security/`, `ui/`, `unit/` (cross-cutting only, per the scope note above — not a catch-all for every module's unit tests).

**Canonical decision:** `SENTI_TODO.md`'s addenda calls out `tests/contract/` as new, real work — it doesn't exist yet as a subfolder here (add it when contract-testing work actually starts). Given how API-heavy and multi-service this architecture is, a schema/contract break between two internal services is a plausible real failure mode, not a speculative one.

**Backlog reference:** `SENTI_TODO.md`, Track 3 addenda #4 (contract testing, **MEDIUM**).

**Do not build here:** Module-scoped unit tests (→ colocate with the module's own code).
