# CHARTER: connectors/

**Scope:** External system integration — organized by business domain (banking/crm/erp/hr), not by connection type. **Confirmed** (see `SENTI_TODO.md`'s "Noted, not acted on" section): domain-based mapping to business capability is deliberate, not changing to a type-based layout.

**Existing sub-structure:**
- `ai/{anthropic, gemini, generic_llm, mcp, openai}/` — LLM provider connectors. `ai/mcp/{registry, server, discovery, permissions, quotas, caching, authentication, health, versioning, audit}/` is the **MCP Layer completion** (Track 2 [AI/LLM Infrastructure] #14, **HIGH**) — all empty despite "MCP Client: Built" elsewhere; without these, no third-party MCP connector can register or be discovered. Blocks the Plugin SDK (`sdk/`).
- `banking/{absa, cooperative, dtb, equity_jenga, generic, kcb, ncba, standard_chartered}/` — `equity_jenga` is the one working bank connector today (Track 1 [Backend] #4 asks for a second beyond it).
- `payments/{mpesa, paypal, stripe}/` — `mpesa` is where Track 1's M-Pesa hardening (C2B validation/confirmation callbacks, STK timeout/reversal, idempotent reconciliation) lands.
- `crm/{hubspot, salesforce, zoho}/`, `erp/{odoo, quickbooks, sage, zoho}/`, `enterprise/{dynamics, oracle, sap}/`, `communication/{slack, teams, telegram, whatsapp}/`, `productivity/{dropbox, excel, google_drive, google_sheets, notion, onedrive, sharepoint}/`, `project_management/{asana, github, gitlab, jira, trello}/`, `cloud/{gcs, s3}/`.
- `external_data/{business_registry, credit_bureau, exchange_rates, geospatial, government, maps, news, payment_providers, weather}/` — third-party data feeds distinct from the AI/banking/CRM integrations above.
- `hr/`, `developer/`, `marketplace/`, `ml_integrations/erp/` (has a stale `__pycache__` — something ran here before, worth checking what).

**Canonical decision:** MCP completion is the near-term priority — it's the shared substrate `sdk/` (Plugin SDK) and `registry/` root (connector_registry) both depend on before any third-party connector story is real.

**Backlog reference:** `SENTI_TODO.md`, Track 1 [Backend] #3-4 (M-Pesa hardening, second bank connector), Track 2 [AI/LLM Infrastructure] #14 (MCP, HIGH, blocks Plugin SDK), [Backend] #18 (Markets integration layer — blocked on MCP).

**Do not build here:** Connector *catalog/discovery metadata* (→ `registry/` root's connector_registry), the Plugin SDK client libraries themselves (→ `sdk/`; this folder is what SDK-built plugins register through via MCP).
