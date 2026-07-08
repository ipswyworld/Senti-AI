-- migrations/20250101000021_mpesa_idempotency.sql
-- Track 1 Phase 3: M-Pesa hardening — idempotency + timeout/reversal support.
--
-- Problem: payment_link_transactions.mpesa_code had no uniqueness constraint,
-- so a duplicated Safaricom webhook delivery (Daraja retries callbacks that
-- don't get a fast enough response) could theoretically race two concurrent
-- `complete_transaction` calls into both reading status='pending' before
-- either commits, double-posting the same M-Pesa receipt to the GL.
--
-- Fix: a partial unique index (only enforced when mpesa_code is actually
-- set) — the database itself now refuses to let the same M-Pesa receipt
-- number complete two different transactions, as defense-in-depth alongside
-- the application-level `SELECT ... FOR UPDATE` row lock added in
-- payment_links_engine.py.

CREATE UNIQUE INDEX IF NOT EXISTS idx_pay_link_txn_mpesa_code_unique
    ON payment_link_transactions (mpesa_code)
    WHERE mpesa_code IS NOT NULL;

-- Status column was previously an unconstrained TEXT with the comment
-- `pending|completed|failed|refunded` — adding 'timed_out' and 'reversed'
-- (Safaricom's own terminology for a completed-then-reversed transaction)
-- to the set of statuses the application now uses. No schema change needed
-- since the column is plain TEXT, but recording the full valid set here so
-- the intent is documented in the migration history, not just in code.
COMMENT ON COLUMN payment_link_transactions.status IS
    'pending|completed|failed|refunded|timed_out|reversed';

-- Reversal audit trail: which transaction reversed which, and why. Kept
-- separate from payment_link_transactions itself so a reversal is always
-- an explicit, attributable, auditable event, not just a silent status flip.
CREATE TABLE IF NOT EXISTS payment_link_reversals (
    reversal_id       UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    txn_id            UUID        NOT NULL REFERENCES payment_link_transactions(txn_id),
    tenant_id         TEXT        NOT NULL,
    reversal_ref       TEXT        NOT NULL,  -- Safaricom's reversal transaction reference
    reason            TEXT,
    reversal_gl_journal_id UUID   REFERENCES gl_journal_entries(journal_id),
    reversed_at       TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_pay_link_reversals_txn ON payment_link_reversals(txn_id);
