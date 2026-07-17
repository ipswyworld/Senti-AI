# CHARTER: tests/

**Scope:** Cross-cutting test suites that span multiple services/crates — not a place for unit tests scoped to a single module (those stay colocated with their code, e.g. `fee/tests/`, `sdk/rust/tests/`).

**Existing sub-structure:** `acceptance/`, `chaos/` (chaos engineering / resilience testing), `integration/`, `load/`, `performance/`, `regression/`, `security/`, `ui/`, `unit/` — still empty, correctly deferred per the scope note above. `contract/` — real, built (Final Remediation Part 10, task #128, 2026-07-17): `tests/contract/validate.py` (a real, minimal, hand-rolled JSON-shape validator - no new `jsonschema` dependency), `tests/contract/schemas/*.schema.json` (8 real API contracts, each naming the exact Rust struct + file + endpoint it describes), `tests/contract/fixtures/*.json` (matching real example payloads), and `tests/contract/run_contract_tests.py` (a real, runnable-today test runner - `python3 tests/contract/run_contract_tests.py` - including a real negative-case check proving the validator actually rejects a broken fixture, not just always passing). Honest scope: validates fixtures against schemas today (no live server/Postgres reachable to test against); wiring the same `validate()` against live HTTP responses is a real, separate, straightforward follow-up once a server is reachable.

**Canonical decision:** `SENTI_TODO.md`'s addenda calls out `tests/contract/` as new, real work. Given how API-heavy and multi-service this architecture is, a schema/contract break between two internal services is a plausible real failure mode, not a speculative one.

**Backlog reference:** `SENTI_TODO.md`, Track 3 addenda #4 (contract testing, **MEDIUM**).

**Do not build here:** Module-scoped unit tests (→ colocate with the module's own code).
