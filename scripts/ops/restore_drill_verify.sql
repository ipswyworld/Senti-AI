-- scripts/ops/restore_drill_verify.sql -- data fingerprint the restore drill compares source vs restore.
--
-- Prints, sorted:
--   count|<table>|<rows>        for EVERY base/partitioned table in public (exact count(*), not pg_class estimates)
--   sum|<table>|md5             content checksum over the key money/tenant tables (every column, every row,
--                               ordered by the row text so physical order does not matter)
-- Read-only; uses query_to_xml so it needs no helper objects. Run as a role that bypasses RLS (owner/superuser),
-- otherwise row-level security narrows the counts.

WITH tables AS (
    SELECT c.relname
    FROM pg_class c JOIN pg_namespace n ON n.oid = c.relnamespace
    WHERE n.nspname = 'public' AND c.relkind IN ('r', 'p') AND NOT c.relispartition
),
counts AS (
    SELECT format('count|%s|%s', relname,
                  (xpath('/row/c/text()',
                         query_to_xml(format('SELECT count(*) AS c FROM public.%I', relname), FALSE, TRUE, '')))[1]::text)
           AS line
    FROM tables
),
key_tables(relname) AS (
    VALUES ('tenants'), ('gl_accounts'), ('gl_journal_entries'), ('gl_journal_lines'),
           ('sales_invoices'), ('sales_invoice_lines'), ('sales_invoice_counters'), ('canonical_invoices')
),
sums AS (
    SELECT format('sum|%s|%s', relname,
                  (xpath('/row/h/text()',
                         query_to_xml(format('SELECT md5(COALESCE(string_agg(t::text, E''\n'' ORDER BY t::text), '''')) AS h '
                                             'FROM public.%I t', relname), FALSE, TRUE, '')))[1]::text)
           AS line
    FROM key_tables
)
SELECT line FROM counts
UNION ALL
SELECT line FROM sums
ORDER BY line;
