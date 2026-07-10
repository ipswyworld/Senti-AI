# CHARTER: agents/

**Scope:** The agent fleet — definitions/personas for the full agent catalog (~404 agents total per `SENTI_TODO.md` Track 2 [Backend] #10), plus the shared agent-runtime primitives, hiring/certification lifecycle, and the per-tenant override layer.

**Existing sub-structure** (pre-scaffolded, several pieces already real):
- `security/`, `runtime/`, `registry/` — **built**, real Rust crates (`Cargo.toml` + `src/`). These are the single-agent-scoped implementations; the root-level `security/`, `runtime/`, `registry/` folders are the broader platform-level siblings (see Task 0 cluster resolutions in `SENTI_TODO.md`) — not duplicates, don't merge.
- `base/{audit, confidence, constitution, ethics, governance, identity, kpis, learning, lifecycle, memory, messaging, security, slas, versioning}/` — shared primitives every agent instance is built from.
- `customer/<~30 domains>/` — customer-facing agent categories (accounting, banking, healthcare_finance, insurance, legal, sacco, tax, etc.).
- `team/<~15 domains>/` — Senti's own internal-org agents (engineering, finance, hr, legal, marketing, sales, security, etc.) — distinct from `customer/`, these represent Senti as a company, not Senti serving a customer.
- `executive/{chief_of_staff, coordinator, planner, reviewer}/` — executive-function agents.
- `platform/{cognitive, data, governance, infrastructure, knowledge, learning, memory_fabric, mission, networking, observability, reliability, runtime, security, tool_orchestration}/` — internal platform-operations agents.
- `academy/{certifications, evaluations, graduation, onboarding}/` and `hiring/{certification, deployment, design, testing, training, validation}/` — the meta-layer: agents that hire, train, and certify other agents.
- `retirement/{archive, deprecated, read_only, shadow_mode}/` — agent lifecycle end-states.
- `skills/`, `shared/{capabilities, skills, tools, workers}/` — shared skill/tool modules agents compose from.
- `work_agents/{company_agent, personal_work_agent, team_agents}/` — work-context-specific agent wrappers.
- ~90 flat domain folders (`accounting/`, `aml/`, `banking/`, `tax/`, `treasury/`, etc.) — the actual per-domain agent definition homes.
- `OVERRIDE_LAYER_DESIGN.md` — **done** (Task 0.2): full schema for per-tenant/per-deployment `AgentOverride`, file convention `agents/<domain>/<agent>.override.toml`, narrowing-only safety invariant.

**Canonical decision (Track 0):** `agents/compliance/` is specifically the per-domain override layer for compliance (not a second compliance engine — see `compliance/CHARTER.md`). `agents/security`, `agents/runtime`, `agents/registry` stay exactly as built.

**Backlog reference:** `SENTI_TODO.md`, Track 1 [Backend] #1-2 (tool/worker bindings for Kenya-critical agents first: `tax.*`, `banking.*`, `sacco.*`, `compliance.aml`, `compliance.kyc`), Track 2 [Backend] #10 (bind the remaining ~390 agents, batched by pack, through the Task 0.2 override design).

**Do not build here:** Fleet-level scheduling/pooling/autoscaling (→ `runtime/` root), platform-wide SIEM/SOC/DLP/ABAC (→ `security/` root), the shared Model/Prompt/Capability catalog (→ `registry/` root).
