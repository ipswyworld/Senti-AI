-- Phase 5: Feature Store real computation pipeline.
--
-- feature_definitions (20250101000039_data_platform_completion.sql) is
-- catalog-only: register_feature()/list_features() in data_platform.rs
-- store a feature's NAME and DESCRIPTION, but nothing ever computes or
-- stores an actual value, and last_computed_at is never written to by
-- anything. This table is the missing half: real computed values, one
-- row per (feature, entity), refreshed by a real compute job rather than
-- left as an unfillable column on the catalog table.
CREATE TABLE IF NOT EXISTS feature_values (
    value_id       UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    feature_id     UUID        NOT NULL REFERENCES feature_definitions(feature_id) ON DELETE CASCADE,
    -- The entity this value is FOR - e.g. a market symbol ("EQTY.NSE"),
    -- a tenant_id, a customer_id. Free-form text so one feature_values
    -- table serves every feature's entity type instead of a
    -- per-feature-type table.
    entity_key     TEXT        NOT NULL,
    value          NUMERIC     NOT NULL,
    computed_at    TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    -- What real data this value was computed from - honesty trail so a
    -- caller (or an auditor) can see the value isn't fabricated.
    computed_from  TEXT        NOT NULL,
    UNIQUE(feature_id, entity_key)
);
CREATE INDEX idx_feature_values_lookup ON feature_values(feature_id, entity_key);

ALTER TABLE feature_values ENABLE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS bypass_rls ON feature_values;
CREATE POLICY bypass_rls ON feature_values AS PERMISSIVE FOR ALL TO senti_rls_bypass USING (TRUE) WITH CHECK (TRUE);
-- feature_values has no tenant_id of its own (features are platform-wide
-- computations over market/entity data, not per-tenant records) - access
-- control is via the application layer (internal service-to-service
-- routes), same trust boundary as /internal/ledger/* already uses.
DROP POLICY IF EXISTS app_access ON feature_values;
CREATE POLICY app_access ON feature_values
    AS PERMISSIVE FOR ALL TO app_user USING (TRUE) WITH CHECK (TRUE);
