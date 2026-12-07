-- A-45: sales invoicing (accounts receivable), receipt delivery over WhatsApp/SMS, and the data the KRA VAT
-- register export reads. Supplier invoices (accounts payable) already exist in 20250100000020.
--
-- Invoice numbers are allocated per workspace and per year from sales_invoice_counters inside the same transaction
-- that issues the invoice, so a failed issue rolls the number back: tax invoices must not have gaps.

CREATE TABLE IF NOT EXISTS sales_invoices (
    invoice_id      UUID          PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id       TEXT          NOT NULL,
    invoice_number  TEXT,                                   -- NULL while draft; INV-<year>-<6 digits> once issued
    status          TEXT          NOT NULL DEFAULT 'draft'
                    CHECK (status IN ('draft', 'issued', 'partially_paid', 'paid', 'void')),
    customer_name   TEXT          NOT NULL,
    customer_pin    TEXT,                                   -- KRA PIN of a VAT-registered buyer
    customer_phone  TEXT,
    customer_email  TEXT,
    invoice_date    DATE,                                   -- set on issue
    due_date        DATE,
    currency        TEXT          NOT NULL DEFAULT 'KES',
    subtotal        NUMERIC(18,2) NOT NULL DEFAULT 0,       -- net of VAT, after line discounts
    vat_amount      NUMERIC(18,2) NOT NULL DEFAULT 0,
    total_amount    NUMERIC(18,2) NOT NULL DEFAULT 0,
    paid_amount     NUMERIC(18,2) NOT NULL DEFAULT 0,
    balance_due     NUMERIC(18,2) GENERATED ALWAYS AS (total_amount - paid_amount) STORED,
    etr_serial      TEXT,                                   -- ETR / eTIMS control unit serial, when the seller has one
    notes           TEXT,
    gl_journal_id   UUID,
    void_journal_id UUID,
    void_reason     TEXT,
    created_by      TEXT,
    issued_at       TIMESTAMPTZ,
    voided_at       TIMESTAMPTZ,
    created_at      TIMESTAMPTZ   NOT NULL DEFAULT NOW(),
    updated_at      TIMESTAMPTZ   NOT NULL DEFAULT NOW(),
    CHECK (paid_amount >= 0 AND paid_amount <= total_amount)
);
CREATE UNIQUE INDEX IF NOT EXISTS uq_sales_invoice_number ON sales_invoices (tenant_id, invoice_number)
    WHERE invoice_number IS NOT NULL;
CREATE INDEX IF NOT EXISTS idx_sales_invoices_tenant_status ON sales_invoices (tenant_id, status, due_date);
CREATE INDEX IF NOT EXISTS idx_sales_invoices_tenant_date   ON sales_invoices (tenant_id, invoice_date);

CREATE TABLE IF NOT EXISTS sales_invoice_lines (
    line_id         UUID          PRIMARY KEY DEFAULT gen_random_uuid(),
    invoice_id      UUID          NOT NULL REFERENCES sales_invoices(invoice_id) ON DELETE CASCADE,
    tenant_id       TEXT          NOT NULL,
    line_no         INT           NOT NULL,
    description     TEXT          NOT NULL,
    quantity        NUMERIC(14,3) NOT NULL CHECK (quantity > 0),
    unit_price      NUMERIC(18,2) NOT NULL CHECK (unit_price >= 0),   -- excluding VAT
    discount        NUMERIC(18,2) NOT NULL DEFAULT 0 CHECK (discount >= 0),
    vat_code        TEXT          NOT NULL DEFAULT 'standard'
                    CHECK (vat_code IN ('standard', 'zero_rated', 'exempt')),
    net_amount      NUMERIC(18,2) NOT NULL,
    vat_amount      NUMERIC(18,2) NOT NULL,
    line_total      NUMERIC(18,2) NOT NULL,
    UNIQUE (invoice_id, line_no)
);

CREATE TABLE IF NOT EXISTS sales_invoice_payments (
    payment_id      UUID          PRIMARY KEY DEFAULT gen_random_uuid(),
    invoice_id      UUID          NOT NULL REFERENCES sales_invoices(invoice_id),
    tenant_id       TEXT          NOT NULL,
    amount          NUMERIC(18,2) NOT NULL CHECK (amount > 0),
    method          TEXT          NOT NULL CHECK (method IN ('cash', 'mpesa', 'bank', 'card')),
    reference       TEXT,                                   -- M-Pesa receipt, bank reference, ...
    paid_on         DATE          NOT NULL DEFAULT CURRENT_DATE,
    gl_journal_id   UUID,
    recorded_by     TEXT,
    created_at      TIMESTAMPTZ   NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_sales_invoice_payments_invoice ON sales_invoice_payments (invoice_id);
CREATE UNIQUE INDEX IF NOT EXISTS uq_sales_invoice_payment_reference ON sales_invoice_payments (tenant_id, method, reference)
    WHERE reference IS NOT NULL;

CREATE TABLE IF NOT EXISTS sales_invoice_counters (
    tenant_id       TEXT          NOT NULL,
    year            INT           NOT NULL,
    last_number     INT           NOT NULL DEFAULT 0,
    PRIMARY KEY (tenant_id, year)
);

CREATE TABLE IF NOT EXISTS receipt_deliveries (
    delivery_id     UUID          PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id       TEXT          NOT NULL,
    source_type     TEXT          NOT NULL CHECK (source_type IN ('pos_sale', 'invoice_payment', 'invoice')),
    source_id       UUID          NOT NULL,
    channel         TEXT          NOT NULL CHECK (channel IN ('sms', 'whatsapp')),
    phone           TEXT          NOT NULL,                 -- normalised 2547XXXXXXXX / 2541XXXXXXXX
    body            TEXT          NOT NULL,
    status          TEXT          NOT NULL DEFAULT 'queued' CHECK (status IN ('queued', 'failed')),
    error           TEXT,
    requested_by    TEXT,
    created_at      TIMESTAMPTZ   NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_receipt_deliveries_source ON receipt_deliveries (tenant_id, source_type, source_id);

-- RLS: same three policies as every other tenant table (see 20250101000119)
DO $$
DECLARE t TEXT;
BEGIN
    FOREACH t IN ARRAY ARRAY['sales_invoices', 'sales_invoice_lines', 'sales_invoice_payments',
                             'sales_invoice_counters', 'receipt_deliveries']
    LOOP
        EXECUTE format('ALTER TABLE %I ENABLE ROW LEVEL SECURITY', t);
        EXECUTE format('DROP POLICY IF EXISTS tenant_isolation ON %I', t);
        EXECUTE format('CREATE POLICY tenant_isolation ON %I AS RESTRICTIVE FOR ALL TO app_user '
                       'USING (tenant_id = current_tenant_id()) WITH CHECK (tenant_id = current_tenant_id())', t);
        EXECUTE format('DROP POLICY IF EXISTS app_user_permissive ON %I', t);
        EXECUTE format('CREATE POLICY app_user_permissive ON %I AS PERMISSIVE FOR ALL TO app_user USING (TRUE) WITH CHECK (TRUE)', t);
        EXECUTE format('DROP POLICY IF EXISTS bypass_rls ON %I', t);
        EXECUTE format('CREATE POLICY bypass_rls ON %I AS PERMISSIVE FOR ALL TO senti_rls_bypass USING (TRUE) WITH CHECK (TRUE)', t);
        IF EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'app_user') THEN
            EXECUTE format('GRANT SELECT, INSERT, UPDATE, DELETE ON %I TO app_user', t);
        END IF;
        IF EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'senti_rls_bypass') THEN
            EXECUTE format('GRANT SELECT, INSERT, UPDATE, DELETE ON %I TO senti_rls_bypass', t);
        END IF;
    END LOOP;
END $$;
