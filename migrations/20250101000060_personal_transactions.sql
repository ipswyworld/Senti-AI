-- migrations/20250101000060_personal_transactions.sql
--
-- Real v1 personal-tier transaction ledger, for the apps/web/personal
-- Dashboard's honest "spending overview isn't connected yet" gap.
-- Confirmed no existing table fits: expense_claims/expense_line_items,
-- pos_transactions, treasury_transactions, portfolio_transactions are
-- all tenant_id-scoped business/institutional tables, not user_hash-
-- scoped personal ones. This is deliberately a real, bounded v1: manual
-- entry (+ a real destination for OCR-scanned receipts, which
-- previously had nowhere personal-tier to land) - not a bank/M-Pesa
-- statement importer, which is a genuinely separate, larger project.
--
-- RLS policy follows this codebase's established convention (see
-- users.user_self_access), even though direct verification this session
-- found db/rls.rs's RlsConnection::acquire (which sets the app.user_id/
-- app.tenant_id session vars these policies read via current_user_id())
-- has zero callers anywhere - the same as every other table's RLS
-- policy in this schema. The real, actually-enforced scoping is the
-- explicit user_hash = $1 bind in every query the handlers run, matching
-- this session's own me.rs endpoints.

CREATE TABLE IF NOT EXISTS personal_transactions (
    transaction_id UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    user_hash      TEXT        NOT NULL,
    amount_kes     NUMERIC(14,2) NOT NULL,
    direction      TEXT        NOT NULL DEFAULT 'expense', -- 'expense' | 'income'
    category       TEXT        NOT NULL DEFAULT 'other',
    description    TEXT        NOT NULL DEFAULT '',
    source         TEXT        NOT NULL DEFAULT 'manual',  -- 'manual' | 'ocr_receipt'
    occurred_at    TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    created_at     TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_personal_txn_user_date
    ON personal_transactions (user_hash, occurred_at DESC);

ALTER TABLE personal_transactions ENABLE ROW LEVEL SECURITY;

CREATE POLICY user_self_access ON personal_transactions
    AS RESTRICTIVE FOR ALL TO app_user
    USING (user_hash = current_user_id())
    WITH CHECK (user_hash = current_user_id());

CREATE POLICY bypass_rls ON personal_transactions
    AS PERMISSIVE FOR ALL TO senti_rls_bypass
    USING (true) WITH CHECK (true);
