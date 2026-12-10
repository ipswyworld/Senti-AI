-- DOWN for 20250101000121_sales_invoicing_and_receipts.sql   (runbook: docs/runbooks/migration_rollback.md)
--
-- Drops the five tables 121 created: sales_invoices, sales_invoice_lines, sales_invoice_payments,
-- sales_invoice_counters, receipt_deliveries (with their indexes, policies and grants).
--
-- DESTRUCTIVE: issued tax invoices, payments and receipts live in these tables. The script refuses to run while any
-- of them holds a row unless the session sets
--     senti.rollback_allow_data_loss = on      e.g.  PGOPTIONS='-c senti.rollback_allow_data_loss=on' psql -f ...
-- Take and verify a backup of these tables first (pg_dump -Fc -t 'sales_invoice*' -t receipt_deliveries). Invoice
-- numbers must not have gaps (KRA): never drop issued invoices to "redo" them; forward-fix instead.
-- Also roll back the application first: the sales invoicing / receipt handlers query these tables.
-- Idempotent. Roll back 124..122 first (strict reverse order).

BEGIN;

DO $$
DECLARE
    t     TEXT;
    rows  BIGINT := 0;
    n     BIGINT;
BEGIN
    FOREACH t IN ARRAY ARRAY['sales_invoices', 'sales_invoice_lines', 'sales_invoice_payments',
                             'sales_invoice_counters', 'receipt_deliveries'] LOOP
        IF to_regclass('public.' || t) IS NOT NULL THEN
            EXECUTE format('SELECT count(*) FROM (SELECT 1 FROM %I LIMIT 1) x', t) INTO n;
            rows := rows + n;
        END IF;
    END LOOP;
    IF rows > 0 AND COALESCE(current_setting('senti.rollback_allow_data_loss', TRUE), '') <> 'on' THEN
        RAISE EXCEPTION '121 down: refusing to drop sales invoicing tables that contain data '
                        '(back them up, then set senti.rollback_allow_data_loss=on)';
    END IF;
END $$;

DROP TABLE IF EXISTS receipt_deliveries;
DROP TABLE IF EXISTS sales_invoice_counters;
DROP TABLE IF EXISTS sales_invoice_payments;
DROP TABLE IF EXISTS sales_invoice_lines;
DROP TABLE IF EXISTS sales_invoices;

DO $$
BEGIN
    IF to_regclass('public._sqlx_migrations') IS NOT NULL THEN
        DELETE FROM _sqlx_migrations WHERE version = 20250101000121;
    END IF;
END $$;

COMMIT;
