-- migrations/20250101000019_sentibusiness_extended.sql

-- ===============================================================
-- STAFF EXPENSE MANAGEMENT
-- ===============================================================

CREATE TABLE IF NOT EXISTS expense_categories (
    category_id   UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id     TEXT        NOT NULL,
    name          TEXT        NOT NULL,
    gl_account_id UUID        REFERENCES gl_accounts(account_id),
    requires_receipt BOOLEAN  NOT NULL DEFAULT TRUE,
    max_amount_kes NUMERIC(12,2),
    is_active     BOOLEAN     NOT NULL DEFAULT TRUE,
    created_at    TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_expense_cat_tenant ON expense_categories(tenant_id);

-- Seed default categories
INSERT INTO expense_categories (tenant_id, name, requires_receipt, max_amount_kes)
VALUES
    ('__default__', 'Travel & Transport',   TRUE,  50000),
    ('__default__', 'Meals & Entertainment',TRUE,  10000),
    ('__default__', 'Office Supplies',      TRUE,  20000),
    ('__default__', 'Accommodation',        TRUE,  100000),
    ('__default__', 'Training & Education', TRUE,  200000),
    ('__default__', 'Communication',        FALSE, 5000),
    ('__default__', 'Medical',              TRUE,  50000),
    ('__default__', 'Miscellaneous',        TRUE,  10000)
ON CONFLICT DO NOTHING;

CREATE TABLE IF NOT EXISTS expense_claims (
    claim_id        UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id       TEXT        NOT NULL,
    employee_id     UUID        NOT NULL,  -- references users(user_id)
    claim_number    TEXT        NOT NULL,
    title           TEXT        NOT NULL,
    description     TEXT,
    total_amount    NUMERIC(14,2) NOT NULL DEFAULT 0,
    currency        TEXT        NOT NULL DEFAULT 'KES',
    status          TEXT        NOT NULL DEFAULT 'draft',
    -- draft|submitted|under_review|approved|rejected|paid|cancelled
    submitted_at    TIMESTAMPTZ,
    reviewed_by     UUID,
    reviewed_at     TIMESTAMPTZ,
    review_notes    TEXT,
    approved_by     UUID,
    approved_at     TIMESTAMPTZ,
    rejection_reason TEXT,
    paid_at         TIMESTAMPTZ,
    payment_method  TEXT,         -- mpesa|bank_transfer|cash
    payment_reference TEXT,
    -- GL posting
    gl_journal_id   UUID        REFERENCES gl_journal_entries(journal_id),
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at      TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_expense_claim_tenant ON expense_claims(tenant_id, status);
CREATE INDEX IF NOT EXISTS idx_expense_claim_emp    ON expense_claims(employee_id, status);

CREATE SEQUENCE IF NOT EXISTS expense_claim_seq START 1001;
CREATE OR REPLACE FUNCTION generate_claim_number()
RETURNS TRIGGER LANGUAGE plpgsql AS $$
BEGIN
    IF NEW.claim_number IS NULL OR NEW.claim_number = '' THEN
        NEW.claim_number := 'EXP-' || LPAD(nextval('expense_claim_seq')::TEXT, 5, '0');
    END IF;
    RETURN NEW;
END;
$$;
CREATE OR REPLACE TRIGGER before_insert_expense_claim
    BEFORE INSERT ON expense_claims
    FOR EACH ROW EXECUTE FUNCTION generate_claim_number();

CREATE TABLE IF NOT EXISTS expense_line_items (
    item_id         UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    claim_id        UUID        NOT NULL REFERENCES expense_claims(claim_id) ON DELETE CASCADE,
    category_id     UUID        REFERENCES expense_categories(category_id),
    description     TEXT        NOT NULL,
    amount          NUMERIC(12,2) NOT NULL,
    currency        TEXT        NOT NULL DEFAULT 'KES',
    expense_date    DATE        NOT NULL,
    receipt_url     TEXT,
    receipt_verified BOOLEAN    NOT NULL DEFAULT FALSE,
    vendor          TEXT,
    location        TEXT,
    is_billable     BOOLEAN     NOT NULL DEFAULT FALSE,
    project_ref     TEXT,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_expense_items_claim ON expense_line_items(claim_id);

-- ===============================================================
-- DOCUMENT OCR -> AUTO-BOOKKEEPING
-- ===============================================================

CREATE TABLE IF NOT EXISTS ocr_documents (
    ocr_id          UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id       TEXT        NOT NULL,
    document_type   TEXT        NOT NULL,  -- invoice|receipt|bank_statement|purchase_order|bill
    original_filename TEXT      NOT NULL,
    storage_path    TEXT        NOT NULL,
    file_size_kb    INT,
    mime_type       TEXT        NOT NULL DEFAULT 'application/pdf',
    -- OCR results
    ocr_status      TEXT        NOT NULL DEFAULT 'pending',
    -- pending|processing|completed|failed|review_required
    ocr_engine      TEXT        NOT NULL DEFAULT 'pytesseract',
    raw_text        TEXT,
    confidence_score NUMERIC(5,2),   -- 0-100
    processing_time_ms INT,
    -- Extracted structured data
    extracted_data  JSONB       NOT NULL DEFAULT '{}',
    -- {vendor, date, amount, currency, invoice_number, line_items: [...]}
    extraction_confidence JSONB NOT NULL DEFAULT '{}',
    -- Field-level confidence scores
    -- Bookkeeping output
    booking_status  TEXT        NOT NULL DEFAULT 'pending',
    -- pending|booked|review_required|rejected
    gl_journal_id   UUID        REFERENCES gl_journal_entries(journal_id),
    booking_notes   TEXT,
    reviewed_by     UUID,
    reviewed_at     TIMESTAMPTZ,
    -- Error handling
    error_message   TEXT,
    retry_count     INT         NOT NULL DEFAULT 0,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at      TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_ocr_tenant   ON ocr_documents(tenant_id, ocr_status);
CREATE INDEX IF NOT EXISTS idx_ocr_booking  ON ocr_documents(tenant_id, booking_status);

CREATE TABLE IF NOT EXISTS ocr_mapping_rules (
    rule_id         UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id       TEXT        NOT NULL,
    document_type   TEXT        NOT NULL,
    vendor_pattern  TEXT,        -- regex pattern to match vendor name
    -- Auto-posting rules
    debit_account   UUID        REFERENCES gl_accounts(account_id),
    credit_account  UUID        REFERENCES gl_accounts(account_id),
    description_template TEXT,  -- "Invoice from {vendor} #{invoice_number}"
    tax_account     UUID        REFERENCES gl_accounts(account_id),
    vat_rate        NUMERIC(6,4) NOT NULL DEFAULT 0.16,
    is_active       BOOLEAN     NOT NULL DEFAULT TRUE,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_ocr_rules_tenant ON ocr_mapping_rules(tenant_id, document_type);

-- ===============================================================
-- BUDGET VS ACTUAL TRACKER
-- ===============================================================

CREATE TABLE IF NOT EXISTS budgets (
    budget_id       UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id       TEXT        NOT NULL,
    name            TEXT        NOT NULL,
    fiscal_year     INT         NOT NULL,
    period_type     TEXT        NOT NULL DEFAULT 'annual',
    -- annual|quarterly|monthly
    status          TEXT        NOT NULL DEFAULT 'draft',
    -- draft|active|locked|archived
    total_budget    NUMERIC(18,2) NOT NULL DEFAULT 0,
    currency        TEXT        NOT NULL DEFAULT 'KES',
    notes           TEXT,
    created_by      UUID,
    approved_by     UUID,
    approved_at     TIMESTAMPTZ,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at      TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE(tenant_id, fiscal_year, name)
);
CREATE INDEX IF NOT EXISTS idx_budget_tenant ON budgets(tenant_id, fiscal_year);

CREATE TABLE IF NOT EXISTS budget_lines (
    line_id         UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    budget_id       UUID        NOT NULL REFERENCES budgets(budget_id) ON DELETE CASCADE,
    gl_account_id   UUID        NOT NULL REFERENCES gl_accounts(account_id),
    account_name    TEXT        NOT NULL,
    -- Monthly allocations (Jan-Dec)
    jan_amount      NUMERIC(14,2) NOT NULL DEFAULT 0,
    feb_amount      NUMERIC(14,2) NOT NULL DEFAULT 0,
    mar_amount      NUMERIC(14,2) NOT NULL DEFAULT 0,
    apr_amount      NUMERIC(14,2) NOT NULL DEFAULT 0,
    may_amount      NUMERIC(14,2) NOT NULL DEFAULT 0,
    jun_amount      NUMERIC(14,2) NOT NULL DEFAULT 0,
    jul_amount      NUMERIC(14,2) NOT NULL DEFAULT 0,
    aug_amount      NUMERIC(14,2) NOT NULL DEFAULT 0,
    sep_amount      NUMERIC(14,2) NOT NULL DEFAULT 0,
    oct_amount      NUMERIC(14,2) NOT NULL DEFAULT 0,
    nov_amount      NUMERIC(14,2) NOT NULL DEFAULT 0,
    dec_amount      NUMERIC(14,2) NOT NULL DEFAULT 0,
    annual_total    NUMERIC(18,2) GENERATED ALWAYS AS (
        jan_amount + feb_amount + mar_amount + apr_amount +
        may_amount + jun_amount + jul_amount + aug_amount +
        sep_amount + oct_amount + nov_amount + dec_amount
    ) STORED,
    notes           TEXT,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_budget_lines ON budget_lines(budget_id, gl_account_id);

-- ===============================================================
-- SUPPLIER MANAGEMENT PORTAL
-- ===============================================================

CREATE TABLE IF NOT EXISTS suppliers (
    supplier_id     UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id       TEXT        NOT NULL,
    supplier_code   TEXT        NOT NULL,
    name            TEXT        NOT NULL,
    display_name    TEXT,
    -- Classification
    category        TEXT        NOT NULL DEFAULT 'general',
    -- goods|services|contractor|utility|government|intercompany
    status          TEXT        NOT NULL DEFAULT 'active',
    -- active|inactive|blacklisted|pending_approval
    -- Contact
    email           TEXT,
    phone           TEXT,
    website         TEXT,
    contact_person  TEXT,
    -- Kenya compliance
    kra_pin         TEXT,       -- Encrypted in prod (via envelope encryption)
    vat_registered  BOOLEAN     NOT NULL DEFAULT FALSE,
    vat_number      TEXT,
    physical_address TEXT,
    county          TEXT,
    country         TEXT        NOT NULL DEFAULT 'KE',
    -- Banking
    bank_name       TEXT,
    bank_account    TEXT,       -- Encrypted in prod
    bank_branch     TEXT,
    mpesa_number    TEXT,       -- For M-Pesa payments
    -- Payment terms
    payment_terms_days INT      NOT NULL DEFAULT 30,
    currency        TEXT        NOT NULL DEFAULT 'KES',
    credit_limit    NUMERIC(14,2),
    -- GL mapping
    ap_account_id   UUID        REFERENCES gl_accounts(account_id),
    -- Performance
    total_invoiced  NUMERIC(18,2) NOT NULL DEFAULT 0,
    total_paid      NUMERIC(18,2) NOT NULL DEFAULT 0,
    outstanding_balance NUMERIC(18,2) NOT NULL DEFAULT 0,
    avg_payment_days INT,
    last_invoice_at TIMESTAMPTZ,
    -- Metadata
    notes           TEXT,
    tags            TEXT[]      NOT NULL DEFAULT '{}',
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at      TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE(tenant_id, supplier_code)
);
CREATE INDEX IF NOT EXISTS idx_supplier_tenant   ON suppliers(tenant_id, status);
CREATE INDEX IF NOT EXISTS idx_supplier_category ON suppliers(tenant_id, category);

CREATE SEQUENCE IF NOT EXISTS supplier_code_seq START 1001;
CREATE OR REPLACE FUNCTION generate_supplier_code()
RETURNS TRIGGER LANGUAGE plpgsql AS $$
BEGIN
    IF NEW.supplier_code IS NULL OR NEW.supplier_code = '' THEN
        NEW.supplier_code := 'SUP-' || LPAD(nextval('supplier_code_seq')::TEXT, 4, '0');
    END IF;
    RETURN NEW;
END;
$$;
CREATE OR REPLACE TRIGGER before_insert_supplier
    BEFORE INSERT ON suppliers
    FOR EACH ROW EXECUTE FUNCTION generate_supplier_code();

CREATE TABLE IF NOT EXISTS supplier_invoices (
    invoice_id      UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id       TEXT        NOT NULL,
    supplier_id     UUID        NOT NULL REFERENCES suppliers(supplier_id),
    invoice_number  TEXT        NOT NULL,
    invoice_date    DATE        NOT NULL,
    due_date        DATE,
    -- Amounts
    subtotal        NUMERIC(14,2) NOT NULL DEFAULT 0,
    vat_amount      NUMERIC(14,2) NOT NULL DEFAULT 0,
    withholding_tax NUMERIC(14,2) NOT NULL DEFAULT 0,
    total_amount    NUMERIC(14,2) NOT NULL DEFAULT 0,
    paid_amount     NUMERIC(14,2) NOT NULL DEFAULT 0,
    balance_due     NUMERIC(14,2) GENERATED ALWAYS AS (total_amount - paid_amount) STORED,
    currency        TEXT        NOT NULL DEFAULT 'KES',
    -- Status
    status          TEXT        NOT NULL DEFAULT 'pending',
    -- pending|approved|partially_paid|paid|overdue|disputed|cancelled
    -- OCR linkage
    ocr_id          UUID        REFERENCES ocr_documents(ocr_id),
    -- GL posting
    gl_journal_id   UUID        REFERENCES gl_journal_entries(journal_id),
    -- Approval
    requires_approval BOOLEAN   NOT NULL DEFAULT FALSE,
    approved_by     UUID,
    approved_at     TIMESTAMPTZ,
    -- Notes
    description     TEXT,
    line_items      JSONB       NOT NULL DEFAULT '[]',
    notes           TEXT,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at      TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_supplier_inv_tenant   ON supplier_invoices(tenant_id, status);
CREATE INDEX IF NOT EXISTS idx_supplier_inv_supplier ON supplier_invoices(supplier_id, due_date);
CREATE INDEX IF NOT EXISTS idx_supplier_inv_due      ON supplier_invoices(tenant_id, due_date) WHERE status IN ('pending','approved');

CREATE TABLE IF NOT EXISTS supplier_payments (
    payment_id      UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id       TEXT        NOT NULL,
    supplier_id     UUID        NOT NULL REFERENCES suppliers(supplier_id),
    invoice_id      UUID        REFERENCES supplier_invoices(invoice_id),
    amount          NUMERIC(14,2) NOT NULL,
    currency        TEXT        NOT NULL DEFAULT 'KES',
    payment_date    DATE        NOT NULL,
    payment_method  TEXT        NOT NULL DEFAULT 'bank_transfer',
    reference       TEXT,
    mpesa_code      TEXT,
    bank_ref        TEXT,
    notes           TEXT,
    gl_journal_id   UUID        REFERENCES gl_journal_entries(journal_id),
    created_by      UUID,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_supplier_pay_tenant ON supplier_payments(tenant_id, payment_date DESC);

-- ===============================================================
-- PAYMENT LINKS
-- ===============================================================

CREATE TABLE IF NOT EXISTS payment_links (
    link_id         UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id       TEXT        NOT NULL,
    link_code       TEXT        NOT NULL UNIQUE,
    title           TEXT        NOT NULL,
    description     TEXT,
    -- Amount config
    amount_type     TEXT        NOT NULL DEFAULT 'fixed',
    -- fixed|variable|minimum
    amount          NUMERIC(14,2),  -- NULL for variable
    minimum_amount  NUMERIC(14,2),
    currency        TEXT        NOT NULL DEFAULT 'KES',
    -- Payment methods
    allow_mpesa     BOOLEAN     NOT NULL DEFAULT TRUE,
    allow_card      BOOLEAN     NOT NULL DEFAULT FALSE,
    allow_bank      BOOLEAN     NOT NULL DEFAULT FALSE,
    -- Settings
    expires_at      TIMESTAMPTZ,
    max_uses        INT,
    current_uses    INT         NOT NULL DEFAULT 0,
    is_active       BOOLEAN     NOT NULL DEFAULT TRUE,
    -- Customer fields to collect
    collect_name    BOOLEAN     NOT NULL DEFAULT TRUE,
    collect_email   BOOLEAN     NOT NULL DEFAULT FALSE,
    collect_phone   BOOLEAN     NOT NULL DEFAULT TRUE,
    collect_notes   BOOLEAN     NOT NULL DEFAULT FALSE,
    -- Redirect
    success_url     TEXT,
    -- GL auto-posting
    gl_account_id   UUID        REFERENCES gl_accounts(account_id),
    -- Metadata
    total_collected NUMERIC(18,2) NOT NULL DEFAULT 0,
    created_by      UUID,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_pay_link_tenant ON payment_links(tenant_id, is_active);

CREATE TABLE IF NOT EXISTS payment_link_transactions (
    txn_id          UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    link_id         UUID        NOT NULL REFERENCES payment_links(link_id),
    tenant_id       TEXT        NOT NULL,
    amount          NUMERIC(14,2) NOT NULL,
    currency        TEXT        NOT NULL DEFAULT 'KES',
    payer_name      TEXT,
    payer_email     TEXT,
    payer_phone     TEXT,
    notes           TEXT,
    payment_method  TEXT        NOT NULL DEFAULT 'mpesa',
    mpesa_code      TEXT,
    status          TEXT        NOT NULL DEFAULT 'pending',
    -- pending|completed|failed|refunded
    gl_journal_id   UUID        REFERENCES gl_journal_entries(journal_id),
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    completed_at    TIMESTAMPTZ
);
CREATE INDEX IF NOT EXISTS idx_pay_link_txn ON payment_link_transactions(link_id, status);

-- ===============================================================
-- SANDBOX ENVIRONMENT ISOLATION
-- ===============================================================

CREATE TABLE IF NOT EXISTS sandbox_environments (
    sandbox_id      UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id       TEXT        NOT NULL UNIQUE,  -- 1 sandbox per tenant
    parent_tenant_id TEXT       NOT NULL,         -- production tenant
    name            TEXT        NOT NULL DEFAULT 'Sandbox',
    status          TEXT        NOT NULL DEFAULT 'active',
    -- data isolation
    data_mode       TEXT        NOT NULL DEFAULT 'isolated',
    -- isolated=no real data | anonymized=masked prod data
    -- Limits (stricter than production)
    max_api_calls_per_day INT   NOT NULL DEFAULT 1000,
    max_users        INT        NOT NULL DEFAULT 5,
    -- Reset schedule
    auto_reset_days  INT        NOT NULL DEFAULT 30,
    last_reset_at    TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    next_reset_at    TIMESTAMPTZ,
    -- M-Pesa sandbox shortcode
    mpesa_shortcode  TEXT       NOT NULL DEFAULT '174379',
    -- Test API keys
    test_api_key     TEXT,
    created_at       TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- ===============================================================
-- WEBHOOK SIMULATOR
-- ===============================================================

CREATE TABLE IF NOT EXISTS webhook_simulator_events (
    sim_id          UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id       TEXT        NOT NULL,
    event_type      TEXT        NOT NULL,  -- payment.completed|invoice.paid|user.created etc
    payload         JSONB       NOT NULL DEFAULT '{}',
    target_url      TEXT        NOT NULL,
    -- Delivery
    delivered       BOOLEAN     NOT NULL DEFAULT FALSE,
    delivery_status INT,        -- HTTP status code
    response_body   TEXT,
    delivery_time_ms INT,
    retry_count     INT         NOT NULL DEFAULT 0,
    last_attempt_at TIMESTAMPTZ,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_webhook_sim_tenant ON webhook_simulator_events(tenant_id, created_at DESC);

-- ===============================================================
-- SESSION AUDIT TRAIL (population - table already exists)
-- ===============================================================

-- Ensure all required columns exist
ALTER TABLE user_sessions ADD COLUMN IF NOT EXISTS login_method    TEXT DEFAULT 'password';
ALTER TABLE user_sessions ADD COLUMN IF NOT EXISTS login_ip        INET;
ALTER TABLE user_sessions ADD COLUMN IF NOT EXISTS login_user_agent TEXT;
ALTER TABLE user_sessions ADD COLUMN IF NOT EXISTS mfa_verified    BOOLEAN DEFAULT FALSE;
ALTER TABLE user_sessions ADD COLUMN IF NOT EXISTS mfa_method      TEXT;   -- totp|webauthn|sms
ALTER TABLE user_sessions ADD COLUMN IF NOT EXISTS logout_at       TIMESTAMPTZ;
ALTER TABLE user_sessions ADD COLUMN IF NOT EXISTS logout_reason   TEXT;   -- user|expired|force|inactivity
ALTER TABLE user_sessions ADD COLUMN IF NOT EXISTS last_active_at  TIMESTAMPTZ;
ALTER TABLE user_sessions ADD COLUMN IF NOT EXISTS device_fingerprint TEXT;

CREATE TABLE IF NOT EXISTS session_audit_trail (
    audit_id        UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    session_id      UUID        NOT NULL REFERENCES user_sessions(session_id),
    user_id         UUID        NOT NULL,
    tenant_id       TEXT        NOT NULL,
    event_type      TEXT        NOT NULL,
    -- login|logout|mfa_success|mfa_failed|token_refresh|step_up|force_logout
    ip_address      INET,
    user_agent      TEXT,
    details         JSONB       NOT NULL DEFAULT '{}',
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_session_audit_trail_session ON session_audit_trail(session_id);
CREATE INDEX IF NOT EXISTS idx_session_audit_trail_user    ON session_audit_trail(user_id, created_at DESC);
CREATE INDEX IF NOT EXISTS idx_session_audit_trail_tenant  ON session_audit_trail(tenant_id, created_at DESC);

-- ===============================================================
-- DATA LINEAGE
-- ===============================================================

CREATE TABLE IF NOT EXISTS data_lineage (
    lineage_id      UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id       TEXT        NOT NULL,
    -- Source
    source_type     TEXT        NOT NULL,  -- market_data|erp_sync|bank_import|manual|ocr|api|fee_engine
    source_id       TEXT,                  -- ID in source system
    source_name     TEXT,
    source_ts       TIMESTAMPTZ,
    -- Transformation
    transform_type  TEXT,                  -- aggregation|calculation|normalization|formula
    transform_desc  TEXT,
    formula_used    TEXT,                  -- FEE formula reference
    -- Output
    output_type     TEXT        NOT NULL,  -- report|dashboard|document|api_response|gl_entry
    output_id       TEXT,
    output_name     TEXT,
    -- Quality
    quality_score   NUMERIC(5,2),
    confidence_pct  NUMERIC(5,2),
    is_verified     BOOLEAN     NOT NULL DEFAULT FALSE,
    verified_by     UUID,
    verified_at     TIMESTAMPTZ,
    -- Audit
    created_by      UUID,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_lineage_tenant ON data_lineage(tenant_id, output_type, created_at DESC);
CREATE INDEX IF NOT EXISTS idx_lineage_source ON data_lineage(source_type, source_id);
