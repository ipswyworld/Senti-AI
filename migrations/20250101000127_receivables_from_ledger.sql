-- migrations/20250101000127_receivables_from_ledger.sql
--
-- A-26: a customer's debt (Madeni) lived in business_entities.custom_attributes->>'balance_owed', updated beside
-- the ledger posting, so the same number existed twice and could drift (the JSONB side is clamped at zero, the
-- ledger is not; a failed or replayed side effect desynchronised them). The ledger becomes the source of truth:
--
--   * gl_journal_lines.counterparty_entity_id names the customer (or supplier) a line is about. Credit sales and
--     debt payments now set it (core/api/src/api/handlers/ledger_widgets.rs).
--   * customer_receivables derives each customer's balance from the Accounts Receivable account (code 1040).
--   * the tenant-wide "debt outstanding" metric reads the AR account itself, which includes every posting made
--     before this column existed.
--
-- The JSONB balance_owed stays as a display cache the apps already read; it is no longer authoritative.

ALTER TABLE gl_journal_lines ADD COLUMN IF NOT EXISTS counterparty_entity_id UUID;

CREATE INDEX IF NOT EXISTS idx_gl_journal_lines_counterparty
    ON gl_journal_lines (counterparty_entity_id)
    WHERE counterparty_entity_id IS NOT NULL;

-- security_invoker: the view runs with the CALLER's rights, so the row-level security on gl_journal_lines and
-- gl_journal_entries (migration 13) still confines each tenant to its own rows. A plain view would run as its
-- owner and bypass RLS.
CREATE OR REPLACE VIEW customer_receivables WITH (security_invoker = true) AS
SELECT j.tenant_id,
       l.counterparty_entity_id    AS entity_id,
       SUM(l.debit - l.credit)     AS balance_owed,
       MAX(j.date)                 AS last_movement_on
FROM gl_journal_lines l
JOIN gl_journal_entries j ON j.journal_id = l.journal_id
JOIN gl_accounts a        ON a.account_id = l.account_id
WHERE a.code = '1040'
  AND l.counterparty_entity_id IS NOT NULL
GROUP BY j.tenant_id, l.counterparty_entity_id;

COMMENT ON VIEW customer_receivables IS
    'A-26: per-customer receivable balance from the ledger (AR account 1040). Authoritative; business_entities.custom_attributes.balance_owed is only a display cache.';

-- The application role reads the view like the tables under it (migration 124's default privileges already cover
-- new relations; this is explicit so the view does not depend on which role ran the migration).
DO $$
BEGIN
    IF EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'app_user') THEN
        GRANT SELECT ON customer_receivables TO app_user;
    END IF;
END $$;

UPDATE metric_definitions
SET description = 'Current Accounts Receivable balance (ledger account 1040) for a tenant: every credit sale less every debt payment. A live balance, not a date-ranged flow. Per-customer figures: view customer_receivables.',
    updated_at  = NOW()
WHERE metric_key = 'ledger.debt_outstanding_total';
