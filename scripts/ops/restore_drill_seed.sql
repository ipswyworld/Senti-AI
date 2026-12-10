-- scripts/ops/restore_drill_seed.sql -- the small, known dataset the restore drill backs up and restores.
--
-- Three tenants with deliberately different volumes (so a tenant-scoped query that leaks or loses rows is visible):
--   tenant          gl_accounts  journals (2 lines each)  sales invoices (2 lines each)  canonical invoices
--   drill_alpha     4            5                        4                              3
--   drill_beta      4            3                        2                              2
--   drill_gamma     4            2                        1                              1
-- Every value is deterministic (no random(), fixed dates) except generated UUIDs and created_at, which the drill
-- compares source-vs-restore rather than against constants. One transaction; fails loudly on any error.

BEGIN;

INSERT INTO tenants (tenant_id, name, tier) VALUES
    ('drill_alpha', 'Drill Alpha Traders', 'business'),
    ('drill_beta',  'Drill Beta Clinic',   'business'),
    ('drill_gamma', 'Drill Gamma Agro',    'business');

CREATE TEMP TABLE drill_volume (tenant_id TEXT PRIMARY KEY, journals INT, sales INT, canon INT) ON COMMIT DROP;
INSERT INTO drill_volume VALUES ('drill_alpha', 5, 4, 3), ('drill_beta', 3, 2, 2), ('drill_gamma', 2, 1, 1);

INSERT INTO gl_accounts (tenant_id, code, name, account_type, normal_balance)
SELECT v.tenant_id, a.code, a.name, a.account_type, a.normal_balance
FROM drill_volume v
CROSS JOIN (VALUES ('1000', 'Cash at bank',        'asset',     'debit'),
                   ('1100', 'Accounts receivable', 'asset',     'debit'),
                   ('2100', 'VAT payable',         'liability', 'credit'),
                   ('4000', 'Sales',               'revenue',   'credit')) a(code, name, account_type, normal_balance);

-- balanced journals: Dr Cash / Cr Sales, amount 1000 * n
INSERT INTO gl_journal_entries (tenant_id, entry_number, date, period, narration, total_debit, total_credit)
SELECT v.tenant_id, format('JE-2026-%s', lpad(n::text, 4, '0')), DATE '2026-11-01' + n, '2026-11',
       format('Drill journal %s', n), 1000 * n, 1000 * n
FROM drill_volume v CROSS JOIN LATERAL generate_series(1, v.journals) n;

INSERT INTO gl_journal_lines (journal_id, account_id, debit, credit, description, line_order)
SELECT je.journal_id, acc.account_id,
       CASE WHEN l.side = 'dr' THEN je.total_debit ELSE 0 END,
       CASE WHEN l.side = 'cr' THEN je.total_credit ELSE 0 END,
       je.narration, l.ord
FROM gl_journal_entries je
CROSS JOIN (VALUES ('dr', '1000', 1), ('cr', '4000', 2)) l(side, code, ord)
JOIN gl_accounts acc ON acc.tenant_id = je.tenant_id AND acc.code = l.code
WHERE je.tenant_id LIKE 'drill\_%';

-- issued sales invoices with two lines each (16% VAT on the standard line, zero-rated second line)
INSERT INTO sales_invoices (tenant_id, invoice_number, status, customer_name, invoice_date, due_date,
                            subtotal, vat_amount, total_amount, paid_amount, issued_at)
SELECT v.tenant_id, format('INV-2026-%s', lpad(n::text, 6, '0')), 'issued', format('Customer %s', n),
       DATE '2026-11-10' + n, DATE '2026-12-10' + n,
       500 * n + 100, 80 * n, 580 * n + 100, 0, TIMESTAMPTZ '2026-11-10 09:00:00+03' + n * INTERVAL '1 day'
FROM drill_volume v CROSS JOIN LATERAL generate_series(1, v.sales) n;

INSERT INTO sales_invoice_lines (invoice_id, tenant_id, line_no, description, quantity, unit_price, vat_code,
                                 net_amount, vat_amount, line_total)
SELECT si.invoice_id, si.tenant_id, l.line_no, l.descr, 1,
       CASE l.line_no WHEN 1 THEN si.subtotal - 100 ELSE 100 END,
       l.vat_code,
       CASE l.line_no WHEN 1 THEN si.subtotal - 100 ELSE 100 END,
       CASE l.line_no WHEN 1 THEN si.vat_amount ELSE 0 END,
       CASE l.line_no WHEN 1 THEN si.subtotal - 100 + si.vat_amount ELSE 100 END
FROM sales_invoices si
CROSS JOIN (VALUES (1, 'Goods', 'standard'), (2, 'Delivery', 'zero_rated')) l(line_no, descr, vat_code)
WHERE si.tenant_id LIKE 'drill\_%';

INSERT INTO sales_invoice_counters (tenant_id, year, last_number)
SELECT tenant_id, 2026, sales FROM drill_volume;

INSERT INTO canonical_invoices (tenant_id, invoice_number, date, subtotal, tax_amount, total, balance, status)
SELECT v.tenant_id, format('ERP-%s', n), DATE '2026-10-01' + n, 250.0 * n, 40.0 * n, 290.0 * n, 290.0 * n, 'open'
FROM drill_volume v CROSS JOIN LATERAL generate_series(1, v.canon) n;

COMMIT;
