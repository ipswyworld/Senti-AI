-- Payment webhook callback hardening.
--
-- Two real bugs fixed here, found while adding inbound webhook signature
-- verification for M-Pesa/MoMo:
--
-- 1. `payments::callback` (core/api/src/api/handlers/payments.rs) has
--    always UPDATEd canonical_payments by `checkout_request_id`, and
--    `momo::callback` by `reference` matched against `external_receipt`
--    updates — but neither column existed on canonical_payments (see
--    migrations/20250100000011_erp_integration_engine.sql). Both handlers
--    wrapped the query in `let _ = ...` (swallowing the resulting runtime
--    error), so every successful M-Pesa/MoMo payment has been silently
--    failing to mark its canonical_payments row 'completed' - a silent
--    data-integrity bug, not just a missing security control.
-- 2. Neither callback verified who was calling it. Fixed in the handlers
--    themselves (shared-secret query param + correlate-then-transition
--    idempotent update); this migration only adds the columns needed for
--    correlation and to stop the previously-silent failure.

ALTER TABLE canonical_payments
    ADD COLUMN IF NOT EXISTS checkout_request_id TEXT,
    ADD COLUMN IF NOT EXISTS external_receipt    TEXT;

CREATE INDEX IF NOT EXISTS idx_canon_pay_checkout
    ON canonical_payments(checkout_request_id) WHERE checkout_request_id IS NOT NULL;
CREATE INDEX IF NOT EXISTS idx_canon_pay_reference
    ON canonical_payments(reference) WHERE reference IS NOT NULL;
