-- migrations/20250101000113_institutional_template_catalog.sql
--
-- new_additions.md Phase 1 item 3: institutional template catalog. business_template_catalog (migration 68)
-- only covers Business; this is the parallel table for Institutional, same core shape (template_key,
-- display_name, category, description, default_widgets, terminology, ai_domain_hints) plus the things an
-- institution has that a shop does not: regulators and module list. Lifecycle (status) and inheritance
-- (parent_template_key) follow migration 112 and reuse its guard trigger and template_chain().
--
-- Template list is the one in docs/architecture/msme_institutional_template_platform.md sections 5 and 9b.
-- Regulators are restricted by CHECK to real Kenyan supervisors: CBK (banks, deposit-taking MFIs, forex
-- bureaus, digital credit providers), SASRA (deposit-taking SACCOs), IRA (insurers), RBA (retirement
-- benefits schemes), CMA (capital markets: fund/asset managers, REITs). Templates with no real
-- single-regulator mapping in that set carry an empty array rather than an invented one.
--
-- Two abstract bases (is_abstract) carry shared widgets/modules and are hidden from browse:
--   institution_base          core ledger, reporting, tenant administration
--   lending_institution_base  + loan origination, AML/KYC, Sentinel, treasury (bank/MFI/lender/DFI extend it)
--
-- RLS: global read-only reference data (see migration 112).

CREATE TABLE IF NOT EXISTS institutional_template_catalog (
    template_key        TEXT        PRIMARY KEY,
    display_name        TEXT        NOT NULL,
    category            TEXT        NOT NULL,
    description         TEXT        NOT NULL DEFAULT '',
    default_widgets     JSONB       NOT NULL DEFAULT '[]',
    modules             TEXT[]      NOT NULL DEFAULT '{}',
    regulators          TEXT[]      NOT NULL DEFAULT '{}',
    country             TEXT        NOT NULL DEFAULT 'KE',
    terminology         JSONB       NOT NULL DEFAULT '{}',
    ai_domain_hints     TEXT[]      NOT NULL DEFAULT '{}',
    parent_template_key TEXT        REFERENCES institutional_template_catalog(template_key) ON DELETE SET NULL,
    is_abstract         BOOLEAN     NOT NULL DEFAULT FALSE,
    status              TEXT        NOT NULL DEFAULT 'published',
    version             INT         NOT NULL DEFAULT 1,
    published_at        TIMESTAMPTZ,
    deprecated_at       TIMESTAMPTZ,
    replaced_by         TEXT,
    created_at          TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at          TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CONSTRAINT institutional_template_status_chk CHECK (status IN ('draft','published','deprecated')),
    CONSTRAINT institutional_template_no_self_parent_chk
        CHECK (parent_template_key IS NULL OR parent_template_key <> template_key),
    CONSTRAINT institutional_template_regulators_chk
        CHECK (regulators <@ ARRAY['CBK','SASRA','IRA','RBA','CMA']::TEXT[]),
    CONSTRAINT institutional_template_version_chk CHECK (version >= 1),
    CONSTRAINT institutional_template_widgets_array_chk CHECK (jsonb_typeof(default_widgets) = 'array')
);

CREATE INDEX IF NOT EXISTS idx_institutional_template_parent ON institutional_template_catalog (parent_template_key);
CREATE INDEX IF NOT EXISTS idx_institutional_template_status ON institutional_template_catalog (status, category);
CREATE INDEX IF NOT EXISTS idx_institutional_template_regulators ON institutional_template_catalog USING GIN (regulators);

COMMENT ON TABLE  institutional_template_catalog IS
    'Institutional template registry (banks, SACCOs, MFIs, insurers, pension schemes, capital-market firms, ...). Same shape as business_template_catalog plus modules/regulators.';
COMMENT ON COLUMN institutional_template_catalog.modules IS 'Backend/portal modules the template turns on (treasury, claims, underwriting, ...).';
COMMENT ON COLUMN institutional_template_catalog.regulators IS 'Supervisory bodies the template reports to; restricted to CBK, SASRA, IRA, RBA, CMA.';
COMMENT ON COLUMN institutional_template_catalog.is_abstract IS 'Inheritance base only; not offered for selection or browse.';

DROP TRIGGER IF EXISTS trg_template_parent_guard ON institutional_template_catalog;
CREATE TRIGGER trg_template_parent_guard
    BEFORE INSERT OR UPDATE OF parent_template_key ON institutional_template_catalog
    FOR EACH ROW EXECUTE FUNCTION template_parent_guard('institutional_template_catalog');

DROP TRIGGER IF EXISTS trg_template_lifecycle_touch ON institutional_template_catalog;
CREATE TRIGGER trg_template_lifecycle_touch
    BEFORE INSERT OR UPDATE ON institutional_template_catalog
    FOR EACH ROW EXECUTE FUNCTION template_lifecycle_touch();

-- ── seed ─────────────────────────────────────────────────────
-- Bases first (children reference them).
INSERT INTO institutional_template_catalog
    (template_key, display_name, category, description, default_widgets, modules, regulators, terminology, ai_domain_hints, parent_template_key, is_abstract) VALUES
('institution_base', 'Institution (base)', 'Base',
 'Shared core of every institutional workspace: consolidated ledger, board reporting and org-side tenant administration.',
 '[{"widget_key":"CORE_LEDGER_VIEW","display_order":0},{"widget_key":"BRANCH_CONSOLIDATION","display_order":1},{"widget_key":"REGULATORY_REPORT_EXPORTER","display_order":2},{"widget_key":"BOARD_EXEC_PACK","display_order":3},{"widget_key":"TENANT_BRANDING","display_order":4},{"widget_key":"MODULE_ACTIVATION_GRID","display_order":5},{"widget_key":"ORG_USER_ROLES","display_order":6},{"widget_key":"BRANCH_STRUCTURE","display_order":7},{"widget_key":"INTEGRATION_CONNECTIONS","display_order":8},{"widget_key":"USAGE_BILLING","display_order":9}]',
 ARRAY['ledger','reporting','tenant_admin'], ARRAY[]::TEXT[],
 '{}', ARRAY[]::TEXT[], NULL, TRUE),
('lending_institution_base', 'Lending Institution (base)', 'Base',
 'Shared core of lenders: origination, credit committee, AML/KYC, Sentinel risk and treasury.',
 '[{"widget_key":"LOAN_ORIGINATION","display_order":0},{"widget_key":"CREDIT_COMMITTEE_QUEUE","display_order":1},{"widget_key":"AML_SCREENING_DASHBOARD","display_order":2},{"widget_key":"KYC_CASE_MANAGER","display_order":3},{"widget_key":"SENTINEL_RISK_DASHBOARD","display_order":4},{"widget_key":"TREASURY_LIQUIDITY_DASHBOARD","display_order":5},{"widget_key":"CASHFLOW_FORECAST","display_order":6}]',
 ARRAY['loans','aml','kyc','risk','treasury'], ARRAY[]::TEXT[],
 '{"customer":"customer","loan":"loan"}', ARRAY['credit risk and provisioning','AML/KYC screening','liquidity management'],
 'institution_base', TRUE)
ON CONFLICT (template_key) DO NOTHING;

INSERT INTO institutional_template_catalog
    (template_key, display_name, category, description, default_widgets, modules, regulators, terminology, ai_domain_hints, parent_template_key) VALUES
('bank', 'Bank', 'Banking & Credit',
 'Full core ledger, branch/teller operations, loan origination, AML/KYC and treasury for a licensed bank.',
 '[{"widget_key":"BRANCH_TELLER_PORTAL","display_order":0},{"widget_key":"UNDERWRITING_WORKBENCH","display_order":1}]',
 ARRAY['ledger','branch_ops','loans','underwriting','aml','kyc','risk','treasury','compliance','reporting'],
 ARRAY['CBK'],
 '{"customer":"customer","account":"account"}',
 ARRAY['treasury and liquidity management','Basel capital and risk-weighted assets','AML/CFT transaction monitoring','CBK prudential returns'],
 'lending_institution_base'),
('microfinance_institution', 'Microfinance Institution', 'Banking & Credit',
 'Group and individual micro-lending with branch collections, AML/KYC and regulatory returns.',
 '[{"widget_key":"BRANCH_TELLER_PORTAL","display_order":0}]',
 ARRAY['ledger','branch_ops','loans','aml','kyc','risk','treasury','compliance','reporting'],
 ARRAY['CBK'],
 '{"customer":"client","loan":"micro-loan"}',
 ARRAY['group lending and repayment collections','portfolio at risk (PAR) monitoring','client over-indebtedness checks'],
 'lending_institution_base'),
('digital_lender', 'Digital Lender / Mobile Lending Platform', 'Banking & Credit',
 'High-volume micro-loan origination with automated scoring and digital-credit regulatory reporting.',
 '[]',
 ARRAY['ledger','loans','underwriting','aml','kyc','risk','compliance','reporting'],
 ARRAY['CBK'],
 '{"customer":"borrower","loan":"digital loan"}',
 ARRAY['automated credit scoring','high-volume micro-loan origination','digital credit provider reporting'],
 'lending_institution_base'),
('dfi', 'Development Finance Institution', 'Banking & Credit',
 'Blended-finance fund accounting, concessional loan tracking and donor covenant reporting.',
 '[]',
 ARRAY['ledger','loans','risk','treasury','compliance','reporting','donor_reporting'],
 ARRAY[]::TEXT[],
 '{"customer":"investee","loan":"concessional loan"}',
 ARRAY['blended-finance fund accounting','concessional loan tracking','donor covenant compliance'],
 'lending_institution_base'),
('forex_bureau', 'Forex Bureau', 'Banking & Credit',
 'Real-time rate management with higher-intensity AML screening than a bank branch.',
 '[{"widget_key":"FX_RATE_MANAGER","display_order":0},{"widget_key":"AML_SCREENING_DASHBOARD","display_order":1},{"widget_key":"KYC_CASE_MANAGER","display_order":2},{"widget_key":"REGULATORY_REPORT_EXPORTER","display_order":3}]',
 ARRAY['ledger','fx_rates','aml','kyc','compliance','reporting'],
 ARRAY['CBK'],
 '{"customer":"customer","rate":"exchange rate"}',
 ARRAY['foreign exchange rate and spread management','heightened AML screening (FX is a common laundering vector)','daily cash position by currency'],
 'institution_base'),
('sacco_federation', 'SACCO Federation / Umbrella Body', 'Cooperatives & Savings',
 'Member contributions, revolving loans, dividend engine and multi-branch consolidation.',
 '[{"widget_key":"MEMBER_LEDGER","display_order":0},{"widget_key":"LOAN_ORIGINATION","display_order":1},{"widget_key":"DIVIDEND_ENGINE","display_order":2},{"widget_key":"KYC_CASE_MANAGER","display_order":3}]',
 ARRAY['ledger','members','loans','dividends','kyc','compliance','reporting'],
 ARRAY['SASRA'],
 '{"customer":"member","loan":"member loan","deposit":"share/deposit contribution"}',
 ARRAY['member contributions and share capital','revolving member loans','dividend and interest-rebate computation','SASRA returns'],
 'institution_base'),
('sacco_apex_body', 'Cooperative Union / SACCO Apex Body', 'Cooperatives & Savings',
 'Oversight and consolidation layer over multiple affiliated SACCOs.',
 '[{"widget_key":"MEMBER_LEDGER","display_order":0},{"widget_key":"SENTINEL_RISK_DASHBOARD","display_order":1}]',
 ARRAY['ledger','members','consolidation','risk','compliance','reporting'],
 ARRAY['SASRA'],
 '{"customer":"affiliate SACCO","member":"affiliate SACCO"}',
 ARRAY['multi-SACCO consolidation','affiliate health and risk monitoring','SASRA reporting roll-up'],
 'institution_base'),
('insurance_company', 'Insurance Company / Underwriter', 'Insurance & Pensions',
 'Policy administration, claims, underwriting and actuarial reserves.',
 '[{"widget_key":"POLICY_ADMIN","display_order":0},{"widget_key":"CLAIMS_WORKBENCH","display_order":1},{"widget_key":"UNDERWRITING_WORKBENCH","display_order":2},{"widget_key":"ACTUARIAL_RESERVES","display_order":3},{"widget_key":"SENTINEL_RISK_DASHBOARD","display_order":4}]',
 ARRAY['ledger','policy_admin','claims','underwriting','actuarial','risk','compliance','reporting'],
 ARRAY['IRA'],
 '{"customer":"policyholder","sale":"premium","loan":"policy loan"}',
 ARRAY['claims adjudication and fraud review','underwriting and risk selection','actuarial reserving (IBNR)','IRA solvency and filing returns'],
 'institution_base'),
('pension_fund_administrator', 'Pension Fund Administrator', 'Insurance & Pensions',
 'Member contributions, fund accounting and retirement-benefits regulatory reporting.',
 '[{"widget_key":"MEMBER_LEDGER","display_order":0},{"widget_key":"FUND_ACCOUNTING","display_order":1},{"widget_key":"KYC_CASE_MANAGER","display_order":2}]',
 ARRAY['ledger','members','fund_accounting','compliance','reporting'],
 ARRAY['RBA'],
 '{"customer":"member","deposit":"contribution"}',
 ARRAY['scheme member contributions and benefits','fund accounting and unit valuation','RBA reporting'],
 'institution_base'),
('asset_manager', 'Investment / Asset Manager', 'Capital Markets',
 'Portfolio accounting, NAV calculation and client statements for a licensed fund or asset manager.',
 '[{"widget_key":"PORTFOLIO_ACCOUNTING","display_order":0},{"widget_key":"NAV_CALCULATOR","display_order":1},{"widget_key":"CLIENT_STATEMENTS","display_order":2},{"widget_key":"KYC_CASE_MANAGER","display_order":3},{"widget_key":"AML_SCREENING_DASHBOARD","display_order":4}]',
 ARRAY['ledger','portfolio','nav','aml','kyc','compliance','reporting'],
 ARRAY['CMA'],
 '{"customer":"client","stock":"holdings"}',
 ARRAY['portfolio valuation and NAV','client mandate compliance','CMA reporting'],
 'institution_base'),
('reit_property_fund', 'Real Estate Investment Fund / Property Portfolio', 'Capital Markets',
 'Multi-property consolidation and investor distributions for a large property portfolio or REIT.',
 '[{"widget_key":"PORTFOLIO_ACCOUNTING","display_order":0},{"widget_key":"NAV_CALCULATOR","display_order":1},{"widget_key":"CLIENT_STATEMENTS","display_order":2}]',
 ARRAY['ledger','portfolio','nav','property','compliance','reporting'],
 ARRAY['CMA'],
 '{"customer":"investor","sale":"rent"}',
 ARRAY['multi-property consolidation','investor distributions','property valuation and NAV'],
 'institution_base'),
('county_treasury', 'Government Agency / County Treasury', 'Public Sector & Non-profit',
 'Public fund accounting, budget-versus-actual and procurement compliance.',
 '[{"widget_key":"BUDGET_VS_ACTUAL","display_order":0},{"widget_key":"PROCUREMENT_COMPLIANCE","display_order":1}]',
 ARRAY['ledger','budgeting','procurement','compliance','reporting'],
 ARRAY[]::TEXT[],
 '{"customer":"department","sale":"revenue"}',
 ARRAY['public fund accounting','budget vs actual variance','procurement compliance'],
 'institution_base'),
('ngo_donor_fund', 'NGO / Donor Fund', 'Public Sector & Non-profit',
 'Grant tracking, donor restricted-fund accounting and programme budget reporting.',
 '[{"widget_key":"GRANT_TRACKER","display_order":0},{"widget_key":"BUDGET_VS_ACTUAL","display_order":1}]',
 ARRAY['ledger','grants','budgeting','donor_reporting','reporting'],
 ARRAY[]::TEXT[],
 '{"customer":"donor","sale":"grant income"}',
 ARRAY['donor restricted-fund accounting','grant utilisation tracking','programme budget reporting'],
 'institution_base'),
('university_finance', 'University / Large Institution Finance Office', 'Public Sector & Non-profit',
 'Multi-department budget consolidation, tuition/fee receivables at scale and endowment tracking.',
 '[{"widget_key":"BUDGET_VS_ACTUAL","display_order":0},{"widget_key":"FEE_RECEIVABLES","display_order":1},{"widget_key":"ENDOWMENT_TRACKER","display_order":2}]',
 ARRAY['ledger','budgeting','receivables','endowment','reporting'],
 ARRAY[]::TEXT[],
 '{"customer":"student","sale":"tuition fee"}',
 ARRAY['multi-department budget consolidation','tuition and fee receivables','endowment tracking'],
 'institution_base'),
('hospital_network', 'Hospital / Health Network Finance', 'Public Sector & Non-profit',
 'Insurance claims reconciliation (NHIF/SHIF) and multi-facility consolidation.',
 '[{"widget_key":"CLAIMS_RECONCILIATION","display_order":0}]',
 ARRAY['ledger','claims_reconciliation','receivables','reporting'],
 ARRAY[]::TEXT[],
 '{"customer":"patient","sale":"patient billing"}',
 ARRAY['insurer claims reconciliation (NHIF/SHIF)','patient billing and receivables','multi-facility consolidation'],
 'institution_base')
ON CONFLICT (template_key) DO NOTHING;

-- ── flatten an institutional template ────────────────────────
-- Same merge rules as resolve_business_template, plus modules and regulators unioned up the chain.
CREATE OR REPLACE FUNCTION resolve_institutional_template(p_key TEXT)
    RETURNS TABLE (template_key TEXT, widgets JSONB, modules TEXT[], regulators TEXT[],
                   terminology JSONB, ai_domain_hints TEXT[], chain TEXT[])
    LANGUAGE sql STABLE AS $$
    WITH ch AS (
        SELECT c.template_key, c.depth, t.default_widgets, t.modules, t.regulators, t.terminology, t.ai_domain_hints
        FROM template_chain('institutional', p_key) c
        JOIN institutional_template_catalog t ON t.template_key = c.template_key
    ),
    w AS (
        SELECT DISTINCT ON (e.elem->>'widget_key')
               e.elem, ch.depth, COALESCE((e.elem->>'display_order')::INT, 0) AS ord
        FROM ch, jsonb_array_elements(ch.default_widgets) AS e(elem)
        WHERE COALESCE(e.elem->>'widget_key', '') <> ''
        ORDER BY e.elem->>'widget_key', ch.depth DESC
    ),
    ordered AS (
        SELECT elem, row_number() OVER (ORDER BY depth, ord, elem->>'widget_key') - 1 AS n FROM w
    ),
    hints AS (
        SELECT array_agg(h ORDER BY first_pos) AS arr FROM (
            SELECT h, min(ch.depth * 1000 + o) AS first_pos
            FROM ch, unnest(ch.ai_domain_hints) WITH ORDINALITY AS u(h, o)
            GROUP BY h) s
    )
    SELECT p_key,
           COALESCE((SELECT jsonb_agg(jsonb_set(elem, '{display_order}', to_jsonb(n::INT)) ORDER BY n) FROM ordered), '[]'::JSONB),
           COALESCE((SELECT array_agg(DISTINCT x ORDER BY x) FROM ch, unnest(ch.modules) x), ARRAY[]::TEXT[]),
           COALESCE((SELECT array_agg(DISTINCT x ORDER BY x) FROM ch, unnest(ch.regulators) x), ARRAY[]::TEXT[]),
           COALESCE((SELECT jsonb_object_agg(k, v) FROM (
                SELECT DISTINCT ON (kv.key) kv.key AS k, kv.value AS v
                FROM ch, jsonb_each(ch.terminology) kv
                ORDER BY kv.key, ch.depth DESC) s), '{}'::JSONB),
           COALESCE((SELECT arr FROM hints), ARRAY[]::TEXT[]),
           (SELECT array_agg(ch.template_key ORDER BY ch.depth) FROM ch)
    WHERE EXISTS (SELECT 1 FROM ch);
$$;

CREATE OR REPLACE VIEW institutional_template_browse AS
SELECT c.template_key, c.display_name, c.category, c.description, c.parent_template_key, c.version,
       r.widgets AS resolved_widgets, r.modules AS resolved_modules, r.regulators AS resolved_regulators,
       r.terminology AS resolved_terminology, r.ai_domain_hints AS resolved_ai_domain_hints
FROM institutional_template_catalog c
CROSS JOIN LATERAL resolve_institutional_template(c.template_key) r
WHERE c.status = 'published' AND NOT c.is_abstract;

-- ── RLS: global read-only catalog ────────────────────────────
ALTER TABLE institutional_template_catalog ENABLE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS catalog_read ON institutional_template_catalog;
CREATE POLICY catalog_read ON institutional_template_catalog
    AS PERMISSIVE FOR SELECT TO PUBLIC USING (TRUE);
DROP POLICY IF EXISTS bypass_rls ON institutional_template_catalog;
CREATE POLICY bypass_rls ON institutional_template_catalog
    AS PERMISSIVE FOR ALL TO senti_rls_bypass USING (TRUE) WITH CHECK (TRUE);

DO $$ BEGIN
    IF EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'app_user') THEN
        GRANT SELECT ON institutional_template_catalog TO app_user;
    END IF;
END $$;
