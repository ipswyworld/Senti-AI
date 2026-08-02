-- Real bank-statement reconciliation (audit gap: "Reconciliation Engine
-- PARTIAL - real blind-drop cash reconciliation only, no bank-statement
-- matching"). Real: a bank statement line is real external data (what
-- the bank/M-Pesa says actually settled); this table + the matcher in
-- core/api/src/api/handlers/settlement.rs compare it against
-- canonical_payments (what Senti's own ledger says happened) and surface
-- real discrepancies instead of a caller having to diff two spreadsheets
-- by hand.
CREATE TABLE IF NOT EXISTS bank_statement_lines (
    line_id        UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id      TEXT        NOT NULL,
    statement_date DATE        NOT NULL,
    amount         FLOAT8      NOT NULL,
    currency       TEXT        NOT NULL DEFAULT 'KES',
    reference      TEXT,       -- bank/M-Pesa reference string on the statement line
    description    TEXT,
    matched_payment_id UUID    REFERENCES canonical_payments(canonical_id),
    match_confidence   TEXT,   -- exact_reference|amount_date|unmatched
    imported_at    TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    imported_by    TEXT
);
CREATE INDEX idx_bank_statement_lines_tenant ON bank_statement_lines(tenant_id, statement_date);
CREATE INDEX idx_bank_statement_lines_unmatched ON bank_statement_lines(tenant_id) WHERE matched_payment_id IS NULL;
