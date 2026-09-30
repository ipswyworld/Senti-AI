-- migrations/20250101000115_layout_presets.sql
--
-- new_additions.md Phase 2 item 7: layout presets. A named default layout_config that a tenant can apply
-- to all of its installed_widgets in one call. No new engine: installed_widgets.layout_config keeps
-- its free-form shape, the preset only merges a few well-known keys into it.
--
--   layout_presets         global presets (tenant_id NULL: executive / analyst / minimal / three_column)
--                          and optional tenant-owned presets (tenant_id set).
--   apply_layout_preset()  merges, for every installed widget of a tenant, the keys
--                          preset, columns, zone, order_in_zone, w, h, max_visible into layout_config.
--                          Keys the preset does not set are left alone, so tenant customisation of
--                          other keys survives. w/h come from widget_catalog (migration 114) according
--                          to size_mode: default = default size, compact = minimum, expanded = maximum.
--                          zone comes from category_rules (catalog category -> zone), falling back to
--                          default_zone. Returns the number of widgets updated.
--
-- RLS: a tenant reads global presets plus its own, and may only write its own. senti_rls_bypass manages
-- the global ones.

CREATE TABLE IF NOT EXISTS layout_presets (
    preset_id     UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    preset_key    TEXT        NOT NULL,
    tenant_id     TEXT        REFERENCES tenants(tenant_id) ON DELETE CASCADE,  -- NULL = global preset
    display_name  TEXT        NOT NULL,
    description   TEXT        NOT NULL DEFAULT '',
    columns       INT         NOT NULL DEFAULT 12,
    size_mode     TEXT        NOT NULL DEFAULT 'default',
    default_zone  TEXT        NOT NULL DEFAULT 'main',
    category_rules JSONB      NOT NULL DEFAULT '{}',
    layout_config JSONB       NOT NULL DEFAULT '{}',
    status        TEXT        NOT NULL DEFAULT 'published',
    created_at    TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at    TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CONSTRAINT layout_preset_key_chk     CHECK (preset_key ~ '^[a-z][a-z0-9_]*$'),
    CONSTRAINT layout_preset_columns_chk CHECK (columns BETWEEN 1 AND 24),
    CONSTRAINT layout_preset_size_chk    CHECK (size_mode IN ('default','compact','expanded')),
    CONSTRAINT layout_preset_zone_chk    CHECK (default_zone IN ('top','main','left','center','right','side')),
    CONSTRAINT layout_preset_status_chk  CHECK (status IN ('draft','published','deprecated')),
    CONSTRAINT layout_preset_rules_chk   CHECK (jsonb_typeof(category_rules) = 'object'),
    CONSTRAINT layout_preset_config_chk  CHECK (jsonb_typeof(layout_config) = 'object')
);

-- one key per scope: a global key, or a key per tenant
CREATE UNIQUE INDEX IF NOT EXISTS uq_layout_presets_scope_key
    ON layout_presets (COALESCE(tenant_id, ''), preset_key);
CREATE INDEX IF NOT EXISTS idx_layout_presets_tenant ON layout_presets (tenant_id, status);

COMMENT ON TABLE layout_presets IS
    'Named default layout_config blobs applied in bulk to installed_widgets (apply_layout_preset).';
COMMENT ON COLUMN layout_presets.category_rules IS
    'widget_catalog.category -> {"zone": "...", "rank": n}. Unlisted categories use default_zone.';

-- ── seed the four global presets ─────────────────────────────
INSERT INTO layout_presets
    (preset_key, tenant_id, display_name, description, columns, size_mode, default_zone, category_rules, layout_config) VALUES
('executive', NULL, 'Executive',
 'Headline financial and risk widgets across the top, detail below; large tiles, few at a time.',
 12, 'expanded', 'main',
 '{"Treasury & Executive":{"zone":"top","rank":0},"Compliance & Risk":{"zone":"top","rank":1},"Sales & Revenue":{"zone":"main","rank":0}}',
 '{"density":"comfortable","max_visible":8}'),
('analyst', NULL, 'Analyst',
 'Dense grid at default sizes with reports in the main area and operational feeds to the side.',
 12, 'default', 'main',
 '{"Operations":{"zone":"side","rank":0},"Inventory & Production":{"zone":"side","rank":1},"Compliance & Risk":{"zone":"main","rank":0}}',
 '{"density":"compact"}'),
('minimal', NULL, 'Minimal',
 'A single column of small tiles; nothing beyond the first few widgets is shown.',
 12, 'compact', 'main', '{}',
 '{"density":"compact","max_visible":4}'),
('three_column', NULL, 'Three column',
 'Three equal columns: money in the left, operations in the centre, compliance and admin on the right.',
 12, 'default', 'center',
 '{"Sales & Revenue":{"zone":"left","rank":0},"Credit, Debt & Payments":{"zone":"left","rank":1},"Treasury & Executive":{"zone":"left","rank":2},"Inventory & Production":{"zone":"center","rank":0},"Operations":{"zone":"center","rank":1},"Operations & Field":{"zone":"center","rank":2},"Staff, Labor & Shift":{"zone":"center","rank":3},"Compliance & Risk":{"zone":"right","rank":0},"Tax & Compliance":{"zone":"right","rank":1},"Tenant Administration":{"zone":"right","rank":2}}',
 '{"density":"comfortable","zone_span":4}')
ON CONFLICT (COALESCE(tenant_id, ''), preset_key) DO NOTHING;

-- ── apply a preset to a tenant's installed widgets ───────────
CREATE OR REPLACE FUNCTION apply_layout_preset(p_tenant_id TEXT, p_preset_key TEXT)
    RETURNS INT
    LANGUAGE plpgsql AS $$
DECLARE
    pr        layout_presets%ROWTYPE;
    n_updated INT;
BEGIN
    -- a tenant's own preset shadows a global one with the same key
    SELECT * INTO pr FROM layout_presets
     WHERE preset_key = p_preset_key AND status = 'published'
       AND (tenant_id = p_tenant_id OR tenant_id IS NULL)
     ORDER BY (tenant_id IS NULL)   -- tenant-owned first
     LIMIT 1;
    IF NOT FOUND THEN
        RAISE EXCEPTION 'layout preset % not found or not published', p_preset_key USING ERRCODE = 'P0002';
    END IF;

    WITH target AS (
        SELECT iw.id,
               COALESCE(pr.category_rules -> wc.category ->> 'zone', pr.default_zone)             AS zone,
               COALESCE((pr.category_rules -> wc.category ->> 'rank')::INT, 0)                    AS rank,
               CASE pr.size_mode WHEN 'compact'  THEN wc.min_w
                                 WHEN 'expanded' THEN wc.max_w
                                 ELSE wc.default_w END                                            AS w,
               CASE pr.size_mode WHEN 'compact'  THEN wc.min_h
                                 WHEN 'expanded' THEN wc.max_h
                                 ELSE wc.default_h END                                            AS h
        FROM installed_widgets iw
        LEFT JOIN widget_catalog wc ON wc.widget_key = iw.widget_key
        WHERE iw.tenant_id = p_tenant_id
    ),
    numbered AS (
        SELECT t.*, (row_number() OVER (PARTITION BY t.zone ORDER BY t.rank, t.id) - 1)::INT AS order_in_zone
        FROM target t
    )
    UPDATE installed_widgets iw SET
        layout_config = iw.layout_config
            || pr.layout_config
            || jsonb_build_object('preset', pr.preset_key, 'columns', pr.columns,
                                  'zone', nm.zone, 'order_in_zone', nm.order_in_zone)
            || CASE WHEN nm.w IS NOT NULL THEN jsonb_build_object('w', LEAST(nm.w, COALESCE((pr.layout_config->>'zone_span')::INT, nm.w)), 'h', nm.h) ELSE '{}'::JSONB END,
        updated_at = NOW()
    FROM numbered nm
    WHERE iw.id = nm.id;

    GET DIAGNOSTICS n_updated = ROW_COUNT;
    RETURN n_updated;
END $$;

COMMENT ON FUNCTION apply_layout_preset(TEXT, TEXT) IS
    'Bulk-apply a layout preset to a tenant''s installed_widgets; returns widgets updated.';

-- ── RLS ──────────────────────────────────────────────────────
ALTER TABLE layout_presets ENABLE ROW LEVEL SECURITY;

DROP POLICY IF EXISTS tenant_isolation_read ON layout_presets;
CREATE POLICY tenant_isolation_read ON layout_presets
    AS RESTRICTIVE FOR SELECT TO app_user
    USING (tenant_id IS NULL OR tenant_id = current_tenant_id());
DROP POLICY IF EXISTS tenant_isolation_write ON layout_presets;
CREATE POLICY tenant_isolation_write ON layout_presets
    AS RESTRICTIVE FOR INSERT TO app_user
    WITH CHECK (tenant_id = current_tenant_id());
DROP POLICY IF EXISTS tenant_isolation_update ON layout_presets;
CREATE POLICY tenant_isolation_update ON layout_presets
    AS RESTRICTIVE FOR UPDATE TO app_user
    USING (tenant_id = current_tenant_id()) WITH CHECK (tenant_id = current_tenant_id());
DROP POLICY IF EXISTS tenant_isolation_delete ON layout_presets;
CREATE POLICY tenant_isolation_delete ON layout_presets
    AS RESTRICTIVE FOR DELETE TO app_user
    USING (tenant_id = current_tenant_id());
DROP POLICY IF EXISTS app_user_permissive ON layout_presets;
CREATE POLICY app_user_permissive ON layout_presets
    AS PERMISSIVE FOR ALL TO app_user USING (TRUE) WITH CHECK (TRUE);
DROP POLICY IF EXISTS bypass_rls ON layout_presets;
CREATE POLICY bypass_rls ON layout_presets
    AS PERMISSIVE FOR ALL TO senti_rls_bypass USING (TRUE) WITH CHECK (TRUE);

DO $$ BEGIN
    IF EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'app_user') THEN
        GRANT SELECT, INSERT, UPDATE, DELETE ON layout_presets TO app_user;
    END IF;
END $$;
