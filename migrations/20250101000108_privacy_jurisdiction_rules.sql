-- migrations/20250101000108_privacy_jurisdiction_rules.sql
--
-- Privacy gap closed (task #358): jurisdiction_rules (governance.rs) and
-- policy_pack.jurisdiction (policy/store.rs, real per-tenant/per-personal-
-- default jurisdiction codes, e.g. ['KE']) already exist and are already
-- consulted for FINANCIAL policy decisions - but nothing separately
-- tracked DATA-PRIVACY law (consent model, retention, DSR response
-- deadlines), which differs by regime independently of financial policy.
-- Reuses the exact same jurisdiction codes policy_pack.jurisdiction
-- already produces, rather than inventing a second code scheme.
--
-- Honest scope note: only GDPR (EU) and CCPA/CPRA (US-CA) response-time
-- figures below are seeded with real statutory numbers, because those are
-- the two this session can state with full confidence (GDPR Art. 12(3):
-- one month, extendable by two; CCPA/CPRA: 45 days, extendable by 45).
-- Kenya (KE, this platform's home jurisdiction), Nigeria (NG), India
-- (IN), and South Africa (ZA) rows are seeded with the regime identified
-- and consent_model set, but dsr_response_days left NULL rather than
-- guessing a specific day-count this session can't verify - a wrong
-- legal deadline is worse than an honestly-missing one. Real values for
-- those need a compliance/legal review pass, not an LLM guess.
CREATE TABLE IF NOT EXISTS privacy_jurisdiction_rules (
    jurisdiction_code   TEXT        PRIMARY KEY, -- matches policy_pack.jurisdiction's codes (ISO 3166-1 alpha-2, or 'EU'/'US-CA' for supranational/state regimes)
    regime_name          TEXT        NOT NULL,   -- GDPR|CCPA_CPRA|Kenya_DPA_2019|NDPA_2023|DPDP_2023|POPIA
    consent_model          TEXT        NOT NULL,   -- opt_in|opt_out
    dsr_response_days        INT,                    -- NULL = not yet verified, see header comment
    dsr_response_days_extendable_to INT,
    data_localization_required BOOLEAN  NOT NULL DEFAULT FALSE,
    retention_notes             TEXT,
    updated_at                    TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

INSERT INTO privacy_jurisdiction_rules (jurisdiction_code, regime_name, consent_model, dsr_response_days, dsr_response_days_extendable_to, data_localization_required, retention_notes) VALUES
    ('EU',    'GDPR',            'opt_in',  30, 90, FALSE, 'GDPR Art. 12(3): one month, extendable by two further months for complex requests. No blanket in-region storage mandate; cross-border transfer needs an Art. 46 safeguard instead.'),
    ('US-CA', 'CCPA_CPRA',       'opt_out', 45, 90, FALSE, 'CCPA/CPRA: 45 days, extendable once by an additional 45 days with notice to the consumer.'),
    ('KE',    'Kenya_DPA_2019',  'opt_in',  NULL, NULL, FALSE, 'Kenya Data Protection Act 2019 is real and in force (this platform''s home jurisdiction) - real statutory DSR response day-count not verified this session, needs legal review before relying on a specific number.'),
    ('NG',    'NDPA_2023',       'opt_in',  NULL, NULL, FALSE, 'Nigeria Data Protection Act 2023 - response timeframe not verified this session.'),
    ('IN',    'DPDP_2023',       'opt_in',  NULL, NULL, FALSE, 'India Digital Personal Data Protection Act 2023 - response timeframe not verified this session.'),
    ('ZA',    'POPIA',           'opt_in',  NULL, NULL, FALSE, 'South Africa POPIA - response timeframe not verified this session.')
ON CONFLICT (jurisdiction_code) DO NOTHING;

-- Real, trackable DSR (data subject request) log - lets the platform
-- actually measure "are we honoring the response deadline" instead of
-- just stating one in a table nobody checks against.
CREATE TABLE IF NOT EXISTS privacy_dsr_requests (
    request_id      UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    user_hash        TEXT,
    tenant_id         TEXT,
    request_type       TEXT        NOT NULL, -- export|delete
    jurisdiction_code    TEXT        REFERENCES privacy_jurisdiction_rules(jurisdiction_code),
    requested_at            TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    due_by                     TIMESTAMPTZ, -- NULL when the jurisdiction's dsr_response_days isn't verified yet
    fulfilled_at                  TIMESTAMPTZ
);
CREATE INDEX IF NOT EXISTS idx_privacy_dsr_requests_user ON privacy_dsr_requests(user_hash, requested_at DESC);
CREATE INDEX IF NOT EXISTS idx_privacy_dsr_requests_overdue ON privacy_dsr_requests(due_by) WHERE fulfilled_at IS NULL;
