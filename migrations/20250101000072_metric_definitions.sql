-- Semantic layer: a single, discoverable catalog of canonical business metrics, so
-- dashboards, AI agents, and reports compute "revenue" (or any other metric) the same way
-- instead of each reimplementing their own aggregation. Real gap this closes: audited the
-- codebase - fee/ (the Formula Execution Engine) computes individual financial FORMULAS
-- (PAYE, EMI, VAT, etc.), and core/api/src/knowledge_graph.rs models entity/relationship
-- ONTOLOGY - neither is a metrics semantic layer. There was no single place answering
-- "how is revenue computed, from which tables" that multiple consumers shared.
--
-- Deliberately metadata-only (no executable SQL column): the actual computation logic lives
-- as compiled Rust functions in core/api/src/semantic_layer.rs, dispatched by
-- `computation_ref`. Storing and dynamically exec'ing admin-authored SQL text would be a real
-- injection-adjacent risk for a table that (even if write-gated to superadmins today) is the
-- kind of surface that tends to get looser access over time - this table stays a catalog,
-- not an execution engine.
CREATE TABLE metric_definitions (
    metric_key       TEXT        PRIMARY KEY,           -- e.g. 'ledger.sales_revenue_total'
    display_name     TEXT        NOT NULL,               -- e.g. 'Total Sales Revenue'
    description      TEXT        NOT NULL,
    domain           TEXT        NOT NULL,               -- 'finance' | 'markets' | 'ops' | ...
    unit             TEXT        NOT NULL,               -- 'KES' | 'count' | 'percent' | ...
    computation_ref  TEXT        NOT NULL,               -- dispatch key resolved in semantic_layer.rs's match statement
    required_params  JSONB       NOT NULL DEFAULT '[]',  -- e.g. '["tenant_id", "start_date", "end_date"]'
    owner_team       TEXT        NOT NULL DEFAULT 'platform',
    created_at       TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at       TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- Real, grounded seed metrics - each computation_ref below has a matching resolver in
-- semantic_layer.rs that queries the same gl_journal_entries/gl_journal_lines/business_entities
-- tables ledger_widgets.rs's post_journal already posts to (Task #240) - not invented aggregates
-- against tables/columns that don't exist.
INSERT INTO metric_definitions (metric_key, display_name, description, domain, unit, computation_ref, required_params, owner_team) VALUES
    ('ledger.sales_revenue_total', 'Total Sales Revenue',
     'Sum of all POS/sale journal entries credited to the Sales Revenue account (4010) within a date range.',
     'finance', 'KES', 'ledger.sales_revenue_total',
     '["tenant_id", "start_date", "end_date"]', 'finance'),
    ('ledger.expense_total', 'Total Expenses',
     'Sum of all expense journal entries (source = expense) within a date range.',
     'finance', 'KES', 'ledger.expense_total',
     '["tenant_id", "start_date", "end_date"]', 'finance'),
    ('ledger.debt_outstanding_total', 'Total Outstanding Debt (Kitabu cha Madeni)',
     'Current sum of balance_owed across all customer entities for a tenant - a live balance, not a date-ranged flow.',
     'finance', 'KES', 'ledger.debt_outstanding_total',
     '["tenant_id"]', 'finance')
ON CONFLICT (metric_key) DO NOTHING;
