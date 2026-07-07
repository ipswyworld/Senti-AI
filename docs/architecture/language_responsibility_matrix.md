# Senti Language Responsibility Matrix

**Status:** Frozen per architecture freeze. Changes require the same justification bar as adding a new core subsystem.

## The One Rule
If something must always be correct, Rust owns it. If something is AI/ML, Python owns it. Everything else follows from that.

## Rust — The Deterministic Brain
Owns: API Gateway (core/api/, platform/api/gateway/), Authentication (core/authentication/, platform/authentication/), Authorization (core/authorization/), Swarm Control Plane (swarms/control_plane/), Agent Runtime (agents/runtime/), Scheduler (runtime/scheduler/, core/scheduler/), Workflow Engine (workflows/automation/), Financial Execution Engine (fee/ — entire subsystem), Policy Engine (core/policy_engine/, platform/policy_engine/), Memory Manager (memory/ orchestration), State Manager (core/state_machine/, runtime/state/), Event Engine (events/broker/, producers/, consumers/), Audit Engine (core/auditing/, platform/audit_logs/), Identity (core/identity/, platform/identity_graph/), Permissions (core/authorization/), Billing (platform/billing/, platform/api/billing_hooks/), MCP Gateway client+server (connectors/ai/mcp/), Tool Runtime (brain/shujaa/tool_use/, registry/tools/), Streaming Gateway (platform/api/gateway/streaming/, websocket/), Ledger (core/ledger/, fee/double_entry/), Validation replacing Java (core/validation/), Encryption/Key Management (core/encryption/, platform/secrets/), Synchronization (swarms/control_plane/), Browser-side deterministic compute via WASM (fee/wasm/), CLI (sdk/cli/).

## Python — AI/ML Only
Allowed: model training (ai_lab/fine_tuning/, models/fine_tuning/), inference serving (brain/shujaa/inference/), embeddings (models/embeddings/), OCR, speech (models/speech/), vision (models/vision/, brain/shujaa/perception/vision/), data science/feature engineering (data/feature_store/), RAG indexing (knowledge/rag/), model evaluation (models/evaluation/, ai_lab/evaluations/), Sentinel specialist ML training (sentinel/models/), synthetic data generation (ai_lab/synthetic_data/).
Forbidden: authentication logic, business/tax/loan rules (belongs in FEE), payments processing, ledger writes, permission checks. 
Architectural pattern: Python computes predictions/embeddings/narration and calls Rust for anything authoritative. It may read a payment status to narrate it, never decide whether a payment is authorized.

## TypeScript — Web, Mobile (Phase 1), SDK
senti.ai landing (apps/web/landing/), Personal (apps/web/personal/), Business (apps/web/business/), Institutional (apps/web/institutional/), Senti Control Centre — the internal team/superadmin console (senti_control_centre/), Marketplace (apps/web/marketplace/), Developer portal (apps/web/developer_portal/), React Native Personal (apps/mobile/personal/), React Native Business (apps/mobile/business/), TypeScript SDK (sdk/typescript/), Excel Add-in (connectors/productivity/excel/), Google Sheets Add-in (connectors/productivity/google_sheets/).
Mobile note: React Native is Phase 1. Kotlin/Swift native are deferred, not in current scope.

## WebAssembly — Browser-Side Deterministic Compute
Compiled from Rust. PAYE, VAT, Loan EMI/amortization, budgeting calculators, basic financial ratios, simple simulations — all compile to WASM for browser/Excel add-in/offline mobile use with zero server round-trip. Only formulas simple enough not to need live jurisdiction rule-pack data are initial WASM candidates. Source: fee/wasm/.

## SQL — All Database Layers
PostgreSQL (operational truth), Redis (speed layer only — sessions, caching, rate limiting, never a message backbone), ClickHouse (OLAP analytics warehouse), DuckDB (embedded analytical queries), pgvector (vector extension co-located with relational data), Qdrant (primary vector database at scale), TimescaleDB extension (time-series market data).

## Special-Purpose / Constrained Languages
Go: sdk/go/ ONLY — external developer SDK. All internal Go monitoring daemons ported to Rust. No new internal Go code permitted.
Java: none (retiring) — was validation-service for CBK/SASRA schema validation, replaced by core/validation/ in Rust. Deleted once the Rust replacement passes the same regulatory test vectors.
Google Apps Script: connectors/productivity/google_sheets/ ONLY — required by the Google Sheets platform itself.
Shell/Bash/PowerShell: scripts/, infrastructure/deployment/ — operational tooling only, never application logic.
YAML/HCL: infrastructure/, .github/workflows/, Terraform — declarative infrastructure only.

## Explicitly Rejected Languages
PHP, Ruby, Perl, Lua, Scala, Elixir, Erlang, MATLAB, R, Dart, C/C++ (except possible future custom inference kernels, currently satisfied by Rust), Kotlin and Swift (deferred not rejected — revisit only when native mobile Phase 2 is scheduled).

## Decision Table
- Computes a financial result that must be exactly correct → Rust, fee/
- Trains or serves a neural model → Python, ai_lab/ or models/
- Checks if a user is allowed to do something → Rust, core/authorization/
- Renders a UI component → TypeScript, apps/web/ or apps/mobile/
- Needs to run instantly in browser with no server round-trip → WASM from Rust, fee/wasm/
- Generates embeddings for search → Python, models/embeddings/
- Writes to the ledger → Rust, core/ledger/
- Narrates a result in natural language → Python (Shujaa) reading a Rust-computed result
- Validates a regulatory XML/JSON schema → Rust, core/validation/
- Provisions infrastructure → YAML/HCL, infrastructure/
- External developer's Go integration → Go, sdk/go/ only
- Anything else, unsure → default to Rust if deterministic, Python only if genuinely AI/ML
