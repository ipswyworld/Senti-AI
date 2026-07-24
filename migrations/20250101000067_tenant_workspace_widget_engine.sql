-- migrations/20250101000067_tenant_workspace_widget_engine.sql
--
-- Task #238 (MSME/Institutional template+widget platform, see
-- docs/architecture/msme_institutional_template_platform.md). Adds the
-- metadata-driven schema layer that lets Business/Institutional
-- workspaces render a per-tenant template + widget set instead of a
-- fixed hardcoded UI, sitting on top of (not replacing) the already-real
-- double-entry engine (gl_accounts/gl_journal_entries/gl_journal_lines
-- from 20250100000012) and the already-real identity/workspace model
-- (tenants/tenant_members from 20250100000002, extended with real
-- multi-workspace switching in this same session — see auth.rs
-- list_workspaces/switch_workspace).
--
-- Naming note: the design doc calls this table "tenant_workspaces", but
-- that name is deliberately NOT reused here — tenants (+ tenant_members)
-- already IS the workspace/identity record post-#237, and introducing a
-- second table with an overlapping name would create exactly the kind
-- of dual-truth bug #237 just fixed (business_login's stale LIMIT 1).
-- tenant_workspace_config is a 1:1 config extension of an EXISTING
-- tenants row, not a new identity concept.

CREATE TABLE IF NOT EXISTS tenant_workspace_config (
    tenant_id           TEXT        PRIMARY KEY REFERENCES tenants(tenant_id) ON DELETE CASCADE,
    -- Template key. Business tenants: one of the taxonomy in plan doc
    -- section 3/9a (e.g. 'kiosk', 'matatu', 'bakery'), or 'other' while
    -- routed through the AI questionnaire/synthesizer (#241). Also
    -- doubles as the `industry` value gl_account_templates should be
    -- seeded/queried with for this tenant's chart of accounts (#239).
    template_type       TEXT        NOT NULL DEFAULT 'other',
    -- Soft/hard capacity gating (plan doc section 9c / task #242):
    -- {"max_active_crew": 15, "max_customer_records": 500,
    --  "max_daily_transactions": 200}. Empty object = unlimited (no
    -- gate enforced) until #242 defines real per-template defaults.
    capacity_limits      JSONB       NOT NULL DEFAULT '{}',
    -- Feature/module toggle grid shown in "App Store"-style settings,
    -- independent of which widgets are installed (a feature can gate
    -- behavior inside a widget rather than the widget's presence).
    active_features       JSONB       NOT NULL DEFAULT '{}',
    -- Local branding/theme hints (logo reference, accent color). Actual
    -- logo binary intentionally NOT stored here — plan doc section 4
    -- keeps that on-device for Business (flat, no-tenant-admin model);
    -- Institutional's tenant_branding table (20250101000057-adjacent)
    -- already covers server-side branding for that tier.
    ui_theme_config        JSONB       NOT NULL DEFAULT '{}',
    -- Raw answers from the "Other" onboarding questionnaire (#241) plus
    -- whatever free-text description drove the AI widget-mashup
    -- synthesizer — preserved for the Team Centre telemetry loop the
    -- user explicitly required (synthesized schemas that turn out
    -- popular should be promotable to an official template).
    onboarding_answers    JSONB       NOT NULL DEFAULT '{}',
    created_at            TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at            TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_tenant_workspace_config_template
    ON tenant_workspace_config (template_type);

-- ── INSTALLED WIDGETS ────────────────────────────────────────
-- What widgets (plan doc section 4/6 catalog) a tenant currently has
-- turned on, in what order, with what per-tenant layout overrides.
-- Deliberately NOT a fixed enum for widget_key — the catalog grows
-- (new widgets, Team-Centre-promoted synthesized ones) and an enum
-- migration for every addition would fight the exact flexibility this
-- whole layer exists to provide.

CREATE TABLE IF NOT EXISTS installed_widgets (
    id              UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id       TEXT        NOT NULL REFERENCES tenants(tenant_id) ON DELETE CASCADE,
    widget_key      TEXT        NOT NULL,   -- e.g. 'POS_GRID', 'DEBT_LEDGER', 'ROUTE_TRACKER'
    is_active       BOOLEAN     NOT NULL DEFAULT TRUE,
    display_order   INT         NOT NULL DEFAULT 0,
    layout_config   JSONB       NOT NULL DEFAULT '{}',
    -- Widget schema versioning (plan doc section 9c) — lets a widget's
    -- layout_config shape evolve without breaking tenants still on an
    -- older version; the widget's own handler decides how/when to
    -- lazily migrate a config forward on next interaction.
    schema_version  INT         NOT NULL DEFAULT 1,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at      TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE (tenant_id, widget_key)
);

CREATE INDEX IF NOT EXISTS idx_installed_widgets_tenant
    ON installed_widgets (tenant_id, is_active, display_order);

-- ── BUSINESS ENTITIES (flexible domain objects) ─────────────
-- The "medium-table" layout from the design doc: rather than a new
-- table per template for Vehicles/LeaseUnits/InventoryItems/etc, one
-- table with a typed entity_type + open custom_attributes JSONB. Common
-- query fields (display_name, unit_price, status) stay real relational
-- columns for speed; everything template-specific lives in JSONB.

CREATE TABLE IF NOT EXISTS business_entities (
    id                  UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id           TEXT        NOT NULL REFERENCES tenants(tenant_id) ON DELETE CASCADE,
    entity_type         TEXT        NOT NULL,   -- 'INVENTORY_ITEM' | 'CUSTOMER_DEBTOR' | 'VEHICLE' | 'LEASE_UNIT' | ...
    display_name        TEXT        NOT NULL,
    status               TEXT        NOT NULL DEFAULT 'ACTIVE',
    unit_price           NUMERIC(14,2),
    custom_attributes    JSONB       NOT NULL DEFAULT '{}',
    created_at           TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at           TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_business_entities_tenant_type
    ON business_entities (tenant_id, entity_type, status);

CREATE INDEX IF NOT EXISTS idx_business_entities_custom_attrs
    ON business_entities USING GIN (custom_attributes jsonb_path_ops);

-- ── ROW LEVEL SECURITY ───────────────────────────────────────
-- Follows this codebase's established convention (see
-- personal_transactions in 20250101000060, whose header honestly notes
-- current_tenant_id()'s underlying session-var setter has zero live
-- callers today — the actually-enforced scoping is the explicit
-- tenant_id = $1 bind every handler in this layer must use, matching
-- every other tenant-scoped table in this schema). RLS here is
-- defense-in-depth for the day that session-var wiring lands, not the
-- sole scoping mechanism.

ALTER TABLE tenant_workspace_config ENABLE ROW LEVEL SECURITY;
CREATE POLICY tenant_self_access ON tenant_workspace_config
    AS RESTRICTIVE FOR ALL TO app_user
    USING (tenant_id = current_tenant_id())
    WITH CHECK (tenant_id = current_tenant_id());
CREATE POLICY bypass_rls ON tenant_workspace_config
    AS PERMISSIVE FOR ALL TO senti_rls_bypass
    USING (true) WITH CHECK (true);

ALTER TABLE installed_widgets ENABLE ROW LEVEL SECURITY;
CREATE POLICY tenant_self_access ON installed_widgets
    AS RESTRICTIVE FOR ALL TO app_user
    USING (tenant_id = current_tenant_id())
    WITH CHECK (tenant_id = current_tenant_id());
CREATE POLICY bypass_rls ON installed_widgets
    AS PERMISSIVE FOR ALL TO senti_rls_bypass
    USING (true) WITH CHECK (true);

ALTER TABLE business_entities ENABLE ROW LEVEL SECURITY;
CREATE POLICY tenant_self_access ON business_entities
    AS RESTRICTIVE FOR ALL TO app_user
    USING (tenant_id = current_tenant_id())
    WITH CHECK (tenant_id = current_tenant_id());
CREATE POLICY bypass_rls ON business_entities
    AS PERMISSIVE FOR ALL TO senti_rls_bypass
    USING (true) WITH CHECK (true);
