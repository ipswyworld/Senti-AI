# CHARTER: compliance/

**Scope:** CDD/EDD onboarding workflow and case management — the real regulatory gap identified for Kenya (CBK/SASRA exposure). Today only PEP fuzzy-matching exists; there is no structured customer due-diligence flow or investigation case management.

**Existing sub-structure** (pre-scaffolded, no implementation yet): `aml/`, `kyc/`, `evidence/`, `watchlist/`, `reporting/`, `audit/` (compliance-specific audit trail, distinct from the root `audit/` Decision Log — this one tracks compliance-decision provenance specifically).

**Canonical decision (Track 0):** `core/api/src/compliance/` (built: `watchlist.rs` PEP fuzzy-matching, `evidence.rs` evidence vault) is the working engine — extend it, do not replace it. This folder is the missing onboarding-workflow and case-management layer on top of that engine. Two sibling folders serve adjacent but distinct scopes: `fee/compliance/` (empty) is regulatory-*capital*/reserve-requirement math (deterministic finance side), and `intelligence/domain_intelligence/compliance/` (empty) is the Superpack knowledge/reasoning corpus for compliance topics — neither belongs here.

**Backlog reference:** `SENTI_TODO.md`, Track 1 [Compliance] #1 (CDD/EDD, HIGH priority — carried forward if not already done) and #2 (case management, MEDIUM).

**Do not build here:** Regulatory-capital math (→ `fee/compliance/`), compliance domain knowledge/RAG corpus (→ `intelligence/domain_intelligence/compliance/`), per-domain agent compliance overrides (→ `agents/compliance/`).
