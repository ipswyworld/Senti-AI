# CHARTER: compliance/

**Scope:** CDD/EDD onboarding workflow and case management — the real regulatory gap identified for Kenya (CBK/SASRA exposure). Today only PEP fuzzy-matching exists; there is no structured customer due-diligence flow or investigation case management.

**Existing sub-structure** (pre-scaffolded, no implementation yet): `aml/`, `kyc/`, `evidence/`, `watchlist/`, `reporting/`, `audit/` (compliance-specific audit trail, distinct from the root `audit/` Decision Log — this one tracks compliance-decision provenance specifically).

**Canonical decision (Track 0):** `core/api/src/compliance/` (built: `watchlist.rs` PEP fuzzy-matching, `onboarding.rs` CDD/EDD, `case_management.rs` case lifecycle, `retention.rs` retention execution, `evidence.rs` evidence vault) is the working engine — extend it, do not replace it. This folder is the missing onboarding-workflow and case-management layer on top of that engine. Two sibling folders serve adjacent but distinct scopes: `fee/compliance/` (empty) is regulatory-*capital*/reserve-requirement math (deterministic finance side), and `intelligence/domain_intelligence/compliance/` (empty) is the Superpack knowledge/reasoning corpus for compliance topics — neither belongs here.

**Correction (Layer 13, task #165):** this CHARTER previously claimed `evidence.rs` was already "built" alongside `watchlist.rs`. Verified false by direct read: it was a 3-line stub (`pub fn stub() {}`), never wired into `mod.rs`'s re-exports, never called from anywhere — while the real `evidence_vault` table (real schema, real read endpoint at `admin::list_evidence_vault`) had no write path anywhere in the codebase. Fixed same pass: `evidence.rs` now has real `upload_evidence`/`verify_evidence`/`list_case_evidence`/`list_expiring_evidence` handlers, plus a new `case_id` column (`migrations/20250101000056_evidence_vault_case_link.sql`) linking evidence to `compliance_cases`. This note stays as a record that the CHARTER's own claim was once wrong — not just the code.

**Backlog reference:** `SENTI_TODO.md`, Track 1 [Compliance] #1 (CDD/EDD, HIGH priority — carried forward if not already done) and #2 (case management, MEDIUM).

**Do not build here:** Regulatory-capital math (→ `fee/compliance/`), compliance domain knowledge/RAG corpus (→ `intelligence/domain_intelligence/compliance/`), per-domain agent compliance overrides (→ `agents/compliance/`).
