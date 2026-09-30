-- migrations/20250101000114_widget_catalog.sql
--
-- new_additions.md Phase 1 item 4: a central registry of widgets. installed_widgets.widget_key (migration 67)
-- is free text; this table says what widgets exist, how big they may be, what they read, and who may use
-- them. installed_widgets is deliberately NOT given a foreign key to it (tenants may still hold keys
-- from the AI synthesizer / older data); the catalog is read-side metadata, and widget_allowed() is the
-- gate for callers that want enforcement.
--
--   widget_catalog    widget_key PK, display_name, category, description, data_source_key,
--                     required_tier (any|business|institutional|staff), required_permission,
--                     required_module, required_roles (empty = any role), grid sizes
--                     (default/min/max in a 12-column grid + resizable) and implementation_status
--                     (available = a renderer exists today, planned = named in the docs only).
--   template_widgets  template -> widget mapping for business and institutional templates
--                     (template_kind, template_key, widget_key, display_order). Seeded from the
--                     default_widgets JSON of both catalogs; inheritance is resolved by
--                     resolved_template_widgets() using template_chain() from migration 112.
--
-- Widget sources: the 17 widget keys the Rust synthesizer already knows (implementation_status
-- 'available'), the remaining business widgets from msme_institutional_template_platform.md section 4,
-- the institutional widgets from section 6 and the per-template ones in sections 5/9b, and the three
-- Phase 3 operational widgets of new_additions.md. Everything except the first group is 'planned'.

CREATE TABLE IF NOT EXISTS widget_catalog (
    widget_key            TEXT        PRIMARY KEY,
    display_name          TEXT        NOT NULL,
    category              TEXT        NOT NULL,
    description           TEXT        NOT NULL DEFAULT '',
    data_source_key       TEXT,
    required_tier         TEXT        NOT NULL DEFAULT 'any',
    required_permission   TEXT,
    required_module       TEXT,
    required_roles        TEXT[]      NOT NULL DEFAULT '{}',
    default_w             INT         NOT NULL DEFAULT 6,
    default_h             INT         NOT NULL DEFAULT 4,
    min_w                 INT         NOT NULL DEFAULT 3,
    min_h                 INT         NOT NULL DEFAULT 2,
    max_w                 INT         NOT NULL DEFAULT 12,
    max_h                 INT         NOT NULL DEFAULT 12,
    resizable             BOOLEAN     NOT NULL DEFAULT TRUE,
    implementation_status TEXT        NOT NULL DEFAULT 'planned',
    created_at            TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at            TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CONSTRAINT widget_key_format_chk CHECK (widget_key ~ '^[A-Z][A-Z0-9_]*$'),
    CONSTRAINT widget_tier_chk CHECK (required_tier IN ('any','business','institutional','staff')),
    CONSTRAINT widget_impl_status_chk CHECK (implementation_status IN ('available','planned','deprecated')),
    CONSTRAINT widget_size_chk CHECK (
        min_w >= 1 AND min_h >= 1
        AND min_w <= default_w AND default_w <= max_w
        AND min_h <= default_h AND default_h <= max_h
        AND max_w <= 12)
);

CREATE INDEX IF NOT EXISTS idx_widget_catalog_category ON widget_catalog (category);
CREATE INDEX IF NOT EXISTS idx_widget_catalog_tier ON widget_catalog (required_tier, implementation_status);

COMMENT ON TABLE  widget_catalog IS 'Central widget registry: size bounds, data source and access requirements per widget_key.';
COMMENT ON COLUMN widget_catalog.data_source_key IS 'Table or logical feed the widget reads (informational; the widget handler owns the query).';
COMMENT ON COLUMN widget_catalog.required_roles IS 'Roles allowed to use the widget; empty array means any role.';
COMMENT ON COLUMN widget_catalog.implementation_status IS 'available = renderer exists; planned = named in docs, not yet built.';

-- Size classes: S small tile, M card, L wide panel, F full-width (not resizable in width).
WITH sizes(sz, dw, dh, minw, minh, maxw, maxh, rsz) AS (VALUES
    ('S',  3, 2, 2, 2,  6,  4, TRUE),
    ('M',  6, 4, 3, 2, 12,  8, TRUE),
    ('L',  8, 6, 6, 4, 12, 12, TRUE),
    ('F', 12, 6, 12, 4, 12, 12, FALSE)
),
w(widget_key, display_name, category, description, data_source_key, required_tier, required_permission,
  required_module, required_roles, sz, implementation_status) AS (VALUES
-- ── Business: widgets the synthesizer already knows ──
('POS_GRID','High-Speed POS Grid','Sales & Revenue','Touch-first point-of-sale grid.','pos_transactions','business',NULL,'pos',ARRAY[]::TEXT[],'L','available'),
('QUOTATION_INVOICE','Quotation & Proforma Generator','Sales & Revenue','Quotations and proforma invoices convertible to invoices.','canonical_invoices','business',NULL,'invoicing',ARRAY[]::TEXT[],'M','available'),
('RECURRING_BILLING','Recurring Billing & Invoicing','Sales & Revenue','Scheduled recurring invoices.','canonical_invoices','business',NULL,'invoicing',ARRAY[]::TEXT[],'M','available'),
('TABLE_TAB_MANAGER','Table & Tab Manager','Sales & Revenue','Open tabs and table orders for food and beverage venues.','pos_transactions','business',NULL,'pos',ARRAY[]::TEXT[],'L','available'),
('DEBT_LEDGER','Customer Debt Ledger (Kitabu cha Madeni)','Credit, Debt & Payments','Customer credit balances and repayments.','business_entities','business',NULL,NULL,ARRAY[]::TEXT[],'M','available'),
('STOCK_COUNTER','Stock Counter & Low-Stock Alerts','Inventory & Production','Stock counts with low-stock alerts.','inventory_stock','business',NULL,'inventory',ARRAY[]::TEXT[],'M','available'),
('RECIPE_BOM','Recipe & BOM Coster','Inventory & Production','Recipe and bill-of-materials costing.','business_entities','business',NULL,'inventory',ARRAY[]::TEXT[],'M','available'),
('CONTAINER_DEPOSIT','Container & Bottle Deposit Tracker','Inventory & Production','Tracks returnable container deposits.','business_entities','business',NULL,NULL,ARRAY[]::TEXT[],'S','available'),
('ROUTE_TRACKER','Route & Trip Expense Tracker','Operations & Field','Per-route collections and trip expenses.','business_entities','business',NULL,NULL,ARRAY[]::TEXT[],'M','available'),
('METER_READING','Utility Meter Reading Logger','Operations & Field','Utility meter readings and recharge billing.','business_entities','business',NULL,NULL,ARRAY[]::TEXT[],'M','available'),
('MPESA_FLOAT_GRID','Float Rebalancing Grid','Operations & Field','Agent e-value and cash float balances with rebalancing prompts.','treasury_accounts','business',NULL,NULL,ARRAY[]::TEXT[],'M','available'),
('SHIFT_CASHDROP','Blind Shift Cash-Drop','Staff, Labor & Shift','Blind cash drop and shift reconciliation.','pos_sessions','business',NULL,'pos',ARRAY[]::TEXT[],'M','available'),
('PAYROLL_VIBARUA','Daily Wage / Piece-Rate Calculator (Vibarua)','Staff, Labor & Shift','Casual daily-wage and piece-rate pay runs.','payroll_runs','business','manage_payroll','payroll',ARRAY['owner','admin']::TEXT[],'M','available'),
('PAYROLL_STANDARD','Standard Payroll & Statutory Taxes','Staff, Labor & Shift','Monthly payroll with statutory deductions.','payroll_runs','business','manage_payroll','payroll',ARRAY['owner','admin']::TEXT[],'M','available'),
('COMMISSION_SPLIT','Commission & Target Splitter','Staff, Labor & Shift','Commission and target-based pay splits.','business_entities','business',NULL,NULL,ARRAY[]::TEXT[],'M','available'),
('BOOKING_SCHEDULER','Appointment Scheduler','Sales & Revenue','Appointment and booking calendar.','business_entities','business',NULL,NULL,ARRAY[]::TEXT[],'L','available'),
-- shared by business (chama/SACCO) and institutional (SACCO / pension)
('MEMBER_LEDGER','Member Ledger','Credit, Debt & Payments','Member contributions, loans and balances.','sacco_members','any',NULL,NULL,ARRAY[]::TEXT[],'L','available'),
-- ── Business: named in the platform doc, not yet built ──
('BARCODE_SCANNER','Barcode / SKU Scanner','Sales & Revenue','Camera or scanner SKU capture for POS and stock.','inventory_products','business',NULL,'inventory',ARRAY[]::TEXT[],'S','planned'),
('WEIGHT_SCALE_INPUT','Weight & Scale Input','Sales & Revenue','Weight-priced sales from a connected scale.','inventory_products','business',NULL,'pos',ARRAY[]::TEXT[],'S','planned'),
('DEBT_REMINDERS','Automated SMS/WhatsApp Debt Reminders','Credit, Debt & Payments','Scheduled debt reminders to customers.','business_entities','business',NULL,NULL,ARRAY[]::TEXT[],'M','planned'),
('LAYAWAY_TRACKER','Layaway / BNPL Tracker (Lipa Pole Pole)','Credit, Debt & Payments','Instalment layaway and buy-now-pay-later plans.','business_entities','business',NULL,NULL,ARRAY[]::TEXT[],'M','planned'),
('SUPPLIER_CREDIT','Supplier Credit & Bills Payable','Credit, Debt & Payments','Supplier balances and bills due.','canonical_invoices','business',NULL,NULL,ARRAY[]::TEXT[],'M','planned'),
('FRACTIONAL_SELLING','Bulk-Splitting / Fractional Selling','Inventory & Production','Sell and track pack splits (pima / goro goro).','inventory_products','business',NULL,'inventory',ARRAY[]::TEXT[],'S','planned'),
('WASTAGE_LOGGER','Wastage / Expiry / Spillage Logger','Inventory & Production','Log wastage, expiry and spillage against stock.','inventory_movements','business',NULL,'inventory',ARRAY[]::TEXT[],'S','planned'),
('JOB_CARD_TRACKER','Job-Card & Repair Tracker','Operations & Field','Job cards and repair status.','business_entities','business',NULL,NULL,ARRAY[]::TEXT[],'M','planned'),
('ETIMS_CONNECTOR','e-TIMS Fiscal Connector (KRA)','Tax & Compliance','Fiscal receipt submission to KRA e-TIMS.','canonical_invoices','business',NULL,'tax',ARRAY['owner','admin']::TEXT[],'S','planned'),
('TURNOVER_TAX_BUCKET','Turnover Tax / VAT Bucket','Tax & Compliance','Auto-reserves tax from each sale.','gl_accounts','business',NULL,'tax',ARRAY['owner','admin']::TEXT[],'S','planned'),
-- ── Institutional: platform doc section 6 ──
('CORE_LEDGER_VIEW','Core Ledger (multi-branch)','Core Ledger & Ops','Consolidated double-entry ledger view.','gl_journal_entries','institutional',NULL,'ledger',ARRAY[]::TEXT[],'F','planned'),
('BRANCH_TELLER_PORTAL','Branch / Teller Portal','Core Ledger & Ops','Cash drawer, ID verification and cross-sell prompts.','branches','institutional',NULL,'branch_ops',ARRAY[]::TEXT[],'L','planned'),
('BRANCH_CONSOLIDATION','Multi-Branch Consolidation & Rollup','Core Ledger & Ops','Branch and entity roll-up reporting.','branches','institutional',NULL,'ledger',ARRAY[]::TEXT[],'L','planned'),
('LOAN_ORIGINATION','Loan Origination','Origination & Credit','Applications, DTI calculators and document intake.','loan_applications','institutional',NULL,'loans',ARRAY[]::TEXT[],'L','planned'),
('UNDERWRITING_WORKBENCH','Underwriting Workbench','Origination & Credit','Risk scoring and approval workflow.','loan_applications','institutional',NULL,'underwriting',ARRAY[]::TEXT[],'L','planned'),
('CREDIT_COMMITTEE_QUEUE','Credit Committee Approval Queue','Origination & Credit','Applications awaiting committee decision.','loan_applications','institutional','approve_credit','loans',ARRAY['owner','admin']::TEXT[],'M','planned'),
('AML_SCREENING_DASHBOARD','AML Transaction Screening Dashboard','Compliance & Risk','Screening hits and cases over the CDD/EDD case tables.','cdd_edd_assessments','institutional',NULL,'aml',ARRAY['owner','admin']::TEXT[],'L','planned'),
('KYC_CASE_MANAGER','KYC Onboarding Case Manager','Compliance & Risk','KYC onboarding cases and their status.','cdd_edd_assessments','institutional',NULL,'kyc',ARRAY[]::TEXT[],'L','planned'),
('SENTINEL_RISK_DASHBOARD','Sentinel Risk Dashboard','Compliance & Risk','Alerts, playbooks and correlation from Sentinel.','sentinel_alerts','institutional',NULL,'risk',ARRAY[]::TEXT[],'L','planned'),
('REGULATORY_REPORT_EXPORTER','Regulatory Reporting Exporter','Compliance & Risk','Filing-format exports for the institution''s regulators.','gl_journal_entries','institutional',NULL,'reporting',ARRAY['owner','admin']::TEXT[],'M','planned'),
('TREASURY_LIQUIDITY_DASHBOARD','Liquidity & Treasury Dashboard','Treasury & Executive','Liquidity position and treasury accounts.','treasury_accounts','institutional',NULL,'treasury',ARRAY[]::TEXT[],'L','planned'),
('BOARD_EXEC_PACK','Board / Executive Reporting Pack','Treasury & Executive','Board-ready reporting pack.','gl_journal_entries','institutional',NULL,'reporting',ARRAY['owner','admin']::TEXT[],'M','planned'),
('CASHFLOW_FORECAST','Cash Flow Forecasting (multi-entity)','Treasury & Executive','Forward cash position across entities.','treasury_transactions','institutional',NULL,'treasury',ARRAY[]::TEXT[],'L','planned'),
('TENANT_BRANDING','Branding & White-Label','Tenant Administration','Logo, colours and domain.','tenant_branding','institutional',NULL,'tenant_admin',ARRAY['owner','admin']::TEXT[],'M','planned'),
('MODULE_ACTIVATION_GRID','Module / Widget Activation Grid','Tenant Administration','Turn modules and widgets on or off.','portal_configs','institutional',NULL,'tenant_admin',ARRAY['owner','admin']::TEXT[],'M','planned'),
('ORG_USER_ROLES','Org User & Role Management','Tenant Administration','The organisation''s own staff and roles.','tenant_members','institutional',NULL,'tenant_admin',ARRAY['owner','admin']::TEXT[],'M','planned'),
('BRANCH_STRUCTURE','Branch / Entity Structure','Tenant Administration','Branch and entity hierarchy.','branches','institutional',NULL,'tenant_admin',ARRAY['owner','admin']::TEXT[],'M','planned'),
('INTEGRATION_CONNECTIONS','Integration / MCP Connections','Tenant Administration','Manage external connections.','portal_configs','institutional',NULL,'tenant_admin',ARRAY['owner','admin']::TEXT[],'M','planned'),
('USAGE_BILLING','Usage & Billing Visibility','Tenant Administration','Organisation usage and billing.','tenant_profiles','institutional',NULL,'tenant_admin',ARRAY['owner','admin']::TEXT[],'S','planned'),
-- ── Institutional: per-template (platform doc sections 5 / 9b) ──
('FX_RATE_MANAGER','FX Rate Manager','Treasury & Executive','Real-time buy/sell rate management.','treasury_accounts','institutional',NULL,'fx_rates',ARRAY[]::TEXT[],'M','planned'),
('DIVIDEND_ENGINE','Dividend Engine','Credit, Debt & Payments','Dividend and interest-rebate computation.','sacco_members','institutional',NULL,'dividends',ARRAY['owner','admin']::TEXT[],'M','planned'),
('POLICY_ADMIN','Policy Administration','Insurance','Policy lifecycle administration.','business_entities','institutional',NULL,'policy_admin',ARRAY[]::TEXT[],'L','planned'),
('CLAIMS_WORKBENCH','Claims Workbench','Insurance','Claims intake, adjudication and payment.','business_entities','institutional',NULL,'claims',ARRAY[]::TEXT[],'L','planned'),
('ACTUARIAL_RESERVES','Actuarial Reserves','Insurance','Reserve calculations.','gl_journal_entries','institutional',NULL,'actuarial',ARRAY['owner','admin']::TEXT[],'M','planned'),
('FUND_ACCOUNTING','Fund Accounting','Investments','Scheme fund accounting and valuation.','gl_journal_entries','institutional',NULL,'fund_accounting',ARRAY[]::TEXT[],'L','planned'),
('PORTFOLIO_ACCOUNTING','Portfolio Accounting','Investments','Holdings and portfolio valuation.','gl_journal_entries','institutional',NULL,'portfolio',ARRAY[]::TEXT[],'L','planned'),
('NAV_CALCULATOR','NAV Calculator','Investments','Net asset value calculation.','gl_journal_entries','institutional',NULL,'nav',ARRAY[]::TEXT[],'M','planned'),
('CLIENT_STATEMENTS','Client Statements','Investments','Periodic client statements.','gl_journal_entries','institutional',NULL,'portfolio',ARRAY[]::TEXT[],'M','planned'),
('BUDGET_VS_ACTUAL','Budget vs Actual','Public Sector & Non-profit','Budget variance by department or programme.','budgets','institutional',NULL,'budgeting',ARRAY[]::TEXT[],'L','planned'),
('PROCUREMENT_COMPLIANCE','Procurement Compliance','Public Sector & Non-profit','Procurement rule compliance checks.','purchase_orders','institutional',NULL,'procurement',ARRAY[]::TEXT[],'M','planned'),
('GRANT_TRACKER','Grant Tracker','Public Sector & Non-profit','Grants, restrictions and utilisation.','business_entities','institutional',NULL,'grants',ARRAY[]::TEXT[],'L','planned'),
('FEE_RECEIVABLES','Tuition / Fee Receivables','Public Sector & Non-profit','Student fee receivables at scale.','canonical_invoices','institutional',NULL,'receivables',ARRAY[]::TEXT[],'L','planned'),
('ENDOWMENT_TRACKER','Endowment Tracker','Public Sector & Non-profit','Endowment balances and returns.','gl_journal_entries','institutional',NULL,'endowment',ARRAY[]::TEXT[],'M','planned'),
('CLAIMS_RECONCILIATION','Insurer Claims Reconciliation (NHIF/SHIF)','Public Sector & Non-profit','Reconcile insurer claims to receipts.','canonical_invoices','institutional',NULL,'claims_reconciliation',ARRAY[]::TEXT[],'L','planned'),
-- ── Staff: new_additions.md Phase 3 ──
('LIVE_OPS_CONCURRENCY','Live Ops / Concurrency','Operations','Active sessions, WebSocket connections and active AI conversations.','observability_live_ops','staff','view_system_health',NULL,ARRAY['sre','devops_engineer','superadmin']::TEXT[],'M','planned'),
('INCIDENT_TIMELINE','Incident Timeline','Operations','Incident timeline as an installable dashboard widget.','incidents','staff','view_system_health',NULL,ARRAY['sre','devops_engineer','ciso','superadmin']::TEXT[],'L','planned'),
('CAPACITY_ONCALL','Capacity / On-Call','Operations','Capacity snapshot and on-call status.','capacity_snapshots','staff','view_system_health',NULL,ARRAY['sre','devops_engineer','superadmin']::TEXT[],'M','planned')
)
INSERT INTO widget_catalog
    (widget_key, display_name, category, description, data_source_key, required_tier, required_permission,
     required_module, required_roles, default_w, default_h, min_w, min_h, max_w, max_h, resizable, implementation_status)
SELECT w.widget_key, w.display_name, w.category, w.description, w.data_source_key, w.required_tier,
       w.required_permission, w.required_module, w.required_roles,
       s.dw, s.dh, s.minw, s.minh, s.maxw, s.maxh, s.rsz, w.implementation_status
FROM w JOIN sizes s ON s.sz = w.sz
ON CONFLICT (widget_key) DO NOTHING;

-- ── template -> widget mapping ───────────────────────────────
CREATE TABLE IF NOT EXISTS template_widgets (
    template_kind TEXT        NOT NULL,
    template_key  TEXT        NOT NULL,
    widget_key    TEXT        NOT NULL REFERENCES widget_catalog(widget_key) ON DELETE CASCADE,
    display_order INT         NOT NULL DEFAULT 0,
    is_default    BOOLEAN     NOT NULL DEFAULT TRUE,
    config        JSONB       NOT NULL DEFAULT '{}',
    created_at    TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    PRIMARY KEY (template_kind, template_key, widget_key),
    CONSTRAINT template_widgets_kind_chk CHECK (template_kind IN ('business','institutional'))
);
CREATE INDEX IF NOT EXISTS idx_template_widgets_widget ON template_widgets (widget_key);

COMMENT ON TABLE template_widgets IS
    'Template -> widget mapping (own widgets only; use resolved_template_widgets() for the inherited set).';

-- There is one catalog table per kind, so referential integrity is a trigger rather than an FK.
CREATE OR REPLACE FUNCTION template_widgets_validate() RETURNS TRIGGER
    LANGUAGE plpgsql AS $$
DECLARE
    found BOOLEAN;
BEGIN
    IF NEW.template_kind = 'business' THEN
        SELECT EXISTS (SELECT 1 FROM business_template_catalog WHERE template_key = NEW.template_key) INTO found;
    ELSIF NEW.template_kind = 'institutional' THEN
        SELECT EXISTS (SELECT 1 FROM institutional_template_catalog WHERE template_key = NEW.template_key) INTO found;
    ELSE
        RAISE EXCEPTION 'invalid template_kind %', NEW.template_kind USING ERRCODE = '23514';
    END IF;
    IF NOT found THEN
        RAISE EXCEPTION 'unknown % template %', NEW.template_kind, NEW.template_key USING ERRCODE = '23503';
    END IF;
    RETURN NEW;
END $$;

DROP TRIGGER IF EXISTS trg_template_widgets_validate ON template_widgets;
CREATE TRIGGER trg_template_widgets_validate
    BEFORE INSERT OR UPDATE OF template_kind, template_key ON template_widgets
    FOR EACH ROW EXECUTE FUNCTION template_widgets_validate();

INSERT INTO template_widgets (template_kind, template_key, widget_key, display_order)
SELECT 'business', c.template_key, e.elem->>'widget_key', COALESCE((e.elem->>'display_order')::INT, 0)
FROM business_template_catalog c, jsonb_array_elements(c.default_widgets) AS e(elem)
WHERE COALESCE(e.elem->>'widget_key','') <> ''
ON CONFLICT DO NOTHING;

INSERT INTO template_widgets (template_kind, template_key, widget_key, display_order)
SELECT 'institutional', c.template_key, e.elem->>'widget_key', COALESCE((e.elem->>'display_order')::INT, 0)
FROM institutional_template_catalog c, jsonb_array_elements(c.default_widgets) AS e(elem)
WHERE COALESCE(e.elem->>'widget_key','') <> ''
ON CONFLICT DO NOTHING;

-- Widgets of a template including everything inherited, nearest definition wins, joined to catalog metadata.
CREATE OR REPLACE FUNCTION resolved_template_widgets(p_kind TEXT, p_key TEXT)
    RETURNS TABLE (widget_key TEXT, display_order INT, inherited_from TEXT, display_name TEXT, category TEXT,
                   required_tier TEXT, implementation_status TEXT)
    LANGUAGE sql STABLE AS $$
    WITH ch AS (SELECT template_key, depth FROM template_chain(p_kind, p_key)),
    pick AS (
        SELECT DISTINCT ON (tw.widget_key) tw.widget_key, tw.display_order, tw.template_key, ch.depth
        FROM template_widgets tw JOIN ch ON ch.template_key = tw.template_key
        WHERE tw.template_kind = p_kind
        ORDER BY tw.widget_key, ch.depth DESC
    )
    SELECT (pick.widget_key)::TEXT,
           (row_number() OVER (ORDER BY pick.depth, pick.display_order, pick.widget_key) - 1)::INT,
           (pick.template_key)::TEXT, wc.display_name, wc.category, wc.required_tier, wc.implementation_status
    FROM pick JOIN widget_catalog wc ON wc.widget_key = pick.widget_key
    ORDER BY 2;
$$;

-- Gate: may a caller with this tier and roles use the widget? Roles empty on the widget = any role.
CREATE OR REPLACE FUNCTION widget_allowed(p_widget_key TEXT, p_tier TEXT, p_roles TEXT[] DEFAULT '{}')
    RETURNS BOOLEAN LANGUAGE sql STABLE AS $$
    SELECT COALESCE((
        SELECT (wc.required_tier = 'any' OR wc.required_tier = p_tier)
           AND (cardinality(wc.required_roles) = 0 OR wc.required_roles && COALESCE(p_roles, '{}'))
           AND wc.implementation_status <> 'deprecated'
        FROM widget_catalog wc WHERE wc.widget_key = p_widget_key), FALSE);
$$;

-- ── RLS: global read-only reference data ─────────────────────
ALTER TABLE widget_catalog   ENABLE ROW LEVEL SECURITY;
ALTER TABLE template_widgets ENABLE ROW LEVEL SECURITY;

DROP POLICY IF EXISTS catalog_read ON widget_catalog;
CREATE POLICY catalog_read ON widget_catalog AS PERMISSIVE FOR SELECT TO PUBLIC USING (TRUE);
DROP POLICY IF EXISTS bypass_rls ON widget_catalog;
CREATE POLICY bypass_rls ON widget_catalog AS PERMISSIVE FOR ALL TO senti_rls_bypass USING (TRUE) WITH CHECK (TRUE);

DROP POLICY IF EXISTS catalog_read ON template_widgets;
CREATE POLICY catalog_read ON template_widgets AS PERMISSIVE FOR SELECT TO PUBLIC USING (TRUE);
DROP POLICY IF EXISTS bypass_rls ON template_widgets;
CREATE POLICY bypass_rls ON template_widgets AS PERMISSIVE FOR ALL TO senti_rls_bypass USING (TRUE) WITH CHECK (TRUE);

DO $$ BEGIN
    IF EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'app_user') THEN
        GRANT SELECT ON widget_catalog, template_widgets TO app_user;
    END IF;
END $$;
