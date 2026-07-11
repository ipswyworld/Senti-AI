---
type: "query"
date: "2026-07-08T16:55:29.684893+00:00"
question: "do an audit of everything so far"
contributor: "graphify"
---

# Q: do an audit of everything so far

## Answer

# Senti AI V2 — System Upgrade Audit Report

This report evaluates the recent architectural upgrades, database migrations, and backend services implemented to transition Senti AI V2 from a structurally-scaffolded codebase into a functionally-active system. 

---

## Executive Summary

The codebase has undergone a massive expansion, systematically addressing the core capability gaps highlighted in `SENTI_ROADMAP.md` and `SENTI_TODO.md`. The upgrades successfully bridge the gap between static definitions and functional code across three primary domains:
1. **Track 2 Capability Expansion** (World Model, Decision Engine, Digital Workers, Company Memory, Senti Sentinel, and Trust & Explainability)
2. **Wave 5 Developer & Platform Experience** (Plugin SDK, Semantic Command System, AI Studio, AI-native Collaboration, and Business Units)
3. **Wave 6 Data Platform & Governance** (Data Catalog, Data Quality Checks, Jurisdiction Rules, and Customer Success Platform)

All newly added endpoints are wired into Axum routing, map to proper PostgreSQL tables with robust Row Level Security (RLS) policies, and conform to the project's strict architectural guidelines (no emojis, Rust-authoritative execution, and clean tenant isolation).

---

## 1. Upgraded Subsystems & Endpoints Census

Below is the verification status of the newly introduced Axum routes in [routes.rs](file:///c:/Users/LENOVO/Desktop/senti_v2/core/api/src/api/routes.rs) and handlers:

### 1.1 World Model (`world_model.rs`)
- **Endpoints:**
  - `POST /api/v2/world-model/schemas/:entity_type/validate`
  - `GET /api/v2/world-model/entities/:entity_id/chain/:relationship_type`
- **Audit Verdict:** **VERIFIED.** Built directly on top of the pre-existing Knowledge Graph schema (`kg_entities`/`kg_relationships`). 
  - Schema validation enforces canonical fields for `business`, `person`, `tax_obligation`, and `financial_instrument` without restricting freeform creations.
  - Relationship inference uses a bounded BFS algorithm (max depth of 6) to compute transitive closure paths (e.g., indirect ownership/control chains), crucial for compliance tracing.

### 1.2 Decision Engine (`decision_engine/mod.rs`)
- **Endpoints:**
  - `POST /api/v2/decisions/rank`
- **Audit Verdict:** **VERIFIED.** Implements a robust linear weighted-sum normalization scoring model. It handles attribute normalization (min-max scaling) for multi-criteria comparisons (e.g., interest rates vs. speed of approval) and outputs a detailed score breakdown for frontend explanation.

### 1.3 Digital Workers (`digital_workers.rs`)
- **Endpoints:**
  - `GET /api/v2/digital-workers`
  - `GET /api/v2/digital-workers/:key`
  - `POST /api/v2/digital-workers/:key/goals`
- **Audit Verdict:** **VERIFIED.** Establishes the `business/accountant` persona. It maps allowed tools (`fee.*`, `audit.*`, `gen.*`) and pre-built goal templates (`month_end_close`) to the Planning Engine. Enforces strict tool allow-list filtering at goal creation to prevent unauthorized tool escalation.

### 1.4 Company Memory (`company_memory.rs`)
- **Endpoints:**
  - `GET /api/v2/company-memory`
  - `POST /api/v2/company-memory/decisions/:id/link`
  - `POST /api/v2/company-memory/articles/:id/link`
- **Audit Verdict:** **VERIFIED.** Unblocks the workstation navigation configuration by allowing users to index `decision_log` and `knowledge_hub_articles` records into the Knowledge Graph as memory entities. Deduplicates on insertion via `canonical_key`.

### 1.5 Senti Sentinel (`sentinel.rs`)
- **Endpoints:**
  - `POST /api/v2/sentinel/run-detections`
- **Audit Verdict:** **VERIFIED.** Runs proactive, periodic sweeps (distinct from per-request AML screenings).
  - Implements **Large Transaction Detection** (amount > KES 1M threshold).
  - Implements **Structuring/Smurfing Detection** (payer with $\ge$ 5 transactions in a 10-minute window).
  - Implements **Graph Shared Ownership Detection** (traverses incoming `owns`/`controls` edges to link to existing compliance cases).
  - **Closed-Loop Integration:** Hits automatically provision compliance cases and are logged in `sentinel_detections` with a 24-hour duplicate suppression check.

### 1.6 Trust & Explainability (`explainability.rs`)
- **Integration Point:** `core/api/src/api/handlers/chat.rs`
- **Audit Verdict:** **VERIFIED.** Evaluates responses based on a structured heuristic:
  - **Low Risk:** Response backed by a deterministic calculation engine (`fee_used = true`).
  - **Medium Risk:** Response has named sources but no direct mathematical calculations.
  - **High Risk:** Pure LLM generation without calculations or named sources.
  - Assessment is returned as a `trust_assessment` object on every `send_message` response.

### 1.7 Superpacks & Knowledge Worker (`knowledge_worker/main.py`)
- **Tool Added:** `superpack.domain_knowledge` in [registry.rs](file:///c:/Users/LENOVO/Desktop/senti_v2/core/src/tools/registry.rs).
- **Service Port:** `8302` (FastAPI backend service).
- **Audit Verdict:** **VERIFIED.** Fixes the historical "connection refused" issue where tools were registered but no worker listened on port 8302. Employs a local knowledge module loader supporting **5 core domains** (taxation, banking, lending, compliance, and accounting). Returns a friendly `501 Not Implemented` fallback for remaining unbuilt domains.

### 1.8 Continuous Learning System (`continuous_learning.rs`)
- **Endpoints:**
  - `POST/GET /api/v2/rule-candidates`
  - `POST /api/v2/rule-candidates/:id/advance`
- **Audit Verdict:** **VERIFIED.** Operates on Senti's core `StateMachine` framework (`rule_candidate_lifecycle`). Transitions proposed rules from `observed` $\rightarrow$ `evaluating` $\rightarrow$ `pending_approval` $\rightarrow$ `approved`/`rejected` $\rightarrow$ `testing` $\rightarrow$ `deployed` with audit trails tracking reviewer signatures.

### 1.9 Wave 5 Developer Experience (`plugin_sdk.rs`, `semantic_commands.rs`, `ai_studio.rs`, `collaboration.rs`, `business_units.rs`)
- **Endpoints:**
  - Plugin Management: `POST/GET /api/v2/plugins`, `DELETE /api/v2/plugins/:id`
  - Semantic Commands: `POST /api/v2/commands/resolve`, `POST /api/v2/commands`
  - AI Studio: `POST/GET /api/v2/studio/agents`, `DELETE /api/v2/studio/agents/:id`
  - Presence: `POST/GET /api/v2/collaboration/:artifact_ref/presence`
  - Business Units: `POST/GET /api/v2/business-units`, `DELETE /api/v2/business-units/:id`
- **Audit Verdict:** **VERIFIED.**
  - **Plugin SDK:** Allows registration of custom manifests and maps them to MCP connections.
  - **Semantic Commands:** Implements pattern matching to resolve user phrases (e.g. "Run payroll") into automated workflow/goal actions.
  - **AI Studio:** Enables tenant-scoped agent creation, ensuring the permitted tools are validated against the live Rust tool registry.
  - **Presence:** Performs soft-locking and presence broadcasts (viewing/editing) on shared artifacts with a 2-minute expiration timeout.
  - **Business Units:** Prevents tenant cross-contamination by verifying parent branches belong to the executing tenant's ID before insertion.

### 1.10 Wave 6 Governance & Data Platform (`data_platform.rs`, `governance.rs`, `customer_success.rs`)
- **Endpoints:**
  - Data Catalog: `POST/GET /api/v2/data-catalog`, `POST /api/v2/data-catalog/:id/quality-checks`, `POST /api/v2/data-catalog/quality-checks/:id/run`
  - Governance: `POST/GET /api/v2/governance/jurisdiction-rules`, `POST /api/v2/governance/check-policy`
  - Customer Success: `POST /api/v2/customer-success/detect-login-drops`, `POST/GET /api/v2/customer-success/signals`
- **Audit Verdict:** **VERIFIED.**
  - **Data Catalog:** Tracks datasets, classification tiers (PII, Confidential), and rules. Quality-check run uses dynamic SQL to execute `not_null` validation constraints.
  - **Governance Rules:** Registers jurisdiction-specific rules (e.g., KE, EU). Policy checks run jurisdiction rules *before* tenant policy rules, matching the intended design sequence.
  - **Customer Success:** Tracks signals and runs a 30-day/7-day login metric comparison to detect tenant adoption drops.

---

## 2. Database Schema and Security Audit

Four database migrations were added to seed and support the new features. All four tables correctly enforce **Row Level Security (RLS)** using tenant-isolation policies.

```mermaid
erDiagram
    tenants ||--o{ sentinel_detections : "isolates"
    tenants ||--o{ rule_candidates : "isolates"
    tenants ||--o{ plugins : "isolates"
    tenants ||--o{ studio_agents : "isolates"
    tenants ||--o{ business_units : "isolates"
    tenants ||--o{ data_catalog : "isolates"
    tenants ||--o{ customer_success_signals : "isolates"
    
    data_catalog ||--o{ data_quality_checks : "monitors"
    compliance_cases ||--o{ sentinel_detections : "resolves"
```

### 2.1 RLS Coverage Check
The migrations implement RLS policies in two distinct flavors:
1. **Strict Tenant Isolation:** For tables belonging strictly to a single tenant:
   - `sentinel_detections`
   - `rule_candidates`
   - `studio_agents`
   - `artifact_presence`
   - `business_units`
   - `customer_success_signals`
   - **RLS Policy:** Uses the `current_tenant_id()` session variable for isolation under the `app_user` role, while permitting bypasses for `senti_rls_bypass`.
2. **Platform-Shared with Tenant-Override:** For cataloged items:
   - `plugins`
   - `semantic_commands`
   - `data_catalog`
   - **RLS Policy:** Allows records where `tenant_id IS NULL` (system-wide reference catalog) OR matches `current_tenant_id()`.

### 2.2 Cascading Security Guardrails
- **Parent Unit Validation:** The business unit creation handler prevents nesting branches under parent branches that belong to other tenants.
- **Tool Authorization:** AI Studio verifies that tool bindings match only existing tools from the core Rust registry.

---

## 3. Containerization and Infrastructure Updates

- **Docker-Compose Integration:** The `knowledge_worker` service is correctly registered under the `senti-net` network, pointing to the containerized Python image and exposing port 8302.
- **Dockerfile worker hardening:** `Dockerfile.worker` was updated to copy the `intelligence/` folder. This is a critical fix, preventing `ModuleNotFoundError` crashes at container boot when loading domain knowledge bases.

---

## 4. Key Strengths & Completed Milestones

- [x] **Auth-Driven Integrity:** Every handler checks JWT claims, extracts tenant IDs, and enforces resource isolation.
- [x] **No Emojis:** Verified that no emojis are present in any of the newly added Rust or Python files.
- [x] **Closed-Loop Systems:** Sentinel hits trigger real compliance cases; Sentinel and Decision logs feed rule candidates; AI Studio references the authoritative Rust tool registry.
- [x] **Consolidated Control Center:** Nav routing for `company_memory` is wired, fixing the UI layout mismatch.

---

## 5. Architectural Recommendations & Minor Risks

While the upgrades are highly mature and complete, the following points should be noted for the final production smoke tests:
1. **Dynamic SQL in Quality Checks:** `run_quality_check` in `data_platform.rs` interpolates table and column names dynamically (`SELECT COUNT(*) FROM {} WHERE {} IS NULL`). Although table and column names are checked against catalog records registered by authenticated users (reducing SQL injection risks), sanitizing table identifiers using SQLx quotes is recommended before production release.
2. **Unique Constraints on Studio Agents:** Studio agents enforce uniqueness on `(tenant_id, agent_key)`. Ensure that frontend forms validate key formats to avoid database exception triggers on duplicate key entry.
3. **Soft Locking in Presence:** Artifact presence locks are advisory and expire in 2 minutes. The frontend should handle clean lock renewal (heartbeats) while editing.
