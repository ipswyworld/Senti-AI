# CHARTER: fee/ (Formula Execution Engine)

**Scope:** Senti's deterministic financial-math library — the one folder in this document that is a real, actively-developed Rust crate, not scaffolding. Has its own `Cargo.toml`, `EXPANSION_PROGRESS.md`, and `RESTRUCTURE_INVENTORY.md`.

**Existing sub-structure** (mix of built and in-progress):
- `engine/`, `dsl/{definitions, tests}/`, `registry/` — **built** (registry confirmed in Track 0 — the shared formula/unit registry, indexed by `registry/` root, not duplicated there).
- `formulas/<~50 domains>/` — accounting, actuarial, banking, banking_risk, crypto, insurance, investments, islamic_finance, lending, pensions, personal_finance, real_estate, taxation, treasury, valuation, venture_capital, and more — the financial-formula catalog itself.
- `compute_engines/{accounting, banking_risk, crypto, insurance, investments, loan, markets, payroll, tax, treasury}_engine/` — domain-specific computation engines built on top of `formulas/`.
- `jurisdictions/{africa, ethiopia, global, kenya, nigeria, rwanda, south_africa, tanzania, uganda}/` — tax/statutory math per country. **Partial** (Kenya furthest along per Track 0). Distinct from the `jurisdictions/` root folder (legal/regulatory rule packs) — see that charter.
- `compliance/` — regulatory-*capital math* specifically (e.g. Basel-style capital adequacy calculations), distinct from both `core/api/src/compliance/` (AML/KYC evidence vault) and `compliance/` root (CDD/EDD case management).
- Infra layer: `cache/{l1,l2}/`, `memory_pools/`, `parallel_execution/`, `precision/`, `rounding/`, `simd_math/`, `units_engine/`, `validators/`, `version_manager/`, `wasm/{src,www}/` (browser/edge compilation target), `audit_engine/`, `benchmark_profiler/`, `compute_graph_builder/`, `double_entry/` (real bookkeeping primitives), `explanation_layer/` (the "show your work" layer), `rule_packs/`, `calculators/`.

**Canonical decision (Task 0 Compliance cluster):** `fee/jurisdictions/` = tax/statutory math, keep and extend per new country (Track 3). `fee/compliance/` = regulatory-capital math only. `fee/registry/` stays as the built formula/unit registry.

**Backlog reference:** `SENTI_TODO.md` Task 0 Compliance cluster resolution, Track 3 jurisdiction rule packs.

**Do not build here:** AML/KYC evidence vault (→ `core/api/src/compliance/`), CDD/EDD case management (→ `compliance/` root), legal/regulatory (non-math) rule packs (→ `jurisdictions/` root).
