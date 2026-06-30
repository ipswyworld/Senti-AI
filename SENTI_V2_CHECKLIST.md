<!-- Save this as SENTI_V2_CHECKLIST.md and update it after every session -->
<!-- Use this prompt at the start of every new chat: -->
<!--                                                 -->
<!-- "I am building Senti AI V2. Here is the        -->
<!-- complete project checklist. Resume from where  -->
<!-- we left off based on the status below."        -->

# SENTI AI V2 — MASTER PROJECT CHECKLIST

**Vision:** Africa's financial intelligence platform with global reach.
**Stack:** Rust (Axum/Tokio) | Python (FastAPI) | React/TypeScript | PostgreSQL + Redis + Qdrant + ClickHouse + Kafka (KRaft)
**Model:** Senti-Shujaa V2 (Qwen2.5-1.5B + LoRA, trained on Kaggle T4x2 via Unsloth)
**Deploy target:** GCP — absolute last step

---

## PORTS IN USE
| Port | Service |
|------|---------|
| 8000 | Rust control plane (Axum) |
| 8300 | FEE engine (Python) |
| 8306 | DuckDuckGo search worker |
| 8311 | Currency worker (CBK + fallback) |
| 8312 | M-Pesa Daraja worker |
| 8313 | Subscription intelligence |
| 8314 | Scheduled jobs worker |
| 8315 | Global markets data worker |
| 8316 | (reserved — was MCP superpack, repurposed) |
| 8317 | Bank statement import worker |
| 8318 | ERP connector worker |

---

## ARCHITECTURE RULES (never override)
- [ ] FEE engine is always authoritative over ML for financial calculations
- [ ] Kafka for event sourcing only — Redis is speed layer (sessions, cache, rate limiting)
- [ ] Intent lives in core/src/types.rs to avoid circular dependencies
- [ ] GCP deployment is ALWAYS last — no cloud work until fully battle-tested locally
- [ ] Senti Markets is GLOBAL (yfinance, 60+ exchanges) — Africa's Bloomberg
- [x] MCP: Senti AI CONNECTS TO external MCP servers — it is an MCP CLIENT, not an MCP server
- [x] Marketplace is a standalone screen with 8 sections — accessible from all 3 web apps
- [ ] Tier access is CUMULATIVE: Institutional includes Business includes Personal
- [ ] ICT admin controls ALL institutional portal configuration — end users cannot modify their portal
- [ ] No emojis anywhere in code, UI, comments, strings, or logs
- [ ] No Bloomberg connectivity

---

## PHASE COMPLETION STATUS

### INFRASTRUCTURE
- [x] Rust workspace (Axum/Tokio) with monorepo structure
- [x] PostgreSQL primary database with connection pooling (sqlx)
- [x] Redis cache + rate limiting + session store
- [x] Qdrant vector store (for RAG and semantic memory)
- [x] ClickHouse OLAP analytics sink
- [x] Kafka (12 topics, KRaft mode — no ZooKeeper)
- [x] Circuit breakers on all external service calls
- [x] Prometheus metrics + Grafana dashboards
- [x] Health check endpoints on all services
- [x] Secrets manager integration (replace .env secrets)
- [x] GCS/S3 object storage abstraction layer
- [ ] CDN (GCP Cloud CDN)
- [ ] WAF + DDoS (GCP Cloud Armor)
- [ ] Load balancer with health probes
- [ ] Auto-scaling configuration
- [x] Blue-green deployment setup

### AUTHENTICATION AND IDENTITY
- [x] JWT (access + refresh tokens)
- [x] WebAuthn passkeys (FIDO2)
- [x] OIDC/OAuth2 (SSO federation)
- [x] Step-up authentication (biometric gate for high-value actions)
- [x] Session management (absolute timeout, idle timeout, rotation)
- [x] Session revocation on logout and risk events
- [x] RBAC (role-based access control)
- [x] TBAC (tier-based access control)
- [x] User profiles (PII-free, SHA-256 hashed)
- [x] Channel identity linking (Telegram, WhatsApp, SMS, email)
- [x] Telegram auth endpoints (register/login via Telegram ID)
- [ ] Step-up auth config per tenant (ICT admin configurable)
- [x] Session audit trail table populated

### TENANT AND ORGANIZATION
- [x] Tenant management (tenant_id, tier, policy_pack)
- [x] Multi-party approval workflows
- [x] Capability registry
- [x] Admin hierarchy (superadmin → tenant admin → user)
- [x] Policy packs (tenant-specific compliance configuration)
- [x] Tenant branding (logo, colors, subdomain, custom domain)
- [x] Portal configurations (ICT admin portal builder)
- [x] User portal assignments (user → portal config mapping)
- [x] Tenant custom roles (ICT admin defines role labels)
- [x] ICT admin audit log (every config change logged)
- [ ] Dashboard configurations (saved BI dashboards per user/tenant)

### FINANCIAL ENGINE (FEE)
- [x] 659 Kenya/Africa financial formulas
- [x] 2025 Kenya tax rates (PAYE bands, NSSF, SHA 2.75%, Housing Levy 1.5%)
- [x] PAYE calculation (full statutory deductions)
- [x] EMI calculation (with amortization schedule)
- [x] PAR calculation (Portfolio at Risk, SASRA thresholds)
- [x] VAT calculation (16%, inclusive/exclusive)
- [x] TOT (Turnover Tax, 1%, KES 1M-50M threshold)
- [x] SHA (Social Health Authority, 2.75%)
- [x] Housing Levy (1.5% employee + employer)
- [x] NSSF (tiered contribution)
- [x] Currency conversion (180 ISO 4217, CBK primary)
- [x] FEE calculation log (persist every calculation for audit)
- [x] Formula version tracking (which formula version was used)
- [x] General ledger double-entry engine
- [x] Chart of accounts
- [x] Trial balance, P&L, balance sheet auto-generation
- [x] Multi-currency accounting
- [x] Payroll processing engine
- [x] Capital adequacy calculator

### AI AND ML PIPELINE
- [x] Senti-Shujaa V2 model trained (Qwen2.5-1.5B + LoRA rank 32)
- [x] Chain-of-thought reasoning traces in every response
- [x] Intent classification
- [x] Safety interceptor
- [x] Swarm control plane (9 autonomous agents)
- [x] Tool Intelligence Layer (~100 tools)
- [x] Semantic memory and RAG pipeline
- [x] Conversation persistence + WebSocket real-time
- [x] Document upload and processing (PDF/CSV/Excel/image)
- [x] Multi-language support (English, Swahili, Sheng, code-switching)
- [x] Model registry + promotion logic
- [x] A/B testing with live variant stats
- [x] Human review queue (flag/claim/approve/reject/escalate)
- [x] NPS and feedback collection
- [x] MCP client integration (load external MCP tools into pipeline)
- [x] MCP tool call routing (route calls to correct external server)
- [x] AI tool call logging (ai_tool_calls table)
- [x] Conversation context snapshot at time of conversation
- [ ] Model scaling to 7B (deferred until all coding complete)

### CHANNELS AND NOTIFICATIONS
- [x] Omnichannel gateway and canonical identity graph
- [x] Telegram bot (python-telegram-bot, webhook-based)
- [x] Notification dispatcher (Kafka consumer → routes to channels)
- [x] Telegram notification delivery
- [x] Email notification (SendGrid)
- [x] SMS notification (Africa's Talking)
- [x] FCM push notification (mobile)
- [x] In-app notifications
- [x] WhatsApp Business integration
- [x] Notification log (persistent record of all notifications sent)
- [ ] Browser push notifications (PWA)
- [ ] USSD support (post-deployment, complex)

### PAYMENTS AND SUBSCRIPTIONS
- [x] M-Pesa Daraja STK Push (Lipa Na M-Pesa)
- [x] M-Pesa B2C (business to customer disbursements)
- [x] M-Pesa transaction status query
- [x] M-Pesa callback receiver (Kafka publish on success)
- [x] Subscription intelligence (recurring charge detection)
- [x] Subscription state machines (active/paused/cancelled/failed)
- [x] Renewal prediction and pre-renewal alerts
- [x] Payment links
- [x] Senti own subscription/billing tables (track who is on which tier)
- [x] Billing history table
- [x] Usage quotas enforcement per tier

### DEVELOPER ECOSYSTEM
- [x] API key management (SHA-256 hashed, Redis-cached, sk_live/sk_test)
- [x] HMAC-SHA256 webhook signing with timestamp tolerance
- [x] Webhook delivery with exponential retry
- [x] Webhook delivery log with retry tracking
- [x] OpenAPI 3.1 specification (full API documented)
- [x] TypeScript/JavaScript SDK
- [x] Python SDK
- [x] Rust SDK (crate)
- [x] Go SDK
- [x] Java SDK
- [x] PHP SDK
- [x] Ruby SDK
- [x] C#/.NET SDK
- [x] Developer portal React app (dark theme, terminal hero, live console, status page)
- [x] Sandbox environment (isolated from production data)
- [ ] SDK documentation site (auto-generated from OpenAPI spec)
- [x] Webhook simulator (for developer testing)

### ENTERPRISE AND COMPLIANCE
- [x] AML/KYC watchlist screening (fuzzy PEP matching)
- [x] Evidence vault (compliance document storage)
- [x] Regulator export packages (CBK, SASRA, KRA, IDS)
- [x] Superadmin console React app (amber-slate, 9 sections)
- [x] Scheduled jobs worker (8 tasks, port 8314)
- [x] SLA timers
- [x] Workflow automation rules
- [x] Reminders system
- [ ] Audit log tamper-evidence (append-only with hash chaining)
- [x] Legal hold support
- [x] Data retention and deletion workflows
- [x] Consent tracking
- [x] Data lineage for institutional outputs

### SENTI MARKETS (GLOBAL)
- [x] Global SQL schema (20+ exchanges, 60+ tickers)
- [x] Market data worker (yfinance primary, CoinGecko, NewsAPI, DuckDuckGo, port 8315)
- [x] Africa Focus (NSE Kenya, JSE, NGX, GSE, EGX, BRVM, Casablanca, DSE)
- [x] Global equities (NYSE, NASDAQ, LSE, XETRA, Tokyo, HK, BSE, ASX, SGX, Tadawul)
- [x] Crypto prices (CoinGecko, BTC/ETH/BNB/SOL/XRP and more)
- [x] Forex rates (20+ pairs including all major African currencies)
- [x] Global indices (S&P500, FTSE, Nikkei, Hang Seng, BSE, NSE20)
- [x] WebSocket live price streaming
- [x] World exchange clock UI (signature element)
- [x] Global screener with exchange and performance filters
- [x] Interactive charts (OHLCV with timeframe selector)
- [x] Global watchlists
- [x] Portfolio tracker with live P&L
- [x] Financial news with sentiment scoring
- [x] Mode-aware (Personal/Business/Institutional)
- [x] Backtesting engine (walk-forward, Monte Carlo, transaction cost modeling)
- [ ] Paper trading / simulation mode
- [x] Fundamental data (income statement, balance sheet, ratios via yfinance)
- [x] Macro regime analysis (inflation, rates, yield curves, CBK policy)
- [x] Strategy library (rule-based, factor models)
- [ ] Performance attribution
- [x] Earnings, dividend, IPO calendars
- [ ] Institutional governance tools (shared research, approval workflows for investment decisions)

### SENTI BUSINESS (EXTENDED)
- [x] General ledger with double-entry bookkeeping
- [x] Chart of accounts (customizable per industry)
- [x] Trial balance, P&L statement, balance sheet, cash flow statement
- [x] POS engine — retail vertical
- [x] POS engine — pharmacy vertical
- [x] POS engine — restaurant/F&B vertical
- [x] POS engine — salon/services vertical
- [x] POS engine — clinic/healthcare vertical
- [x] Inventory management (stock tracking, purchase orders, alerts)
- [x] Payroll processing with all Kenya statutory deductions
- [x] Staff expense management and approval workflow
- [x] Treasury and liquidity management
- [x] Credit intelligence (customer scoring, delinquency monitoring)
- [x] Document OCR workflow (receipt capture → auto-bookkeeping)
- [x] Business health score
- [ ] Cash flow forecasting (rolling 90 days)
- [x] Budget vs actual tracker
- [x] Supplier management portal
- [x] Customer credit scoring

### DOCUMENT GENERATION
- [x] PDF generation
- [x] DOCX generation
- [x] XLSX/CSV export
- [x] PPTX builder (AI-generated slide decks from live data)
- [x] HTML interactive report exports
- [x] ZIP regulatory packages (bundle PDF + Excel + cover letter)
- [x] Board pack generator (one-click complete board meeting package)
- [x] Annual report generator
- [x] ESG report generator
- [x] Financial statements generator (P&L, balance sheet, cash flow)
- [x] Payslip PDF generator (per employee)
- [x] Tax certificate generator (PAYE, WHT)

### MARKETPLACE
- [x] Marketplace SQL schema (items, categories, sections, activations, MCP connections)
- [x] Marketplace seeded with 40+ items across all 8 sections
- [x] Industry packs (SACCO, Bank, MFI, Insurance, Retail)
- [x] Tier-based cumulative access enforcement
- [x] One-click activation API (with dependency check)
- [x] MCP connection flow (connect, discover tools, store)
- [x] Tool availability middleware (check activation before serving)
- [x] Marketplace standalone React UI
- [x] Marketplace button in all 3 web app navbars
- [ ] Marketplace item detail page (full description, screenshots, reviews)
- [ ] Item review and rating system (write + display)
- [ ] Usage analytics per item (what users actually use)
- [ ] Trial/demo activation (30-day trial for paid tools)
- [ ] ICT admin marketplace view (activate tools for tenant from admin portal)

### INSTITUTIONAL APP (3-PANE REDESIGN)
- [x] Left panel (configurable nav, tenant branding, pinned workflows)
- [x] Middle panel mode switcher (Chat/Document/Dashboard/Presentation/Workflow)
- [x] Chat mode (enhanced with institutional features, inline citations, action buttons)
- [x] Document mode (AI co-author, split editor view)
- [x] Dashboard mode (live widget canvas from portal config)
- [x] Presentation mode (slide preview + AI slide builder)
- [x] Workflow mode (approval pipeline kanban view)
- [x] Right panel — Context tab (live AI activity indicator, active sources display)
- [x] Right panel — Tools tab (role-filtered tools from portal config)
- [x] Right panel — Sources tab (data source toggles within permitted set)
- [x] Right panel — Output tab (format, tone, language controls)
- [x] Right panel — Templates tab (institution templates + personal templates)
- [x] Right panel — Team tab (pending approvals, shared threads, presence)
- [x] Portal config loader on login (fetch and apply portal config to session)
- [x] Tenant branding applied at runtime (logo, colors, name)

### ICT ADMIN PORTAL (MERGED)
- [x] Merged with existing institutional admin (step-up auth, policy packs, watchlist, regulator exports)
- [x] Overview dashboard (tenant usage, user activity, tool usage, audit summary)
- [x] User management (add/suspend/invite users, assign portal configs)
- [x] Portal builder (create/edit portal configurations with live preview)
- [x] Branding configurator (logo, colors, domain, name — with live preview)
- [x] Marketplace section (activate/deactivate tools for tenant)
- [x] MCP oversight (view all tenant MCP connections, revoke access)
- [x] Compliance section (watchlist hits, evidence vault, regulator exports)
- [x] Workflows section (policy packs, approval workflows, SLA timers)
- [x] Security section (step-up auth config, session policies, rate limits)
- [x] Audit log (combined ICT admin audit + ClickHouse audit sink)
- [ ] Announcements (in-app announcements to tenant users)

### MCP CLIENT PIPELINE
- [x] MCP connection loader (load active connections for user/tenant at conversation start)
- [x] Tool schema merger (add discovered MCP tools to AI's tool list)
- [x] MCP tool call router (route tool calls to correct external MCP server)
- [x] JSON-RPC 2.0 client (call MCP server tools)
- [x] OAuth token refresh handling (for OAuth-authenticated MCP connections)
- [x] MCP tool call logging (ai_tool_calls table)
- [x] Error handling and fallback (MCP server unavailable → skip gracefully)
- [ ] MCP tool availability in right panel Context tab (show which MCP tools are active)

### PHASE G — INTEGRATIONS
- [x] Bank statement import worker (port 8317, CSV/PDF/Excel → normalized transactions)
- [x] Kenya bank format support (KCB, Equity, Cooperative, Absa, Standard Chartered, DTB, NCBA)
- [x] Generic CSV bank statement parser
- [x] Slack bot integration (two-way: receive queries, send alerts)
- [x] Microsoft Teams integration (webhook + bot)
- [x] Excel add-in (Office.js, Senti data in Excel)
- [x] Google Sheets add-in (Apps Script, Senti data in Sheets)
- [x] ERP connector worker (port 8318, QuickBooks + Sage + Xero via OAuth)
- [x] GCS/S3 storage abstraction layer (Rust, configurable per tenant)
- [x] Document storage migration (all file uploads → object storage)
- [x] Secrets manager integration (Google Secret Manager primary)
- [x] Open banking connector (where APIs available)

### SECURITY HARDENING
- [ ] PostgreSQL RLS CREATE POLICY on every tenant-scoped table (deny by default)
- [ ] Kafka ACLs per service (each service only accesses its own topics)
- [ ] Kafka TLS (encryption in transit for all event traffic)
- [ ] Redis ACL rules (prefix isolation per environment/tenant/service)
- [x] mTLS between all internal Rust services
- [x] mTLS between Rust control plane and Python workers
- [x] Maker-checker enforcement on all monetary actions (M-Pesa, payroll, disbursements)
- [x] OWASP ASVS 5.0.0 sweep of all API endpoints
- [x] MASVS audit of both mobile apps (SentiAI + SentiBusiness)
- [x] SSDF secure development practices documented and followed
- [x] SLSA supply chain controls (dependency scanning, SBOM, signed builds)
- [x] SAST scan integrated into CI pipeline
- [x] Secrets scanning before every merge
- [x] Container security hardening
- [x] CSP headers on all frontend apps
- [ ] CSRF protection on all browser mutations
- [x] XSS prevention (output encoding + DOMPurify)
- [x] Anti-clickjacking headers
- [ ] Envelope encryption for sensitive columns (national IDs, tokens, account numbers)
- [ ] Backup encryption and tested restore procedure

### FRONTEND APPS STATUS
- [x] senti.ai landing page
- [x] Personal web app (teal theme)
- [x] Business web app (navy theme)
- [x] Institutional web app (slate-gold — premium 3-pane layout)
- [x] SentiAI mobile (teal gradient — needs MASVS audit)
- [x] SentiBusiness mobile (violet gradient — needs MASVS audit)
- [x] Developer portal (dark theme, terminal hero)
- [x] Superadmin console (amber-slate)
- [x] Marketplace (standalone, 8 sections)
- [x] Institutional app 3-pane redesign
- [x] ICT admin portal (merged with institutional admin)

### BATTLE TESTS
- [x] Load testing: k6 or Locust, 10K concurrent users, all critical paths
- [ ] Stress testing: find breaking point of Rust control plane and each worker
- [x] Chaos engineering: kill workers randomly, partition Kafka, saturate Redis
- [x] Database failover drill: kill primary, verify replica promotion, measure RPO
- [x] Point-in-time recovery drill (restore to specific timestamp)
- [x] Key rotation drill under load (rotate JWT secret, API signing key)
- [x] Incident response playbook: account takeover scenario
- [x] Incident response playbook: key compromise scenario
- [ ] Incident response playbook: data leak scenario
- [x] Incident response playbook: tenant breach scenario
- [ ] Incident response playbook: reconciliation failure scenario
- [ ] Incident response playbook: service corruption scenario
- [ ] Performance baseline documented for all endpoints
- [ ] SLA/SLO targets defined and monitored

### GCP DEPLOYMENT (ABSOLUTE LAST)
- [ ] GCP project setup and IAM configuration
- [ ] Cloud SQL (PostgreSQL) with HA and automated backups
- [ ] Cloud Memorystore (Redis) with AUTH enabled
- [ ] GCP Pub/Sub or Kafka on Compute Engine with KRaft
- [ ] Google Kubernetes Engine (GKE) cluster configuration
- [ ] Artifact Registry for container images
- [ ] Cloud Build CI/CD pipeline
- [ ] Cloud CDN for static assets
- [ ] Cloud Armor WAF + DDoS rules
- [ ] Cloud Load Balancing with SSL termination
- [ ] Secret Manager for all credentials
- [ ] Cloud Monitoring + Cloud Logging integration
- [ ] VPC with private subnets (no public exposure for databases)
- [ ] DNS and SSL certificate setup
- [ ] Blue-green deployment runbook executed
- [ ] Production smoke tests passed
- [ ] Go-live checklist signed off

---

**Last completed:** Rust Session Audit middleware, Equity Bank JENGA API connector (with bank import sync integration), OWASP ASVS 5.0.0 compliance middleware sweep, and Docker container security hardening (production-hardened Dockerfile + security contexts).

**In progress:** Phase G integrations (Slack, Microsoft Teams, Office/Google add-ins)

**Next after current session:** Document generation expansion, Security hardening

---

## QUICK REFERENCE — WHAT TO SAY AT START OF NEW CHAT

```
I am building Senti AI V2 — Africa's financial intelligence platform.
Tech stack: Rust (Axum/Tokio) control plane, Python ML workers, React/TypeScript frontends,
PostgreSQL + Redis + Qdrant + ClickHouse + Kafka (KRaft).
AI model: Senti-Shujaa V2 (Qwen2.5-1.5B + LoRA).

Current build state: Phases 1-F complete plus platform data migration and marketplace.
Working on: [state what you are currently building].

Key rules: No emojis in any code. FEE engine always authoritative. GCP last.
MCP: Senti is an MCP CLIENT (connects to external servers). 
Marketplace is standalone screen, tier access is cumulative.
ICT admin controls all institutional portal config — users cannot modify their portal.

Here is the checklist: [paste relevant section].
```
