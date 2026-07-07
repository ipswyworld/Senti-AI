# CHARTER: finance/

**Scope:** Senti Finance — the flagship customer-facing pack. A thin product/orchestration layer that presents the already-built deterministic Finance Core engines as one coherent product, not a reimplementation of ledger/GL/tax logic.

**Existing sub-structure** (pre-scaffolded, no implementation yet): `accounting/`, `banking/`, `bookkeeping/`, `forecasting/`, `insurance/`, `investments/`, `lending/`, `payroll/`, `pensions/`, `remittance/`, `reporting/`, `taxation/`, `treasury/`, `wealth/`.

**Canonical decision (Track 0):** This pack composes, it does not reimplement. The real engines already exist and stay where they are:
- Ledger/GL/budget/payroll/tax math → `fee/` (Rust) and `models/senti_ml/business/` (Python: `gl/engine.py`, `budget_engine.py`, `credit/engine.py`, `treasury/engine.py`, `payroll/engine.py`).
- Tax-jurisdiction math → `fee/jurisdictions/` (built crate).

`finance/<subfolder>/` should be the orchestration/composition code that assembles a coherent "Senti Finance" product experience from those engines — not a parallel accounting engine.

**Backlog reference:** `SENTI_TODO.md`, Track 2 [Backend] #5. Priority HIGH — engines already exist, this is mostly composition work.

**Do not build here:** Ledger/GL/tax calculation logic (→ `fee/`, `models/senti_ml/business/`), per-domain agent knowledge (→ `intelligence/domain_intelligence/finance/`), per-domain agent overrides (→ `agents/finance/`).
