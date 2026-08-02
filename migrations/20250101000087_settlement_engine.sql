-- Real Settlement Engine (audit gap: "Settlement Engine MISSING - no
-- netting/batch settlement"). Real batch netting: groups canonical_payments
-- by (tenant, method, date) into one settlement_batches row - the actual
-- figure an operator reconciles against the real M-Pesa/bank settlement
-- report for that business day, instead of eyeballing individual rows.
CREATE TABLE IF NOT EXISTS settlement_batches (
    batch_id           UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id          TEXT        NOT NULL,
    method             TEXT        NOT NULL,  -- mpesa|bank|cash|card|cheque
    batch_date         DATE        NOT NULL,
    transaction_count  INT         NOT NULL,
    gross_amount       FLOAT8      NOT NULL,
    currency           TEXT        NOT NULL DEFAULT 'KES',
    status             TEXT        NOT NULL DEFAULT 'open',  -- open|reconciled|disputed
    created_at         TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    reconciled_at      TIMESTAMPTZ,
    reconciled_by      TEXT,
    UNIQUE(tenant_id, method, batch_date, currency)
);

-- Real link from each payment to the batch it was netted into - lets a
-- caller answer "which individual payments make up this batch" for real,
-- not just the aggregate figure.
ALTER TABLE canonical_payments ADD COLUMN IF NOT EXISTS settlement_batch_id UUID REFERENCES settlement_batches(batch_id);
