# CHARTER: digital_workers/

**Scope:** Digital Workers — the Personal Work Agent concept, organized by customer tier rather than generically: `personal/`, `business/`, `institutional/` sub-tiers, each with named role-specific workers.

**Existing sub-structure** (pre-scaffolded, no implementation yet): `personal/`, `business/`, `institutional/`, plus shared plumbing `shared/`, `memory/`, `scheduling/`, `reporting/`, `objectives/`, `monitoring/`, `api/`. Per the Part 3 tree notes, the intended named workers are: personal (finance_assistant, budgeting, reminders, planning, concierge), business (accountant, bookkeeper, payroll_officer, finance_manager, procurement_officer, inventory_manager, hr_assistant, customer_support, sales_assistant, compliance_officer, operations_manager), institutional (risk_officer, aml_officer, fraud_analyst, auditor, regulator, treasury_officer, investment_officer, credit_officer, portfolio_manager, executive_assistant).

**Canonical decision (Track 0):** this is a thin persona/config layer over the same agent runtime, tool-binding, and memory infrastructure being built in Track 1/Track 2 — **not** a second agent system. Sequence after Track 1's tool-binding pattern is established. Worth deciding whether this and the 140-role catalog in `senti_control_centre/src/lib/roles.ts` end up being one source of truth rather than two catalogs that drift apart (the way `roles.ts` and `workstations.ts` already did).

**Backlog reference:** `SENTI_TODO.md`, Track 2 [Backend] #22-25. Priority MEDIUM.

**Do not build here:** A parallel agent execution engine (→ `agents/runtime/` + `runtime/` root, use the Agent Runtime Platform).
