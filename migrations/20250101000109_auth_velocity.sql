-- migrations/20250101000109_auth_velocity.sql
--
-- Bot/credential-stuffing defense gap closed (task #359): confirmed via
-- direct read of core/api/src/api/handlers/auth.rs before writing this -
-- personal_login has NO password/OTP check at all (its own header
-- comment: "Phase 5: no OTP - beta mode"), meaning knowing/guessing a
-- phone number alone currently gets a valid session token. Real
-- credential verification is a separate, larger product decision this
-- migration does NOT make silently - what it DOES close is the real gap
-- that's actually in scope: nothing rate-limits login/register attempts
-- at all today, by IP or by identifier, so even the current beta-mode
-- flow can be hit at unlimited velocity from a single source (phone-
-- number enumeration, credential-stuffing once real auth exists, or
-- plain signup/resource abuse).
CREATE TABLE IF NOT EXISTS auth_attempts (
    attempt_id    BIGSERIAL   PRIMARY KEY,
    identifier    TEXT        NOT NULL, -- phone hash / email hash / tenant login identifier - never raw PII
    ip_address    TEXT,
    endpoint      TEXT        NOT NULL, -- personal_login|personal_register|business_login|institutional_login
    succeeded     BOOLEAN     NOT NULL,
    occurred_at   TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_auth_attempts_identifier ON auth_attempts(identifier, occurred_at DESC);
CREATE INDEX IF NOT EXISTS idx_auth_attempts_ip ON auth_attempts(ip_address, occurred_at DESC) WHERE ip_address IS NOT NULL;

-- Real range-partition candidate later (same pattern as #206) if volume
-- warrants it - not built preemptively, this table is new and unmeasured.
