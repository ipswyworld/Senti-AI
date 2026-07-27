-- Generic idempotency-key protection for HTTP-triggered actions with real external side
-- effects (payment-gateway calls, loan submissions) where a client retry (timeout, dropped
-- connection, double-tap) must not repeat the action.
--
-- Real gap this closes: an idempotency audit of every mutating endpoint in
-- core/api/src/api/handlers/ found `ledger_widgets.rs`'s `post_journal` already had a
-- per-tenant, single-purpose version of this (checking gl_journal_entries.reference), but no
-- generic, reusable mechanism existed anywhere, and the outbound payment-initiation endpoints
-- (M-Pesa STK push/B2C, MTN MoMo request-to-pay/transfer) and loan application submission had
-- no idempotency protection at all - a retried STK push could double-charge a customer, a
-- retried B2C/transfer could double-pay a recipient.
--
-- endpoint+key is the natural key (not globally unique key alone - two different endpoints
-- must not collide on a client that happens to reuse a UUID). status starts 'in_progress' on
-- first sight of a key; becomes 'completed' with the stored response once the handler
-- finishes, so a retry with the same key replays that response without re-executing anything.
-- A row stuck at 'in_progress' (the request crashed before completing) is cleaned up by the
-- handler's failure path (DELETE), not by this table itself.
CREATE TABLE idempotency_keys (
    endpoint        TEXT        NOT NULL,
    key             TEXT        NOT NULL,
    status          TEXT        NOT NULL DEFAULT 'in_progress' CHECK (status IN ('in_progress', 'completed')),
    response_status INT,
    response_body   JSONB,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    completed_at    TIMESTAMPTZ,
    PRIMARY KEY (endpoint, key)
);

-- Reservations that crash mid-request (process killed before the handler's failure-path DELETE
-- runs) would otherwise block that key forever; a periodic sweep (not built here - this index
-- just makes such a sweep cheap when one is added) can find and clear stale 'in_progress' rows.
CREATE INDEX idx_idempotency_keys_stale ON idempotency_keys (status, created_at) WHERE status = 'in_progress';
