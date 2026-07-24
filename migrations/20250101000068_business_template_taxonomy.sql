-- migrations/20250101000068_business_template_taxonomy.sql
--
-- Task #239 (MSME/Institutional template+widget platform). Seeds the
-- top 12 highest-frequency Kenyan business templates (plan doc section
-- 3): Kiosk, Mini-Market, Hardware, Bakery, Restaurant, Bar, Matatu,
-- Salon/Kinyozi, M-Pesa Agent, Property Management, Chama/SACCO,
-- Agro-Vet. Two real pieces:
--
-- 1. Industry-specific chart-of-accounts extensions in
--    gl_account_templates (20250100000012 only ever seeded 'all' -
--    every business got the same generic COA regardless of what kind
--    of business it is). Only accounts genuinely unique to that
--    vertical are added here; the universal Kenya COA (cash, bank,
--    M-Pesa float, AR/AP, payroll statutory, VAT, etc.) already covers
--    the shared 80%.
-- 2. A new business_template_catalog table: the template registry the
--    onboarding flow (#241) and any "browse templates" UI reads from,
--    each with a default widget set from the plan doc's widget catalog
--    (section 4/6).

-- Idempotency fix alongside this seed: gl_account_templates had no
-- unique constraint despite 20250100000012's insert using
-- "ON CONFLICT DO NOTHING" (which is a silent no-op without a real
-- conflict target - re-running that migration would have duplicated
-- every row). Adding the constraint now makes both that seed and this
-- one's ON CONFLICT clauses actually work.
CREATE UNIQUE INDEX IF NOT EXISTS idx_gl_account_templates_unique
    ON gl_account_templates (industry, country, code);

INSERT INTO gl_account_templates (industry, country, code, name, account_type, account_subtype, normal_balance, is_system, sort_order) VALUES
-- Kiosk / Duka la Mtaani
('kiosk','KE','1045','Customer Credit (Madeni) Receivable', 'asset','current_asset','debit', FALSE,111),
('kiosk','KE','5015','Stock Shrinkage/Wastage',              'expense','operating',   'debit', FALSE,851),

-- Mini-Market & Supermarket
('mini_market','KE','5016','Shrinkage & Theft Loss',         'expense','operating',   'debit', FALSE,852),
('mini_market','KE','5017','Till Variance',                  'expense','operating',   'debit', FALSE,853),

-- Hardware Store
('hardware','KE','1046','Contractor Credit Receivable',      'asset','current_asset', 'debit', FALSE,112),
('hardware','KE','5018','Delivery & Freight Expense',        'expense','operating',   'debit', FALSE,831),

-- Bakery & Confectionery
('bakery','KE','1052','Raw Materials - Flour/Sugar/Yeast',   'asset','current_asset', 'debit', FALSE,116),
('bakery','KE','5019','Ingredient Wastage',                  'expense','operating',   'debit', FALSE,854),
('bakery','KE','2051','Customer Order Deposits',             'liability','current_liability','credit',FALSE,316),

-- Restaurant & Cafe
('restaurant','KE','1053','Raw Food Inventory',               'asset','current_asset', 'debit', FALSE,117),
('restaurant','KE','5021','Food Wastage & Spoilage',          'expense','operating',   'debit', FALSE,855),
('restaurant','KE','4021','Service Charge / Tips Revenue',    'revenue','revenue',     'credit',FALSE,603),

-- Bar, Club & Lounge
('bar','KE','1054','Liquor & Beverage Inventory',             'asset','current_asset', 'debit', FALSE,118),
('bar','KE','5022','Liquor Shrinkage (Tot Variance)',         'expense','operating',   'debit', FALSE,856),
('bar','KE','2052','Bottle/Crate Deposit Liability',          'liability','current_liability','credit',FALSE,317),

-- Matatu & Bus Fleet
('matatu','KE','4022','Route Fare Collections',               'revenue','revenue',     'credit',FALSE,604),
('matatu','KE','5023','Fuel Expense',                         'expense','operating',   'debit', FALSE,832),
('matatu','KE','5024','Stage Fees & County Levies',           'expense','operating',   'debit', FALSE,833),
('matatu','KE','2053','Driver/Conductor Wages Payable',       'liability','current_liability','credit',FALSE,318),

-- Kinyozi / Salon / Spa
('salon','KE','4023','Service Revenue - Chair Rental Split',  'revenue','revenue',     'credit',FALSE,605),
('salon','KE','2054','Stylist Commission Payable',            'liability','current_liability','credit',FALSE,319),

-- M-Pesa Agent & Bank Agent Shop
('mpesa_agent','KE','1021','M-Pesa E-Value Float',            'asset','current_asset', 'debit', FALSE,103),
('mpesa_agent','KE','4024','Agent Commission Income',         'revenue','other_income','credit',FALSE,611),

-- Property Management (Rentals, Bedsitters & Stalls)
('property_management','KE','4025','Rent Income',             'revenue','revenue',     'credit',FALSE,606),
('property_management','KE','2055','Tenant Security Deposits','liability','current_liability','credit',FALSE,320),
('property_management','KE','5025','Property Maintenance Expense','expense','operating','debit', FALSE,857),
('property_management','KE','1047','Utility Recharge Receivable','asset','current_asset','debit', FALSE,113),

-- Chama, Table Banking & SACCO Group
('chama_sacco','KE','2056','Member Contributions Liability', 'liability','current_liability','credit',FALSE,321),
('chama_sacco','KE','1048','Member Loans Receivable',         'asset','current_asset', 'debit', FALSE,114),
('chama_sacco','KE','4026','Loan Interest Income',            'revenue','other_income','credit',FALSE,612),

-- Agro-Vet & Farm Supply
('agro_vet','KE','1055','Chemicals & Feed Inventory',         'asset','current_asset', 'debit', FALSE,119),
('agro_vet','KE','1049','Farmer Seasonal Credit Receivable',  'asset','current_asset', 'debit', FALSE,115),
('agro_vet','KE','5026','Expired Stock Write-off',            'expense','operating',   'debit', FALSE,858)
ON CONFLICT (industry, country, code) DO NOTHING;

-- ── TEMPLATE CATALOG ─────────────────────────────────────────
-- Global registry (not tenant-scoped - a menu every tenant reads from),
-- read by the "select a business type" onboarding step and the
-- questionnaire/synthesizer flow (#241) when suggesting adjacent
-- templates to combine. default_widgets seeds installed_widgets when a
-- tenant applies a template (see apply_template handler).

CREATE TABLE IF NOT EXISTS business_template_catalog (
    template_key    TEXT        PRIMARY KEY,
    display_name    TEXT        NOT NULL,
    category        TEXT        NOT NULL,
    description     TEXT        NOT NULL DEFAULT '',
    default_widgets JSONB       NOT NULL DEFAULT '[]',
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

INSERT INTO business_template_catalog (template_key, display_name, category, description, default_widgets) VALUES
('kiosk', 'Kiosk / Duka la Mtaani', 'Retail & Wholesale',
 'Fast counter sales of everyday essentials, with heavy customer credit (madeni).',
 '[{"widget_key":"POS_GRID","display_order":0},{"widget_key":"DEBT_LEDGER","display_order":1}]'),

('mini_market', 'Mini-Market & Supermarket', 'Retail & Wholesale',
 'Multi-aisle retail with barcode scanning, aisle-bin inventory, and cashier shift reconciliation.',
 '[{"widget_key":"POS_GRID","display_order":0},{"widget_key":"STOCK_COUNTER","display_order":1},{"widget_key":"SHIFT_CASHDROP","display_order":2}]'),

('hardware', 'Hardware Store', 'Retail & Wholesale',
 'Quotation-to-invoice conversion, multi-unit sales, and contractor credit accounts.',
 '[{"widget_key":"QUOTATION_INVOICE","display_order":0},{"widget_key":"STOCK_COUNTER","display_order":1},{"widget_key":"DEBT_LEDGER","display_order":2}]'),

('bakery', 'Bakery & Confectionery', 'Food & Hospitality',
 'Recipe/BOM costing links raw ingredients to finished goods, plus order deposits.',
 '[{"widget_key":"POS_GRID","display_order":0},{"widget_key":"RECIPE_BOM","display_order":1},{"widget_key":"STOCK_COUNTER","display_order":2}]'),

('restaurant', 'Restaurant & Cafe', 'Food & Hospitality',
 'Table/tab management, recipe costing, and raw food inventory tracking.',
 '[{"widget_key":"TABLE_TAB_MANAGER","display_order":0},{"widget_key":"RECIPE_BOM","display_order":1},{"widget_key":"STOCK_COUNTER","display_order":2}]'),

('bar', 'Bar, Club & Lounge', 'Food & Hospitality',
 'Tab management, bottle/crate deposit tracking, and liquor shrinkage monitoring.',
 '[{"widget_key":"TABLE_TAB_MANAGER","display_order":0},{"widget_key":"CONTAINER_DEPOSIT","display_order":1},{"widget_key":"STOCK_COUNTER","display_order":2}]'),

('matatu', 'Matatu & Bus Fleet', 'Transport & Logistics',
 'Route and stage revenue tracking with fuel/levy deductions and crew target splits.',
 '[{"widget_key":"ROUTE_TRACKER","display_order":0},{"widget_key":"SHIFT_CASHDROP","display_order":1},{"widget_key":"COMMISSION_SPLIT","display_order":2}]'),

('salon', 'Kinyozi / Salon / Spa', 'Specialized Services & Trades',
 'Booth rental or commission splits between the house and stylist, plus appointment scheduling.',
 '[{"widget_key":"BOOKING_SCHEDULER","display_order":0},{"widget_key":"COMMISSION_SPLIT","display_order":1}]'),

('mpesa_agent', 'M-Pesa Agent & Bank Agent Shop', 'Specialized Services & Trades',
 'Float/e-value rebalancing and daily commission calculation.',
 '[{"widget_key":"MPESA_FLOAT_GRID","display_order":0},{"widget_key":"POS_GRID","display_order":1}]'),

('property_management', 'Property Management (Rentals, Bedsitters & Stalls)', 'Real Estate, Agriculture & Institutions',
 'Automated monthly rent invoicing and utility meter reading apportionment.',
 '[{"widget_key":"METER_READING","display_order":0},{"widget_key":"DEBT_LEDGER","display_order":1}]'),

('chama_sacco', 'Chama, Table Banking & SACCO Group', 'Real Estate, Agriculture & Institutions',
 'Member contribution ledgers and revolving short-term loan tracking.',
 '[{"widget_key":"MEMBER_LEDGER","display_order":0},{"widget_key":"DEBT_LEDGER","display_order":1}]'),

('agro_vet', 'Agro-Vet & Farm Supply', 'Retail & Wholesale',
 'Chemical/feed expiry tracking with seasonal credit lines for farmers.',
 '[{"widget_key":"POS_GRID","display_order":0},{"widget_key":"STOCK_COUNTER","display_order":1},{"widget_key":"DEBT_LEDGER","display_order":2}]')

ON CONFLICT (template_key) DO NOTHING;
