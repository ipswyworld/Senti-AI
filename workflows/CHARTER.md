# CHARTER: workflows/ (root)

**Scope:** The Automation & Workflow Engine — real cross-system business workflows (invoice→OCR→categorize→approval→post→pay→notify→archive), not just individual agent calls. Built on explicit `state_machine`, `transaction_manager`, `command_processor`, and `event_processor` modules in `core/`.

**Existing sub-structure** (pre-scaffolded, no implementation yet): `automation/`, `approvals/`, `scheduled/`, `templates/`, plus tier-specific applications `personal/`, `business/`, `institutional/`, and `marketplace/` (for sharing/installing workflow templates — ties to the Plugin SDK).

**Canonical decision (Track 0):** add `sagas/` as an explicit sub-component (saga pattern for distributed transactions — genuinely useful given the Kafka event-driven architecture already in place) when this folder gets built out; wasn't in the original scaffold but belongs here per the Part 3 notes.

**Backlog reference:** `SENTI_TODO.md`, Track 2 [AI/LLM Infrastructure] #6. Priority HIGH. Dependency: Track 1 tool-calling.

**Do not build here:** Long-running goal decomposition (→ `planning/` — a workflow executes a concrete process; the Planning Engine decides what process is needed).
