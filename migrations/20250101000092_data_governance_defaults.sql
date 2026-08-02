-- migrations/20250101000092_data_governance_defaults.sql
--
-- Data Engineering audit gap (task #321): "Data Governance" existed only as
-- two unrelated fragments — abac_policies (classification -> access
-- clearance) and data_retention_policies (per-tenant, per-entity_type,
-- opt-in rows only). There was no classification -> default handling
-- mapping at all, so an entity_type nobody had gotten around to writing an
-- explicit data_retention_policies row for just... never expired, forever,
-- with no visibility that anything was missing. This table is the real
-- default layer: same four classification values already used by
-- data_catalog.classification and abac_policies.resource_classification
-- (public|internal|confidential|pii), each mapped to a real default
-- retention/action/encryption/approval stance.
--
-- These are operator-adjustable defaults reflecting ordinary data-hygiene
-- practice, not legal advice or a jurisdiction-certified retention
-- schedule — same honesty framing already used for pricing_tiers.
CREATE TABLE IF NOT EXISTS data_governance_defaults (
    classification              TEXT        PRIMARY KEY, -- public|internal|confidential|pii
    default_retention_days      INT         NOT NULL,
    default_action               TEXT        NOT NULL DEFAULT 'archive', -- delete|anonymize|archive
    encryption_required          BOOLEAN     NOT NULL DEFAULT FALSE,
    requires_dpo_approval_to_delete BOOLEAN  NOT NULL DEFAULT FALSE,
    reason                        TEXT        NOT NULL,
    updated_at                    TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

INSERT INTO data_governance_defaults
    (classification, default_retention_days, default_action, encryption_required, requires_dpo_approval_to_delete, reason)
VALUES
    ('public',       3650, 'delete',    FALSE, FALSE, 'No confidentiality concern; long default so nothing public disappears prematurely.'),
    ('internal',     1825, 'archive',   TRUE,  FALSE, 'Ordinary business records; archived rather than deleted to preserve audit trail.'),
    ('confidential', 1095, 'archive',   TRUE,  TRUE,  'Sensitive business data; archival preserves evidence, deletion requires DPO sign-off.'),
    ('pii',           730, 'anonymize', TRUE,  TRUE,  'Personally identifiable data; shortest default window, anonymized rather than hard-deleted where a table supports it, deletion requires DPO sign-off.')
ON CONFLICT (classification) DO NOTHING;

ALTER TABLE data_governance_defaults ENABLE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS read_all ON data_governance_defaults;
CREATE POLICY read_all ON data_governance_defaults AS PERMISSIVE FOR SELECT TO app_user USING (TRUE);
DROP POLICY IF EXISTS bypass_rls ON data_governance_defaults;
CREATE POLICY bypass_rls ON data_governance_defaults AS PERMISSIVE FOR ALL TO senti_rls_bypass USING (TRUE) WITH CHECK (TRUE);

GRANT SELECT, INSERT, UPDATE ON ALL TABLES IN SCHEMA public TO app_user;
GRANT USAGE ON ALL SEQUENCES IN SCHEMA public TO app_user;
