-- migrations/20250101000012_extended_sentibusiness.sql

-- ===============================================================
-- GL + DOUBLE-ENTRY ACCOUNTING ENGINE
-- ===============================================================

CREATE TABLE IF NOT EXISTS gl_accounts (
    account_id      UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id       TEXT        NOT NULL,
    code            TEXT        NOT NULL,
    name            TEXT        NOT NULL,
    account_type    TEXT        NOT NULL,  -- asset|liability|equity|revenue|expense|contra
    account_subtype TEXT,                  -- current_asset|fixed_asset|current_liability|etc
    parent_id       UUID        REFERENCES gl_accounts(account_id),
    currency        TEXT        NOT NULL DEFAULT 'KES',
    is_active       BOOLEAN     NOT NULL DEFAULT TRUE,
    is_system       BOOLEAN     NOT NULL DEFAULT FALSE,  -- system accounts cannot be deleted
    is_reconcilable BOOLEAN     NOT NULL DEFAULT FALSE,
    normal_balance  TEXT        NOT NULL DEFAULT 'debit', -- debit|credit
    description     TEXT,
    tags            TEXT[]      NOT NULL DEFAULT '{}',
    external_ids    JSONB       NOT NULL DEFAULT '{}',   -- ERP mappings
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at      TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE(tenant_id, code)
);
CREATE INDEX idx_gl_acc_tenant  ON gl_accounts(tenant_id, is_active);
CREATE INDEX idx_gl_acc_type    ON gl_accounts(tenant_id, account_type);
CREATE INDEX idx_gl_acc_parent  ON gl_accounts(parent_id);

-- Kenya standard chart of accounts seed (per tenant on onboarding)
CREATE TABLE IF NOT EXISTS gl_account_templates (
    template_id     UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    industry        TEXT        NOT NULL DEFAULT 'all',
    country         TEXT        NOT NULL DEFAULT 'KE',
    code            TEXT        NOT NULL,
    name            TEXT        NOT NULL,
    account_type    TEXT        NOT NULL,
    account_subtype TEXT,
    normal_balance  TEXT        NOT NULL DEFAULT 'debit',
    is_system       BOOLEAN     NOT NULL DEFAULT FALSE,
    sort_order      INT         NOT NULL DEFAULT 0
);

-- Kenya standard chart of accounts
INSERT INTO gl_account_templates (industry, country, code, name, account_type, account_subtype, normal_balance, is_system, sort_order) VALUES
-- ASSETS
('all','KE','1000','Current Assets',              'asset','current_asset',     'debit', TRUE, 100),
('all','KE','1010','Cash on Hand',                'asset','current_asset',     'debit', TRUE, 101),
('all','KE','1020','M-Pesa Float',                'asset','current_asset',     'debit', TRUE, 102),
('all','KE','1030','Bank - KCB',                  'asset','current_asset',     'debit', FALSE,103),
('all','KE','1031','Bank - Equity',               'asset','current_asset',     'debit', FALSE,104),
('all','KE','1032','Bank - Cooperative',          'asset','current_asset',     'debit', FALSE,105),
('all','KE','1040','Accounts Receivable',         'asset','current_asset',     'debit', TRUE, 110),
('all','KE','1050','Inventory',                   'asset','current_asset',     'debit', FALSE,115),
('all','KE','1060','Prepaid Expenses',            'asset','current_asset',     'debit', FALSE,120),
('all','KE','1070','Input VAT Recoverable',       'asset','current_asset',     'debit', TRUE, 125),
('all','KE','1100','Non-Current Assets',          'asset','fixed_asset',       'debit', TRUE, 200),
('all','KE','1110','Property Plant Equipment',    'asset','fixed_asset',       'debit', FALSE,201),
('all','KE','1120','Accumulated Depreciation',    'asset','contra_asset',      'credit',TRUE, 202),
('all','KE','1130','Intangible Assets',           'asset','intangible_asset',  'debit', FALSE,210),
-- LIABILITIES
('all','KE','2000','Current Liabilities',         'liability','current_liability','credit',TRUE,300),
('all','KE','2010','Accounts Payable',            'liability','current_liability','credit',TRUE,301),
('all','KE','2020','Output VAT Payable',          'liability','current_liability','credit',TRUE,302),
('all','KE','2030','PAYE Payable',                'liability','current_liability','credit',TRUE,303),
('all','KE','2031','NHIF Payable',                'liability','current_liability','credit',TRUE,304),
('all','KE','2032','NSSF Payable',                'liability','current_liability','credit',TRUE,305),
('all','KE','2033','Housing Levy Payable',        'liability','current_liability','credit',TRUE,306),
('all','KE','2034','NITA Levy Payable',           'liability','current_liability','credit',TRUE,307),
('all','KE','2040','Accrued Expenses',            'liability','current_liability','credit',FALSE,310),
('all','KE','2050','Deferred Revenue',            'liability','current_liability','credit',FALSE,315),
('all','KE','2100','Non-Current Liabilities',     'liability','long_term_liability','credit',TRUE,400),
('all','KE','2110','Long-Term Loans',             'liability','long_term_liability','credit',FALSE,401),
-- EQUITY
('all','KE','3000','Equity',                      'equity','equity',           'credit',TRUE,500),
('all','KE','3010','Share Capital',               'equity','equity',           'credit',FALSE,501),
('all','KE','3020','Retained Earnings',           'equity','retained_earnings','credit',TRUE,502),
('all','KE','3030','Current Year Profit/Loss',    'equity','retained_earnings','credit',TRUE,503),
('all','KE','3040','Drawings',                    'equity','drawings',         'debit', FALSE,504),
-- REVENUE
('all','KE','4000','Revenue',                     'revenue','revenue',         'credit',TRUE,600),
('all','KE','4010','Sales Revenue',               'revenue','revenue',         'credit',TRUE,601),
('all','KE','4020','Service Revenue',             'revenue','revenue',         'credit',FALSE,602),
('all','KE','4030','Interest Income',             'revenue','other_income',    'credit',FALSE,610),
('all','KE','4040','Other Income',                'revenue','other_income',    'credit',FALSE,615),
-- EXPENSES
('all','KE','5000','Cost of Sales',               'expense','cogs',            'debit', TRUE,700),
('all','KE','5010','Cost of Goods Sold',          'expense','cogs',            'debit', FALSE,701),
('all','KE','5020','Direct Labour',               'expense','cogs',            'debit', FALSE,702),
('all','KE','5100','Operating Expenses',          'expense','operating',       'debit', TRUE,800),
('all','KE','5110','Salaries and Wages',          'expense','payroll',         'debit', FALSE,801),
('all','KE','5111','NSSF Employer Contribution',  'expense','payroll',         'debit', FALSE,802),
('all','KE','5112','NHIF Employer Contribution',  'expense','payroll',         'debit', FALSE,803),
('all','KE','5113','Housing Levy Employer',       'expense','payroll',         'debit', FALSE,804),
('all','KE','5120','Rent and Rates',              'expense','operating',       'debit', FALSE,810),
('all','KE','5130','Utilities',                   'expense','operating',       'debit', FALSE,815),
('all','KE','5140','Telephone and Internet',      'expense','operating',       'debit', FALSE,820),
('all','KE','5150','Marketing and Advertising',   'expense','operating',       'debit', FALSE,825),
('all','KE','5160','Travel and Transport',        'expense','operating',       'debit', FALSE,830),
('all','KE','5170','Depreciation Expense',        'expense','depreciation',    'debit', FALSE,835),
('all','KE','5180','Bank Charges',                'expense','finance',         'debit', FALSE,840),
('all','KE','5190','Interest Expense',            'expense','finance',         'debit', FALSE,845),
('all','KE','5200','Bad Debts',                   'expense','operating',       'debit', FALSE,850),
('all','KE','5210','Professional Fees',           'expense','operating',       'debit', FALSE,855),
('all','KE','5220','Insurance',                   'expense','operating',       'debit', FALSE,860),
('all','KE','5230','Stationery and Supplies',     'expense','operating',       'debit', FALSE,865),
('all','KE','5900','Income Tax Expense',          'expense','tax',             'debit', TRUE,900)
ON CONFLICT DO NOTHING;

-- Journal entries (double-entry core)
CREATE TABLE IF NOT EXISTS gl_journal_entries (
    journal_id      UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id       TEXT        NOT NULL,
    entry_number    TEXT        NOT NULL,
    date            DATE        NOT NULL,
    period          TEXT        NOT NULL,  -- YYYY-MM
    narration       TEXT        NOT NULL,
    reference       TEXT,
    source          TEXT        NOT NULL DEFAULT 'manual', -- manual|pos|payroll|bank|erp|mpesa|invoice|depreciation
    source_id       TEXT,                  -- FK to originating record
    total_debit     NUMERIC(18,2) NOT NULL DEFAULT 0,
    total_credit    NUMERIC(18,2) NOT NULL DEFAULT 0,
    currency        TEXT        NOT NULL DEFAULT 'KES',
    status          TEXT        NOT NULL DEFAULT 'posted', -- draft|posted|reversed|void
    reversed_by     UUID        REFERENCES gl_journal_entries(journal_id),
    reversal_of     UUID        REFERENCES gl_journal_entries(journal_id),
    created_by      TEXT,
    approved_by     TEXT,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX idx_jnl_tenant  ON gl_journal_entries(tenant_id, date DESC);
CREATE INDEX idx_jnl_period  ON gl_journal_entries(tenant_id, period);
CREATE INDEX idx_jnl_source  ON gl_journal_entries(source, source_id);
CREATE UNIQUE INDEX idx_jnl_number ON gl_journal_entries(tenant_id, entry_number);

-- Journal lines (each entry has at least 2 lines, debits = credits)
CREATE TABLE IF NOT EXISTS gl_journal_lines (
    line_id         UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    journal_id      UUID        NOT NULL REFERENCES gl_journal_entries(journal_id) ON DELETE CASCADE,
    account_id      UUID        NOT NULL REFERENCES gl_accounts(account_id),
    debit           NUMERIC(18,2) NOT NULL DEFAULT 0,
    credit          NUMERIC(18,2) NOT NULL DEFAULT 0,
    description     TEXT,
    cost_center     TEXT,
    project_code    TEXT,
    line_order      INT         NOT NULL DEFAULT 0
);
CREATE INDEX idx_jnl_lines_journal ON gl_journal_lines(journal_id);
CREATE INDEX idx_jnl_lines_account ON gl_journal_lines(account_id);

-- Account balances (materialized per period for fast reporting)
CREATE TABLE IF NOT EXISTS gl_account_balances (
    balance_id      UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id       TEXT        NOT NULL,
    account_id      UUID        NOT NULL REFERENCES gl_accounts(account_id),
    period          TEXT        NOT NULL,  -- YYYY-MM
    opening_balance NUMERIC(18,2) NOT NULL DEFAULT 0,
    total_debit     NUMERIC(18,2) NOT NULL DEFAULT 0,
    total_credit    NUMERIC(18,2) NOT NULL DEFAULT 0,
    closing_balance NUMERIC(18,2) NOT NULL DEFAULT 0,
    updated_at      TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE(account_id, period)
);
CREATE INDEX idx_gl_bal_tenant ON gl_account_balances(tenant_id, period);

-- Fiscal periods
CREATE TABLE IF NOT EXISTS fiscal_periods (
    period_id       UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id       TEXT        NOT NULL,
    period          TEXT        NOT NULL,  -- YYYY-MM
    year            INT         NOT NULL,
    month           INT         NOT NULL,
    start_date      DATE        NOT NULL,
    end_date        DATE        NOT NULL,
    status          TEXT        NOT NULL DEFAULT 'open', -- open|closed|locked
    closed_at       TIMESTAMPTZ,
    closed_by       TEXT,
    UNIQUE(tenant_id, period)
);

-- ===============================================================
-- POS ENGINE - VERTICAL-AGNOSTIC CORE + VERTICAL EXTENSIONS
-- ===============================================================

CREATE TABLE IF NOT EXISTS pos_terminals (
    terminal_id     UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id       TEXT        NOT NULL,
    branch_id       TEXT,
    name            TEXT        NOT NULL,
    vertical        TEXT        NOT NULL DEFAULT 'retail', -- retail|fnb|services|sacco|generic
    status          TEXT        NOT NULL DEFAULT 'active', -- active|offline|maintenance
    cash_float      NUMERIC(18,2) NOT NULL DEFAULT 0,
    currency        TEXT        NOT NULL DEFAULT 'KES',
    receipt_prefix  TEXT        NOT NULL DEFAULT 'RCT',
    last_active_at  TIMESTAMPTZ,
    config          JSONB       NOT NULL DEFAULT '{}',  -- vertical-specific config
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX idx_pos_terminal_tenant ON pos_terminals(tenant_id, status);

CREATE TABLE IF NOT EXISTS pos_sessions (
    session_id      UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    terminal_id     UUID        NOT NULL REFERENCES pos_terminals(terminal_id),
    tenant_id       TEXT        NOT NULL,
    cashier_id      TEXT        NOT NULL,
    opened_at       TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    closed_at       TIMESTAMPTZ,
    opening_float   NUMERIC(18,2) NOT NULL DEFAULT 0,
    closing_float   NUMERIC(18,2),
    expected_float  NUMERIC(18,2),
    variance        NUMERIC(18,2),
    total_sales     NUMERIC(18,2) NOT NULL DEFAULT 0,
    total_refunds   NUMERIC(18,2) NOT NULL DEFAULT 0,
    total_cash      NUMERIC(18,2) NOT NULL DEFAULT 0,
    total_mpesa     NUMERIC(18,2) NOT NULL DEFAULT 0,
    total_card      NUMERIC(18,2) NOT NULL DEFAULT 0,
    transaction_count INT        NOT NULL DEFAULT 0,
    status          TEXT        NOT NULL DEFAULT 'open', -- open|closed|reconciled
    notes           TEXT
);
CREATE INDEX idx_pos_session_terminal ON pos_sessions(terminal_id, status);
CREATE INDEX idx_pos_session_tenant   ON pos_sessions(tenant_id, opened_at DESC);

CREATE TABLE IF NOT EXISTS pos_transactions (
    transaction_id  UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id       TEXT        NOT NULL,
    session_id      UUID        NOT NULL REFERENCES pos_sessions(session_id),
    terminal_id     UUID        NOT NULL REFERENCES pos_terminals(terminal_id),
    receipt_number  TEXT        NOT NULL,
    transaction_type TEXT       NOT NULL DEFAULT 'sale', -- sale|refund|void|exchange
    vertical        TEXT        NOT NULL DEFAULT 'retail',
    customer_id     UUID        REFERENCES canonical_customers(canonical_id),
    customer_name   TEXT,
    items           JSONB       NOT NULL DEFAULT '[]',
    subtotal        NUMERIC(18,2) NOT NULL DEFAULT 0,
    discount_amount NUMERIC(18,2) NOT NULL DEFAULT 0,
    tax_amount      NUMERIC(18,2) NOT NULL DEFAULT 0,  -- VAT 16%
    total           NUMERIC(18,2) NOT NULL DEFAULT 0,
    amount_tendered NUMERIC(18,2) NOT NULL DEFAULT 0,
    change_given    NUMERIC(18,2) NOT NULL DEFAULT 0,
    payment_method  TEXT        NOT NULL DEFAULT 'cash', -- cash|mpesa|card|credit|split
    payment_splits  JSONB       NOT NULL DEFAULT '[]',  -- [{method, amount, reference}]
    mpesa_receipt   TEXT,
    card_ref        TEXT,
    status          TEXT        NOT NULL DEFAULT 'completed', -- completed|voided|refunded|partial_refund
    notes           TEXT,
    -- GL linkage
    journal_id      UUID        REFERENCES gl_journal_entries(journal_id),
    -- Vertical extension data
    vertical_data   JSONB       NOT NULL DEFAULT '{}',  -- F&B: table/order, Services: appointment, SACCO: member/loan
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX idx_pos_tx_tenant    ON pos_transactions(tenant_id, created_at DESC);
CREATE INDEX idx_pos_tx_session   ON pos_transactions(session_id);
CREATE INDEX idx_pos_tx_mpesa     ON pos_transactions(mpesa_receipt) WHERE mpesa_receipt IS NOT NULL;
CREATE INDEX idx_pos_tx_customer  ON pos_transactions(customer_id) WHERE customer_id IS NOT NULL;
CREATE UNIQUE INDEX idx_pos_tx_receipt ON pos_transactions(tenant_id, receipt_number);

-- F&B specific: tables and orders
CREATE TABLE IF NOT EXISTS fnb_tables (
    table_id        UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id       TEXT        NOT NULL,
    terminal_id     UUID        REFERENCES pos_terminals(terminal_id),
    table_number    TEXT        NOT NULL,
    section         TEXT,
    capacity        INT         NOT NULL DEFAULT 4,
    status          TEXT        NOT NULL DEFAULT 'available', -- available|occupied|reserved|dirty
    current_order_id UUID,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE IF NOT EXISTS fnb_orders (
    order_id        UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id       TEXT        NOT NULL,
    table_id        UUID        REFERENCES fnb_tables(table_id),
    session_id      UUID        REFERENCES pos_sessions(session_id),
    order_number    TEXT        NOT NULL,
    waiter_id       TEXT,
    covers          INT         NOT NULL DEFAULT 1,
    status          TEXT        NOT NULL DEFAULT 'open', -- open|sent_to_kitchen|ready|served|settled|voided
    items           JSONB       NOT NULL DEFAULT '[]',
    kitchen_notes   TEXT,
    subtotal        NUMERIC(18,2) NOT NULL DEFAULT 0,
    tax_amount      NUMERIC(18,2) NOT NULL DEFAULT 0,
    total           NUMERIC(18,2) NOT NULL DEFAULT 0,
    transaction_id  UUID        REFERENCES pos_transactions(transaction_id),
    opened_at       TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    settled_at      TIMESTAMPTZ
);
CREATE INDEX idx_fnb_orders_tenant ON fnb_orders(tenant_id, status);

-- Services specific: appointments
CREATE TABLE IF NOT EXISTS service_appointments (
    appointment_id  UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id       TEXT        NOT NULL,
    customer_id     UUID        REFERENCES canonical_customers(canonical_id),
    staff_id        TEXT,
    service_type    TEXT        NOT NULL,
    scheduled_at    TIMESTAMPTZ NOT NULL,
    duration_mins   INT         NOT NULL DEFAULT 60,
    status          TEXT        NOT NULL DEFAULT 'scheduled', -- scheduled|confirmed|in_progress|completed|cancelled|no_show
    notes           TEXT,
    transaction_id  UUID        REFERENCES pos_transactions(transaction_id),
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX idx_svc_appt_tenant ON service_appointments(tenant_id, scheduled_at);

-- SACCO specific: member accounts and loan repayments
CREATE TABLE IF NOT EXISTS sacco_members (
    member_id       UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id       TEXT        NOT NULL,
    member_number   TEXT        NOT NULL,
    customer_id     UUID        REFERENCES canonical_customers(canonical_id),
    share_capital   NUMERIC(18,2) NOT NULL DEFAULT 0,
    savings_balance NUMERIC(18,2) NOT NULL DEFAULT 0,
    loan_balance    NUMERIC(18,2) NOT NULL DEFAULT 0,
    status          TEXT        NOT NULL DEFAULT 'active',
    joined_at       DATE,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE(tenant_id, member_number)
);
CREATE INDEX idx_sacco_member_tenant ON sacco_members(tenant_id, status);

CREATE TABLE IF NOT EXISTS sacco_loans (
    loan_id         UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id       TEXT        NOT NULL,
    member_id       UUID        NOT NULL REFERENCES sacco_members(member_id),
    loan_number     TEXT        NOT NULL,
    principal       NUMERIC(18,2) NOT NULL,
    interest_rate   NUMERIC(8,4) NOT NULL,  -- annual %
    term_months     INT         NOT NULL,
    disbursed_at    DATE,
    balance         NUMERIC(18,2) NOT NULL,
    status          TEXT        NOT NULL DEFAULT 'active', -- pending|active|settled|defaulted
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE(tenant_id, loan_number)
);

-- ===============================================================
-- INVENTORY
-- ===============================================================

CREATE TABLE IF NOT EXISTS inventory_products (
    product_id      UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id       TEXT        NOT NULL,
    sku             TEXT        NOT NULL,
    name            TEXT        NOT NULL,
    description     TEXT,
    category        TEXT,
    unit_of_measure TEXT        NOT NULL DEFAULT 'each',
    unit_price      NUMERIC(18,2) NOT NULL DEFAULT 0,
    unit_cost       NUMERIC(18,2) NOT NULL DEFAULT 0,
    tax_rate        NUMERIC(8,4)  NOT NULL DEFAULT 16.0,  -- Kenya VAT
    track_inventory BOOLEAN     NOT NULL DEFAULT TRUE,
    reorder_level   NUMERIC(18,4) NOT NULL DEFAULT 0,
    reorder_qty     NUMERIC(18,4) NOT NULL DEFAULT 0,
    is_active       BOOLEAN     NOT NULL DEFAULT TRUE,
    external_ids    JSONB       NOT NULL DEFAULT '{}',
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at      TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE(tenant_id, sku)
);
CREATE INDEX idx_inv_prod_tenant ON inventory_products(tenant_id, is_active);

CREATE TABLE IF NOT EXISTS inventory_stock (
    stock_id        UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id       TEXT        NOT NULL,
    product_id      UUID        NOT NULL REFERENCES inventory_products(product_id),
    location        TEXT        NOT NULL DEFAULT 'main',  -- warehouse, branch, store
    quantity        NUMERIC(18,4) NOT NULL DEFAULT 0,
    reserved_qty    NUMERIC(18,4) NOT NULL DEFAULT 0,
    available_qty   NUMERIC(18,4) GENERATED ALWAYS AS (quantity - reserved_qty) STORED,
    unit_cost       NUMERIC(18,2) NOT NULL DEFAULT 0,  -- weighted average cost
    updated_at      TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE(product_id, location)
);
CREATE INDEX idx_inv_stock_tenant  ON inventory_stock(tenant_id);
CREATE INDEX idx_inv_stock_product ON inventory_stock(product_id);

CREATE TABLE IF NOT EXISTS inventory_movements (
    movement_id     UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id       TEXT        NOT NULL,
    product_id      UUID        NOT NULL REFERENCES inventory_products(product_id),
    location        TEXT        NOT NULL DEFAULT 'main',
    movement_type   TEXT        NOT NULL, -- sale|purchase|adjustment|transfer_in|transfer_out|write_off|return
    quantity        NUMERIC(18,4) NOT NULL,  -- positive=in, negative=out
    unit_cost       NUMERIC(18,2) NOT NULL DEFAULT 0,
    total_cost      NUMERIC(18,2) NOT NULL DEFAULT 0,
    reference_type  TEXT,  -- pos_transaction|purchase_order|adjustment
    reference_id    TEXT,
    balance_after   NUMERIC(18,4) NOT NULL DEFAULT 0,
    notes           TEXT,
    created_by      TEXT,
    journal_id      UUID        REFERENCES gl_journal_entries(journal_id),
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX idx_inv_mov_tenant  ON inventory_movements(tenant_id, created_at DESC);
CREATE INDEX idx_inv_mov_product ON inventory_movements(product_id, created_at DESC);

CREATE TABLE IF NOT EXISTS purchase_orders (
    po_id           UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id       TEXT        NOT NULL,
    po_number       TEXT        NOT NULL,
    supplier_id     UUID        REFERENCES canonical_customers(canonical_id),
    supplier_name   TEXT,
    date            DATE        NOT NULL,
    expected_date   DATE,
    items           JSONB       NOT NULL DEFAULT '[]',
    subtotal        NUMERIC(18,2) NOT NULL DEFAULT 0,
    tax_amount      NUMERIC(18,2) NOT NULL DEFAULT 0,
    total           NUMERIC(18,2) NOT NULL DEFAULT 0,
    status          TEXT        NOT NULL DEFAULT 'draft', -- draft|sent|partial|received|cancelled
    notes           TEXT,
    journal_id      UUID        REFERENCES gl_journal_entries(journal_id),
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE(tenant_id, po_number)
);

-- ===============================================================
-- PAYROLL ENGINE
-- ===============================================================

CREATE TABLE IF NOT EXISTS employees (
    employee_id     UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id       TEXT        NOT NULL,
    employee_number TEXT        NOT NULL,
    first_name      TEXT        NOT NULL,
    last_name       TEXT        NOT NULL,
    id_number       TEXT,       -- Kenya National ID
    kra_pin         TEXT,       -- KRA PIN (mandatory for PAYE)
    nhif_number     TEXT,
    nssf_number     TEXT,
    email           TEXT,
    phone           TEXT,
    department      TEXT,
    job_title       TEXT,
    employment_type TEXT        NOT NULL DEFAULT 'permanent', -- permanent|contract|casual|intern
    pay_frequency   TEXT        NOT NULL DEFAULT 'monthly',   -- monthly|biweekly|weekly
    basic_salary    NUMERIC(18,2) NOT NULL DEFAULT 0,
    bank_name       TEXT,
    bank_account    TEXT,
    bank_branch     TEXT,
    mpesa_number    TEXT,       -- Mpesa B2C disbursement
    payment_method  TEXT        NOT NULL DEFAULT 'bank', -- bank|mpesa|cash
    hired_at        DATE,
    terminated_at   DATE,
    status          TEXT        NOT NULL DEFAULT 'active', -- active|on_leave|terminated
    allowances      JSONB       NOT NULL DEFAULT '[]',  -- [{name, amount, taxable}]
    deductions      JSONB       NOT NULL DEFAULT '[]',  -- [{name, amount, type}]
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at      TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE(tenant_id, employee_number)
);
CREATE INDEX idx_emp_tenant ON employees(tenant_id, status);

CREATE TABLE IF NOT EXISTS payroll_runs (
    run_id          UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id       TEXT        NOT NULL,
    period          TEXT        NOT NULL,  -- YYYY-MM
    run_number      TEXT        NOT NULL,
    pay_date        DATE        NOT NULL,
    status          TEXT        NOT NULL DEFAULT 'draft', -- draft|processing|approved|paid|locked
    employee_count  INT         NOT NULL DEFAULT 0,
    gross_payroll   NUMERIC(18,2) NOT NULL DEFAULT 0,
    total_paye      NUMERIC(18,2) NOT NULL DEFAULT 0,
    total_nhif      NUMERIC(18,2) NOT NULL DEFAULT 0,
    total_nssf      NUMERIC(18,2) NOT NULL DEFAULT 0,
    total_housing   NUMERIC(18,2) NOT NULL DEFAULT 0,
    total_nita      NUMERIC(18,2) NOT NULL DEFAULT 0,
    total_deductions NUMERIC(18,2) NOT NULL DEFAULT 0,
    net_payroll     NUMERIC(18,2) NOT NULL DEFAULT 0,
    currency        TEXT        NOT NULL DEFAULT 'KES',
    journal_id      UUID        REFERENCES gl_journal_entries(journal_id),
    approved_by     TEXT,
    approved_at     TIMESTAMPTZ,
    notes           TEXT,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE(tenant_id, period, run_number)
);
CREATE INDEX idx_payroll_tenant ON payroll_runs(tenant_id, period DESC);

CREATE TABLE IF NOT EXISTS payroll_slips (
    slip_id         UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id       TEXT        NOT NULL,
    run_id          UUID        NOT NULL REFERENCES payroll_runs(run_id) ON DELETE CASCADE,
    employee_id     UUID        NOT NULL REFERENCES employees(employee_id),
    period          TEXT        NOT NULL,
    basic_salary    NUMERIC(18,2) NOT NULL DEFAULT 0,
    allowances      JSONB       NOT NULL DEFAULT '[]',
    gross_pay       NUMERIC(18,2) NOT NULL DEFAULT 0,
    -- Kenya statutory deductions
    paye            NUMERIC(18,2) NOT NULL DEFAULT 0,
    nhif_employee   NUMERIC(18,2) NOT NULL DEFAULT 0,
    nssf_employee   NUMERIC(18,2) NOT NULL DEFAULT 0,
    housing_levy_employee NUMERIC(18,2) NOT NULL DEFAULT 0,
    -- Employer contributions (expense, not deduction from employee)
    nhif_employer   NUMERIC(18,2) NOT NULL DEFAULT 0,
    nssf_employer   NUMERIC(18,2) NOT NULL DEFAULT 0,
    housing_levy_employer NUMERIC(18,2) NOT NULL DEFAULT 0,
    nita_levy       NUMERIC(18,2) NOT NULL DEFAULT 0,
    -- Other deductions
    other_deductions JSONB      NOT NULL DEFAULT '[]',
    total_deductions NUMERIC(18,2) NOT NULL DEFAULT 0,
    net_pay         NUMERIC(18,2) NOT NULL DEFAULT 0,
    -- Relief
    personal_relief NUMERIC(18,2) NOT NULL DEFAULT 2400.00,  -- KES 2,400/month 2025
    insurance_relief NUMERIC(18,2) NOT NULL DEFAULT 0,
    -- FEE engine audit
    fee_calculation JSONB       NOT NULL DEFAULT '{}',
    payment_status  TEXT        NOT NULL DEFAULT 'pending', -- pending|paid|failed
    paid_at         TIMESTAMPTZ,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX idx_slip_run      ON payroll_slips(run_id);
CREATE INDEX idx_slip_employee ON payroll_slips(employee_id, period DESC);

-- ===============================================================
-- TREASURY MANAGEMENT
-- ===============================================================

CREATE TABLE IF NOT EXISTS treasury_accounts (
    treasury_id     UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id       TEXT        NOT NULL,
    name            TEXT        NOT NULL,
    account_type    TEXT        NOT NULL, -- bank|mpesa|petty_cash|investment|forex
    institution     TEXT,
    account_number  TEXT,
    currency        TEXT        NOT NULL DEFAULT 'KES',
    current_balance NUMERIC(18,2) NOT NULL DEFAULT 0,
    available_balance NUMERIC(18,2) NOT NULL DEFAULT 0,
    gl_account_id   UUID        REFERENCES gl_accounts(account_id),
    is_active       BOOLEAN     NOT NULL DEFAULT TRUE,
    last_reconciled_at TIMESTAMPTZ,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX idx_treasury_tenant ON treasury_accounts(tenant_id, is_active);

CREATE TABLE IF NOT EXISTS treasury_transactions (
    treasury_tx_id  UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id       TEXT        NOT NULL,
    treasury_id     UUID        NOT NULL REFERENCES treasury_accounts(treasury_id),
    date            DATE        NOT NULL,
    type            TEXT        NOT NULL, -- receipt|payment|transfer|fx_conversion|interest|charge
    amount          NUMERIC(18,2) NOT NULL,  -- positive=in, negative=out
    currency        TEXT        NOT NULL DEFAULT 'KES',
    fx_rate         NUMERIC(18,6),           -- if cross-currency
    balance_after   NUMERIC(18,2) NOT NULL DEFAULT 0,
    reference       TEXT,
    counterparty    TEXT,
    description     TEXT,
    reconciled      BOOLEAN     NOT NULL DEFAULT FALSE,
    journal_id      UUID        REFERENCES gl_journal_entries(journal_id),
    source          TEXT        NOT NULL DEFAULT 'manual', -- manual|bank_import|mpesa|pos
    source_id       TEXT,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX idx_treas_tx_tenant    ON treasury_transactions(tenant_id, date DESC);
CREATE INDEX idx_treas_tx_treasury  ON treasury_transactions(treasury_id, date DESC);
CREATE INDEX idx_treas_tx_unreconciled ON treasury_transactions(treasury_id, reconciled) WHERE reconciled = FALSE;

CREATE TABLE IF NOT EXISTS cash_flow_forecasts (
    forecast_id     UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id       TEXT        NOT NULL,
    period          TEXT        NOT NULL,  -- YYYY-MM
    forecast_date   DATE        NOT NULL,
    opening_balance NUMERIC(18,2) NOT NULL DEFAULT 0,
    expected_inflows NUMERIC(18,2) NOT NULL DEFAULT 0,
    expected_outflows NUMERIC(18,2) NOT NULL DEFAULT 0,
    net_position    NUMERIC(18,2) NOT NULL DEFAULT 0,
    closing_balance NUMERIC(18,2) NOT NULL DEFAULT 0,
    confidence      NUMERIC(5,2), -- 0-100%
    assumptions     JSONB       NOT NULL DEFAULT '{}',
    generated_at    TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- ===============================================================
-- CREDIT INTELLIGENCE
-- ===============================================================

CREATE TABLE IF NOT EXISTS credit_profiles (
    profile_id      UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id       TEXT        NOT NULL,
    customer_id     UUID        NOT NULL REFERENCES canonical_customers(canonical_id),
    credit_score    INT,                   -- 0-1000
    credit_limit    NUMERIC(18,2) NOT NULL DEFAULT 0,
    available_credit NUMERIC(18,2) NOT NULL DEFAULT 0,
    outstanding     NUMERIC(18,2) NOT NULL DEFAULT 0,
    payment_history JSONB       NOT NULL DEFAULT '[]',  -- [{period, due, paid, days_late}]
    risk_rating     TEXT        NOT NULL DEFAULT 'medium', -- low|medium|high|very_high
    days_overdue    INT         NOT NULL DEFAULT 0,
    last_scored_at  TIMESTAMPTZ,
    next_review_at  DATE,
    notes           TEXT,
    updated_at      TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX idx_credit_tenant   ON credit_profiles(tenant_id, risk_rating);
CREATE INDEX idx_credit_customer ON credit_profiles(customer_id);

CREATE TABLE IF NOT EXISTS credit_applications (
    application_id  UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id       TEXT        NOT NULL,
    customer_id     UUID        NOT NULL REFERENCES canonical_customers(canonical_id),
    requested_limit NUMERIC(18,2) NOT NULL,
    purpose         TEXT,
    status          TEXT        NOT NULL DEFAULT 'pending', -- pending|approved|declined|review
    approved_limit  NUMERIC(18,2),
    decision_reason TEXT,
    decided_by      TEXT,
    decided_at      TIMESTAMPTZ,
    score_at_decision INT,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
