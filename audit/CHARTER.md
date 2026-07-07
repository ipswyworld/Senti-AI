# CHARTER: audit/

**Scope:** The Decision Log aggregation and query layer — the product-facing feature already stubbed at `core/api/src/api/decision_log.rs`. This is where "why did we do this?" gets answered six months later, per thoughts.md's Decision Log concept.

**Existing sub-structure** (pre-scaffolded, no implementation yet): `logging/` (aggregation of raw audit events), `reconciliation/` (cross-checking audit trails for gaps/tampering), `tamper_evidence/` (cryptographic proof the log hasn't been altered).

**Canonical decision (Track 0):** The raw audit-event *writers* already exist and are built — `agents/base/audit.rs` and `swarms/governance/audit.rs`. This folder does not replace them; it's the aggregation/query/decision-log layer built on top of what they already write. `tamper_evidence/` should consume the existing `core/api/src/security/audit_chain.rs` (already built) rather than reimplementing chain-of-custody.

**Backlog reference:** `SENTI_TODO.md`, Track 0 table ("Audit" cluster). Wired to `decision_log.rs` per Track 2 [Backend] #7.

**Do not build here:** Raw audit-event emission (→ `agents/base/audit.rs`, `swarms/governance/audit.rs`), cryptographic audit-chain signing (→ `core/api/src/security/audit_chain.rs`, already built).
