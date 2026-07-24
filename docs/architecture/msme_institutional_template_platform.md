# MSME + Institutional Template/Widget Platform — Master Plan

Status: planning (not yet built). Captures the full scope agreed with the
user across a design conversation, grounded against what already exists
in the codebase as of 2026-07-23.

## 0. The layering principle

Senti has three tiers today: Personal, Business, Institutional. Instead of
three separate apps duplicating core capability, capability should be
built as **inheriting layers**:

```
Layer 0 — PERSONAL CORE  (shared by every tier)
  chat/AI query engine, memory & personalization, transaction primitives,
  notifications, auth/sessions/passkeys, live WS sync, audit trail

Layer 1 — BUSINESS  (Layer 0 + template/widget engine + GL/POS/etc.)
  self-serve, flat, NO tenant admin — owner customizes directly

Layer 2 — INSTITUTIONAL  (Layer 0 + banking-grade modules + its OWN tenant admin)
  tenant admin is org-side (given to partner organizations — banks,
  SACCOs, insurers, government bodies) to self-customize THEIR portal.
  This is separate from Senti's internal Control Centre (which is
  Senti-staff-facing, not tenant-facing).
```

Practical implication: chat, memory, notifications, sessions/passkeys,
and WS live-sync should become a shared internal package/service
consumed by all three frontends, rather than re-implemented per tier
(today Personal has real implementations of all of these; Business and
Institutional currently duplicate or fake them — this should collapse to
one real implementation, tier-scoped by permissions).

## 1. What already exists (verified, not assumed)

Real, unused-by-frontend backend infrastructure confirmed via direct
migration reads:

- **Double-entry core**: `gl_accounts`, `gl_journal_entries`,
  `gl_journal_lines`, `gl_account_balances`, `fiscal_periods`
  (`migrations/20250100000012_extended_sentibusiness.sql`)
- **Industry chart-of-accounts template mechanism already exists**:
  `gl_account_templates` has an `industry` column (currently only
  seeded with `'all'`) — this is the exact anchor point for the
  business template taxonomy below.
- **Vertical modules**: `pos_terminals/sessions/transactions`,
  `fnb_tables/orders` (restaurant/tab), `service_appointments`
  (salon/garage-style), `sacco_members/loans`, `inventory_products/
  stock/movements`, `purchase_orders`, `employees`, `payroll_runs/
  slips`, `treasury_accounts/transactions`, `cash_flow_forecasts`,
  `credit_profiles/applications`
- **Bookkeeping extras**: `expense_claims/line_items`,
  `ocr_documents/mapping_rules` (bill-scanning OCR, already modeled),
  `budgets/budget_lines`, `suppliers/supplier_invoices/payments`,
  `payment_links`
- **Institutional compliance**: `20250101000024_cdd_edd_case_management.sql`
  (Customer/Enhanced Due Diligence — the KYC/AML case-management layer)
- **Institutional risk**: full Sentinel platform (alerts, playbooks,
  correlation, behavioral/cyber/insider-risk detection) — real,
  built earlier this session, `core/api/src/sentinel*.rs`
- **Institutional portal config**: `core/api/src/institutional/
  portal_config.rs` — real tenant-scoped `LoadedPortalConfig` loading
  branding/marketplace-activations/MCP-connections from
  `user_portal_assignments`, `portal_configs`, `tenant_branding`,
  Redis-cached, exposed at `GET /api/v2/institutional/portal-config`.
  **This is the existing seed for the institutional tenant-admin
  console** — it already has the data model; it just has no admin UI
  writing to it yet.
- **Branches**: `branches` table (migrated this session) — the schema
  anchor for a Teller/branch portal.

Gap confirmed by earlier audit: none of this is called by
`apps/web/business`, `apps/mobile/business`, or
`apps/web/institutional` — all three render hardcoded/mock data today.

## 2. What's genuinely missing (net-new work)

1. The metadata-driven schema layer itself: `tenant_workspaces`,
   `installed_widgets`, `business_entities` (JSONB `custom_attributes`),
   `capacity_constraints`.
2. Template taxonomy seeding (business + institutional — lists below).
3. Institutional tenant-admin UI (org-side self-customization console) —
   data model exists (`portal_config.rs`), UI does not.
4. Loan Origination System (underwriting workbench, bureau integration,
   DTI calculators) — fully net-new.
5. Teller/branch portal UI — schema anchor exists (`branches`), UI does not.
6. AML transaction-screening dashboard UI — data exists (CDD/EDD tables),
   UI does not.
7. AI widget-mashup synthesizer for unsupported business types +
   Team Centre telemetry loop.
8. Real frontend rebuilds of `apps/web/business`, `apps/mobile/business`,
   `apps/web/institutional` as schema-driven renderers.

---

## 3. FULL LIST — Business Templates

Grouped by sector. Each seeds a row (or family of rows) in
`gl_account_templates` (industry-keyed) plus a default `installed_widgets`
set.

**Retail & Wholesale (FMCG)**: Kiosk/Duka la Mtaani · Mini-Market &
Supermarket · Wholesale Depot/Distributor · Mama Mboga & Green Grocer ·
Butchery/Machinjio · Mitumba Bale Store · Hardware Store · Wines &
Spirits/Liquor Store · Chemist/Pharmacy · Agro-Vet & Farm Supply ·
Electronics & Phone Accessories

**Food & Hospitality**: Hoteli/Kibanda/Local Eatery · Bakery/
Confectionery · Restaurant & Cafe · Bar, Club & Lounge · Outside
Catering/Event Services

**Transport, Logistics & Automotive**: Matatu & Bus Fleet · Boda Boda &
Tuktuk Fleet · Water Tanker & Exhauster Services · Lorry Freight &
Pick-up Transport · Car Wash & Auto Care · Auto Garage & Mechanic Shop

**Specialized Services & Trades**: Kinyozi (Barbershop) & Salon/Spa ·
Fundi Workshop (Tailor/Carpenter/Welder/Plumber) · M-Pesa Agent & Bank
Agent Shop · Cyber Cafe, Gaming Parlor & Studio · Dry Cleaners & Laundry

**Real Estate, Agriculture & Institutions-lite**: Property Management
(Rentals/Bedsitters/Stalls) · Dairy, Poultry & Pig Farm · Quarry &
Building Material Supplier · Chama, Table Banking & SACCO Group ·
Daycare & Small Private School

**Other**: dynamic — AI questionnaire + widget-mashup synthesizer builds
a custom schema from adjacent-template widgets, alerts Team Centre.

## 4. FULL LIST — Business Widgets (modular)

**Sales & Revenue**: High-Speed POS Grid · Barcode/SKU Scanner ·
Quotation & Proforma Generator · Recurring Billing & Invoicing ·
Table & Tab Manager · Weight & Scale Input

**Credit, Debt & Payments**: Customer Debt Ledger (Kitabu cha Madeni) ·
Automated SMS/WhatsApp Debt Reminders · Layaway/BNPL Tracker (Lipa Pole
Pole) · Supplier Credit & Bills Payable

**Inventory & Production**: Stock Counter & Low-Stock Alerts ·
Bulk-Splitting/Fractional Selling (Pima/Goro Goro) · Recipe & BOM
Coster · Wastage/Expiry/Spillage Logger · Container & Bottle Deposit
Tracker

**Operations & Field**: Route & Trip Expense Tracker · Utility Meter
Reading Logger · Job-Card & Repair Tracker · M-Pesa Float Rebalancing
Grid

**Staff, Labor & Shift**: Blind Shift Cash-Drop · Daily Wage/Piece-Rate
Calculator (Vibarua) · Commission & Target Splitter · Standard Payroll
& Statutory Taxes

**Tax & Compliance**: e-TIMS Fiscal Connector (KRA) · Turnover Tax/VAT
Bucket (auto-reserve)

**Cross-cutting (from Layer 0)**: AI chat assistant, notifications,
audit trail, sessions/PINs — inherited, not rebuilt per-widget.

---

## 5. FULL LIST — Institutional Templates

Institutional serves organizations that run their own regulated or
semi-regulated financial operations, mirroring how core banking
platforms (Temenos/Mambu/Finacle-style) segment by institution type.
Proposed template set (net-new — not previously listed by the user, but
directly derived from the "core banking system" framing they supplied):

- **Bank / Microfinance Institution** — full core ledger, teller/branch
  ops, loan origination, AML/KYC, treasury
- **SACCO Federation / Umbrella Body** — member contributions,
  revolving loans, dividend engine, multi-branch consolidation
  (distinct from the single-SACCO widget already in Business)
- **Insurance Company / Underwriter** — policy admin system equivalent,
  claims, actuarial reserves (ties to the earlier insurance-industry
  research this session referenced)
- **Pension Fund Administrator** — member contributions, fund
  accounting, regulatory (RBA-style) reporting
- **Investment / Asset Manager** — portfolio accounting, NAV
  calculation, client statements
- **Government Agency / County Treasury** — public fund accounting,
  budget-vs-actual, procurement compliance
- **NGO / Donor Fund** — grant tracking, donor restricted-fund
  accounting, program budget reporting
- **University / Large Institution Finance Office** — multi-department
  budget consolidation, tuition/fee AR at scale, endowment tracking
- **Hospital / Health Network Finance** — insurance claims
  reconciliation (NHIF/SHIF), multi-facility consolidation
- **Real Estate Investment Fund / Large Property Portfolio** —
  multi-property consolidation, investor distributions (the
  institutional-scale version of the Business Property Management
  template)

## 6. FULL LIST — Institutional Widgets (portal modules)

**Core Ledger & Ops**: Core Double-Entry Ledger view (multi-branch
consolidated) · Branch/Teller Portal (cash drawer, ID verification,
cross-sell prompts) · Multi-Branch Consolidation & Rollup

**Origination & Credit**: Loan Origination System (bureau integration
stub, DTI calculators, document intake) · Underwriting Workbench
(risk scoring, approval workflow) · Credit Committee Approval Queue

**Compliance & Risk**: AML Transaction Screening Dashboard (UI over
existing `cdd_edd_case_management` tables) · KYC Onboarding Case
Manager · Sentinel Risk Dashboards (alerts/playbooks/correlation —
UI over already-real Sentinel backend) · Regulatory Reporting Exporter
(CBK/RBA/IRA-style filing formats)

**Treasury & Executive**: Liquidity & Treasury Dashboard · Board /
Executive Reporting Pack · Cash Flow Forecasting (multi-entity)

**Tenant Administration (ORG-SIDE, not Senti staff)**:
- Branding & white-label config (logo, colors, domain) — writes to
  existing `tenant_branding` table
- Module/Widget activation grid — writes to existing
  `portal_configs`/marketplace-activation mechanism
- Org user & role management (their own staff, their own RBAC —
  distinct from Senti Control Centre which manages Senti's own staff)
- Branch/entity structure management (uses `branches`)
- Integration/MCP connection management (existing mechanism in
  `portal_config.rs`)
- Usage & billing visibility for their org

---

## 7. Additional ideas & recommendations (beyond what's explicitly listed above)

**Cross-tier AI features**
- Conversational voice/WhatsApp bookkeeping ingestion (Swahili/Sheng
  audio → transcription → journal entry) — high leverage for Business,
  matches "AI is finance-first" principle exactly (it's a ledger
  translator, not a new UI paradigm)
- AI widget-mashup synthesizer + Team Centre telemetry loop for
  unsupported business types (explicitly approved by user)
- Alternative-data credit scoring using the real ledger data Senti
  already captures, offered as embedded working-capital advances
  (Business) and as a scoring input for Loan Origination (Institutional)
- Smart fraud/shrinkage anomaly detection widget for Business (distinct
  from but architecturally similar to Institutional's Sentinel — could
  share detection primitives)

**Compliance & payments**
- e-TIMS / KRA real-time fiscal connector (Business) — regulatory
  requirement, not optional for any Kenyan business processing sales
- Deep M-Pesa Daraja integration: STK push at POS checkout, automated
  Paybill/Till reconciliation matching account references to invoices
- Real-time payments rail integration for Institutional (PesaLink/RTGS
  equivalent) — longer-horizon, flag for later phase

**Offline & device-local**
- Offline-first SQLite queue + idempotency-key sync protocol for
  Business mobile (rural kiosks, matatus, agro-vets with poor
  connectivity) — this is a MUST for the transport/agriculture
  templates specifically, not a nice-to-have
- On-device branding/logo/PIN storage (keeps cloud ledger clean,
  matches the "no tenant admin" flat model for Business)

**Growth boundary (already discussed and agreed)**
- Capacity-constraint schema (`max_active_crew`, `max_customer_records`,
  `max_daily_transactions`) with soft (90%) / hard (100%) gating —
  revenue operations never blocked, only administrative expansion
- Automated export-readiness: when a Business tenant crosses the
  threshold, freeze + hash + package their ledger for seamless
  ingestion into Institutional — zero manual migration

**UI/UX discipline (from the earlier /impeccable-adjacent discussion)**
- Server-driven UI: widgets are semantic tokens (`grid_layout`,
  `alert_level`), not literal server-drawn pixels — client renders
  natively per platform
- Zero-jargon, localized microcopy ("Kitabu cha Madeni" not "Accounts
  Receivable") for Business; Institutional can stay closer to
  professional/regulatory register since its users are org staff
- Sunlight-mode high-contrast palette + large touch targets for
  budget-Android field use (Business)
- Blind shift cash-drop UX pattern (privacy shield: cashiers see entry
  screens, never aggregate revenue/margin)
- Progressive disclosure on Business onboarding: start with 2 widgets
  max, let AI nudge additional widgets based on observed usage patterns

---

## 8. MUST-HAVES (minimum viable build to ship first)

These are the items without which the rest of the plan doesn't function
or the "layer" architecture claim would be false marketing:

1. **Shared Layer 0 extraction** — chat/memory/notifications/auth/WS-sync
   pulled into one real implementation consumed by Personal, Business,
   Institutional (not three copies). Do this before building tier-specific
   UI, or Business/Institutional will duplicate today's tech debt.
2. **`tenant_workspaces` + `installed_widgets` + `business_entities`
   schema** (Business) — the actual metadata-driven engine; nothing else
   in the Business section works without it.
3. **Template taxonomy seed** — top ~12 highest-frequency Kenyan
   templates first (Kiosk, Mini-Market, Hardware, Bakery, Restaurant,
   Bar, Matatu, Salon/Kinyozi, M-Pesa Agent, Property Management,
   Chama/SACCO, Agro-Vet), not all ~35 at once.
4. **Core widget set wired to real GL tables**: POS Grid, Debt Ledger,
   Stock Counter, Invoicing/Quotation, Payroll/Vibarua, Shift Cash-Drop,
   M-Pesa reconciliation. These cover the majority of daily transaction
   volume across nearly every template.
5. **Questionnaire-driven "Other" onboarding** + AI widget synthesizer +
   Team Centre alert — this is what makes the system "infinite coverage"
   rather than a fixed template list, per the user's explicit correction.
6. **Capacity-limit gating + institutional handoff** — the
   business/institutional boundary the user explicitly called a hard
   requirement ("clear limit set... move to the larger version").
7. **Institutional Tenant Admin console** — build on the existing
   `portal_config.rs`/`tenant_branding`/`portal_configs` data model
   (already real); this is the org-side self-customization surface the
   user just confirmed institutional needs (unlike Business).
8. **AML/Compliance dashboard UI** over the existing `cdd_edd_case_
   management` tables, and **Sentinel dashboards** over the existing
   Sentinel backend — both are "wire the frontend to real backend"
   work, the cheapest, highest-integrity wins in the institutional track.
9. **Loan Origination System** (net-new) and **Teller/Branch portal**
   (schema anchor exists via `branches`) — the two genuinely new
   institutional modules; needed for institutional to functionally
   resemble a core banking platform rather than just a compliance
   viewer.
10. **Offline-first sync** for Business mobile — not deferrable for the
    transport/agriculture/rural-retail templates, which are a large
    share of the target template list.
11. **Real frontend rebuilds**: `apps/web/business`, `apps/mobile/
    business`, `apps/web/institutional` must actually read from the
    schema/widget engine — today all three render mock data, so nothing
    above matters to a user until this lands.

## 9a. Second-wave Business Templates (additional Kenyan business types)

The section 3 list covers the highest-frequency templates. Kenya's MSME
base is wider than that; these are real, common business types worth
adding to the taxonomy (lower onboarding-volume priority than section 3,
but each is a distinct enough financial shape that the "Other" AI
synthesizer would otherwise be doing repeat work for the same business
type over and over — a signal they should graduate to named templates
early rather than wait for Team Centre telemetry to prove it):

**Fuel & Heavy Retail**: Petrol Station (pump-level dispensing
reconciliation, tank dip readings, fleet/corporate credit accounts) ·
Timber Yard / Sawmill (own template, split out from Hardware — dimensional
pricing, log-to-plank yield tracking) · Gas/LPG Refill Depot (already a
widget in section 4; graduate to a full template given cylinder-deposit
volume) · Scrap Metal & Recycling Dealer (buy-side weighing, no
traditional "sale" flow — cash-out on intake)

**Retail & Trade (non-FMCG)**: Boutique / Fashion Retail (non-mitumba,
size/variant inventory) · Stationery & Bookshop (school-term seasonality)
· Printing, Branding & Signage Shop (job-costed, not stock-sold) ·
Phone/Laptop Repair Shop (job-card + parts, distinct from the
Electronics *retail* template already listed) · Uniform & School
Supplies Shop

**Professional & Personal Services**: Driving School (per-lesson billing,
package deposits) · Private Clinic / Dental Practice (small, distinct
from the Hospital Network institutional template — patient billing +
NHIF/SHIF claims at single-practice scale) · Veterinary Clinic ·
Photography & Videography Studio (event deposits, package pricing) ·
Interior Design / Architecture Small Practice (project milestone
billing) · Funeral Home / Mortuary Services (package pricing + payment
plans, sensitive but real and common) · Co-working Space / Serviced
Office (membership + hot-desk billing)

**Trade & Agriculture (extended)**: Fish Farming & Fish Mongers
(aquaculture yield + market sale, mirrors the Dairy/Poultry template
shape) · Apiary / Honey Producer · Flower Farm / Horticulture Export
(export documentation + FX-denominated sales) · Construction Contractor
/ General Contracting (project-based, milestone billing, subcontractor
payments — distinct from Fundi's single-artisan scale)

**Transport & Travel (extended)**: Car Hire / Rental Company (per-day
billing, damage deposit tracking) · Tour & Travel Agency / Safari
Operator (package pricing, supplier commissions) · Bus Booking Agency
(seat inventory + commission)

**Digital & Community**: Money Lender / Digital Shylock (individual
short-term lending, distinct from the SACCO group-lending template —
needs its own default-tracking and interest-accrual widget) · Gym /
Fitness Center / Sports Club (membership subscriptions, class packages)
· Church / Religious Institution (tithes, offerings, welfare/harambee
funds — a real and common informal-finance use case in Kenya, handled
with the same rigor as any other fund-accounting template)

## 9b. Additional Institutional Templates

Beyond section 5's list, two more institution types worth adding early:

- **Development Finance Institution (DFI)** — blended-finance fund
  accounting, concessional loan tracking, donor covenant reporting
- **Forex Bureau** — real-time rate management, AML transaction
  screening at higher intensity (FX is a common money-laundering vector,
  so this template should default AML sensitivity higher than a bank
  branch template)
- **Digital Lender / Mobile Lending Platform** (institutional scale of
  the Business-tier "Money Lender" template above) — high-volume
  micro-loan origination, automated scoring, regulatory reporting under
  Kenya's Digital Credit Providers regime
- **Cooperative Union / SACCO Apex Body** — oversight/consolidation layer
  over multiple affiliated SACCOs, distinct from a single SACCO
  Federation template in section 5

## 9c. Additional system-level recommendations

These aren't templates or widgets — they're platform capabilities that
fall out of having many tenants, many templates, and one shared owner
identity across tiers.

- **One identity, multiple workspaces.** A single owner commonly runs
  more than one business (a kiosk AND a matatu, say). The identity layer
  should let one Senti login hold multiple `tenant_workspaces` and switch
  between them, rather than forcing separate accounts. This falls
  directly out of the Layer 0 shared-identity principle already agreed.
- **B2B marketplace between tenants.** Because Hardware, Wholesale, and
  Agro-Vet templates already model supplier relationships, a real
  opportunity exists to let one Senti business order from another Senti
  business directly through the platform (e.g. a hardware store
  restocking from a Senti-hosted wholesale depot) instead of just
  logging an external supplier invoice. Long-horizon, but worth
  reserving the data model for (supplier records already carry enough
  shape to add an `is_senti_tenant` flag later without a rework).
- **Industry benchmarking.** Since the ledger is standardized, Senti can
  offer anonymized peer benchmarks ("your gross margin is above/below
  the median kiosk in your area") as an AI insight — real differentiator,
  needs an explicit opt-in and aggregation-only guarantee (no
  cross-tenant raw data exposure) to stay trustworthy.
- **Succession / ownership transfer mode.** Small-business ownership in
  Kenya changes hands informally and often unexpectedly (death,
  retirement, sale). A real "transfer workspace ownership" flow
  (verified handover, historical ledger stays intact, new owner inherits
  Layer 0 identity scoping) avoids the common failure mode of the whole
  business's financial history becoming inaccessible.
- **No-lock-in data export.** Every tenant, regardless of tier or
  template, should be able to export their full ledger + entities in a
  portable format at any time — not just at the Business→Institutional
  capacity boundary. This is both an ethical commitment and a trust
  signal that matters more in this market than in a typical SaaS pitch.
- **Template lifecycle, not just template addition.** As Team Centre
  telemetry (from #241) reveals which synthesized "Other" schemas are
  popular, there needs to be an explicit promote-to-official-template
  workflow, plus a deprecation/merge path for templates that turn out to
  overlap (e.g. if "Gas/LPG Refill Depot" and "Hardware Store" widget
  usage converges, that's a signal to merge, not two permanent
  templates). Otherwise the taxonomy only grows and never consolidates.
- **Widget/schema versioning.** `installed_widgets.layout_config` will
  change shape over time as widgets improve. Each widget needs a
  `schema_version` so old tenant configs don't silently break when a
  widget is upgraded — migrate lazily on next tenant interaction rather
  than force a mass migration.
- **Localization as a first-class toggle**, not just microcopy choice —
  Swahili/Sheng/English switch at the account level, independent of
  template, since the same Kiosk template serves owners with different
  language comfort levels.
- **Device-trust / anti-fraud for local-only operator PINs.** Since
  cashier PINs are intentionally local-only (per the "no admin, flat
  self-serve" model), add lightweight device fingerprinting so a stolen
  or shared device can't silently impersonate an operator across
  tenants — a local safeguard, not a cloud identity system.

## 9d. My own top recommendation to add now, unprompted

If I had to pick the single highest-leverage addition beyond what's
already scoped: **"one identity, multiple workspaces"** (9c above).
Nearly every other feature in this document assumes a tenant is one
business — but the target users (mama mboga who also owns a kiosk stall,
matatu SACCO chairman who also runs a hardware store) very often aren't.
Getting this into the identity model at the Layer 0 extraction stage
(#237) is far cheaper than retrofitting it after `tenant_workspaces`
ships with a 1:1 owner:workspace assumption baked in.

## 10. Explicitly NOT must-have for v1 (defer)

- Real-time payments rail integration (PesaLink/RTGS-equivalent)
- TradingView-style market data (unrelated track, already scoped
  separately in the main build plan)
- Embedded micro-lending disbursement (needs a funding partner
  decision, not just engineering)
- Full regulatory-filing automation per institution type (CBK/RBA/IRA
  formats) — start with export, not direct submission
- Voice/WhatsApp bookkeeping ingestion pipeline — valuable, but a
  separate large pipeline (STT + entity extraction); sequence after
  the core schema/widget engine ships
