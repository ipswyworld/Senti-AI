-- migrations/20250101000035_momo_external_receipt.sql
--
-- Track 3 Wave 3.4: MTN MoMo callback support. `canonical_payments`
-- already has `mpesa_receipt TEXT` (M-Pesa-specific per its own column
-- comment) — rather than mislabel an MTN MoMo `financialTransactionId`
-- as an "mpesa_receipt" (confusing for anyone reading the data later),
-- add a generic, rail-agnostic external receipt column that MoMo's
-- callback writes to. M-Pesa's existing callback/column are left
-- untouched — this is additive only.

ALTER TABLE canonical_payments ADD COLUMN IF NOT EXISTS external_receipt TEXT;
COMMENT ON COLUMN canonical_payments.external_receipt IS
    'Rail-agnostic external transaction reference (e.g. MTN MoMo financialTransactionId). mpesa_receipt stays M-Pesa-specific; new payment rails should use this column instead of overloading mpesa_receipt.';
