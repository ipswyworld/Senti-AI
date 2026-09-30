-- migrations/20250101000112_template_lifecycle_inheritance.sql
--
-- new_additions.md Phase 2 items 5 + 6: template inheritance and template lifecycle states
-- for business_template_catalog (migration 68) and workspace_templates (migration 20).
--
--   parent_template_key  self-reference (FK) on business_template_catalog. workspace_templates already
--                        has the column (no FK, kept that way: compose_workspace tolerates dangling keys).
--   status               draft | published | deprecated. Existing rows are live today, so the default is
--                        'published'. The "browse templates" query should filter status = 'published'
--                        (or use business_template_browse); deprecated rows stay applyable by tenants that
--                        already use them but are hidden from browse.
--   cycle protection     BEFORE INSERT/UPDATE trigger (template_parent_guard) rejects self-parenting,
--                        cycles, and chains deeper than 6 levels (the same depth cap compose_workspace uses).
--   flattening           template_chain(kind, key)             ancestors, root first, cycle-safe
--                        resolve_business_template(key)        merged widgets / terminology / ai hints
--                        resolve_workspace_template(key)       merged components / nav / capabilities
--
-- Merge rules (child wins): widgets are unioned by widget_key with the nearest definition winning, ordered
-- root-first then by display_order and renumbered 0..n; terminology is a JSONB merge with the child's keys
-- overriding; ai_domain_hints are concatenated root-first and de-duplicated.
--
-- Also seeds the `retail` base template (and `supermarket`, which the document names) and points kiosk,
-- mini_market, hardware, agro_vet at it.
--
-- RLS: catalogs are global reference data. Everyone may read; only senti_rls_bypass (migrations / staff
-- jobs) may write. app_user therefore cannot modify a catalog row.

-- ── lifecycle + inheritance columns ──────────────────────────
ALTER TABLE business_template_catalog
    ADD COLUMN IF NOT EXISTS parent_template_key TEXT REFERENCES business_template_catalog(template_key) ON DELETE SET NULL,
    ADD COLUMN IF NOT EXISTS status              TEXT        NOT NULL DEFAULT 'published',
    ADD COLUMN IF NOT EXISTS version             INT         NOT NULL DEFAULT 1,
    ADD COLUMN IF NOT EXISTS published_at        TIMESTAMPTZ,
    ADD COLUMN IF NOT EXISTS deprecated_at       TIMESTAMPTZ,
    ADD COLUMN IF NOT EXISTS replaced_by         TEXT,
    ADD COLUMN IF NOT EXISTS updated_at          TIMESTAMPTZ NOT NULL DEFAULT NOW();

DO $$ BEGIN
    IF NOT EXISTS (SELECT 1 FROM pg_constraint WHERE conname = 'business_template_status_chk') THEN
        ALTER TABLE business_template_catalog ADD CONSTRAINT business_template_status_chk
            CHECK (status IN ('draft','published','deprecated'));
    END IF;
    IF NOT EXISTS (SELECT 1 FROM pg_constraint WHERE conname = 'business_template_no_self_parent_chk') THEN
        ALTER TABLE business_template_catalog ADD CONSTRAINT business_template_no_self_parent_chk
            CHECK (parent_template_key IS NULL OR parent_template_key <> template_key);
    END IF;
    IF NOT EXISTS (SELECT 1 FROM pg_constraint WHERE conname = 'business_template_version_chk') THEN
        ALTER TABLE business_template_catalog ADD CONSTRAINT business_template_version_chk CHECK (version >= 1);
    END IF;
END $$;

UPDATE business_template_catalog SET published_at = created_at
    WHERE status = 'published' AND published_at IS NULL;

CREATE INDEX IF NOT EXISTS idx_business_template_parent ON business_template_catalog (parent_template_key);
CREATE INDEX IF NOT EXISTS idx_business_template_status ON business_template_catalog (status, category);

COMMENT ON COLUMN business_template_catalog.parent_template_key IS
    'Template this one extends. Widgets/terminology/hints resolve by walking up (resolve_business_template).';
COMMENT ON COLUMN business_template_catalog.status IS
    'Lifecycle: draft (not browsable), published (browsable), deprecated (hidden from browse, still applyable).';

-- ── cycle / depth guard (shared by every template table) ─────
-- TG_ARGV[0] is the table name. Walks up from NEW.parent_template_key; raises if the walk reaches
-- NEW.template_key (cycle) or exceeds 6 ancestors.
CREATE OR REPLACE FUNCTION template_parent_guard() RETURNS TRIGGER
    LANGUAGE plpgsql AS $$
DECLARE
    cur   TEXT := NEW.parent_template_key;
    depth INT  := 0;
BEGIN
    IF NEW.parent_template_key IS NULL THEN
        RETURN NEW;
    END IF;
    IF NEW.parent_template_key = NEW.template_key THEN
        RAISE EXCEPTION 'template % cannot be its own parent', NEW.template_key
            USING ERRCODE = '23514';
    END IF;
    WHILE cur IS NOT NULL LOOP
        depth := depth + 1;
        IF cur = NEW.template_key THEN
            RAISE EXCEPTION 'template inheritance cycle: % -> ... -> %', NEW.template_key, NEW.parent_template_key
                USING ERRCODE = '23514';
        END IF;
        IF depth > 6 THEN
            RAISE EXCEPTION 'template inheritance deeper than 6 levels at %', NEW.template_key
                USING ERRCODE = '23514';
        END IF;
        EXECUTE format('SELECT parent_template_key FROM %I WHERE template_key = $1', TG_ARGV[0])
            INTO cur USING cur;
    END LOOP;
    RETURN NEW;
END $$;

DROP TRIGGER IF EXISTS trg_template_parent_guard ON business_template_catalog;
CREATE TRIGGER trg_template_parent_guard
    BEFORE INSERT OR UPDATE OF parent_template_key ON business_template_catalog
    FOR EACH ROW EXECUTE FUNCTION template_parent_guard('business_template_catalog');

DROP TRIGGER IF EXISTS trg_template_parent_guard ON workspace_templates;
CREATE TRIGGER trg_template_parent_guard
    BEFORE INSERT OR UPDATE OF parent_template_key ON workspace_templates
    FOR EACH ROW EXECUTE FUNCTION template_parent_guard('workspace_templates');

-- status/updated_at maintenance on catalogs
CREATE OR REPLACE FUNCTION template_lifecycle_touch() RETURNS TRIGGER
    LANGUAGE plpgsql AS $$
BEGIN
    NEW.updated_at := NOW();
    IF NEW.status = 'published' AND NEW.published_at IS NULL THEN
        NEW.published_at := NOW();
    END IF;
    IF NEW.status = 'deprecated' AND NEW.deprecated_at IS NULL THEN
        NEW.deprecated_at := NOW();
    END IF;
    IF NEW.status <> 'deprecated' THEN
        NEW.deprecated_at := NULL;
    END IF;
    RETURN NEW;
END $$;

DROP TRIGGER IF EXISTS trg_template_lifecycle_touch ON business_template_catalog;
CREATE TRIGGER trg_template_lifecycle_touch
    BEFORE INSERT OR UPDATE ON business_template_catalog
    FOR EACH ROW EXECUTE FUNCTION template_lifecycle_touch();

-- ── ancestor chain (root first) ──────────────────────────────
-- kind: 'business' | 'institutional' | 'workspace'. Cycle-safe even if a cycle somehow exists in the data
-- (path array) and capped at 7 rows (the template plus 6 ancestors).
CREATE OR REPLACE FUNCTION template_chain(p_kind TEXT, p_key TEXT)
    RETURNS TABLE (template_key TEXT, depth INT)
    LANGUAGE plpgsql STABLE AS $$
DECLARE
    tbl TEXT;
BEGIN
    tbl := CASE p_kind
        WHEN 'business'      THEN 'business_template_catalog'
        WHEN 'institutional' THEN 'institutional_template_catalog'
        WHEN 'workspace'     THEN 'workspace_templates'
        ELSE NULL END;
    IF tbl IS NULL THEN
        RAISE EXCEPTION 'unknown template kind %', p_kind USING ERRCODE = '22023';
    END IF;
    RETURN QUERY EXECUTE format($q$
        WITH RECURSIVE up(template_key, parent_template_key, lvl, path) AS (
            SELECT t.template_key, t.parent_template_key, 0, ARRAY[t.template_key]
            FROM %1$I t WHERE t.template_key = $1
          UNION ALL
            SELECT p.template_key, p.parent_template_key, up.lvl + 1, up.path || p.template_key
            FROM up JOIN %1$I p ON p.template_key = up.parent_template_key
            WHERE NOT p.template_key = ANY (up.path) AND up.lvl < 6
        )
        SELECT up.template_key, (max(up.lvl) OVER ()) - up.lvl AS depth
        FROM up ORDER BY up.lvl DESC
    $q$, tbl) USING p_key;
END $$;

COMMENT ON FUNCTION template_chain(TEXT, TEXT) IS
    'Ancestor chain of a template, root first (depth 0 = root). Cycle-safe, max 7 rows.';

-- ── flatten a business template ──────────────────────────────
CREATE OR REPLACE FUNCTION resolve_business_template(p_key TEXT)
    RETURNS TABLE (template_key TEXT, widgets JSONB, terminology JSONB, ai_domain_hints TEXT[], chain TEXT[])
    LANGUAGE sql STABLE AS $$
    WITH ch AS (
        SELECT c.template_key, c.depth, t.default_widgets, t.terminology, t.ai_domain_hints
        FROM template_chain('business', p_key) c
        JOIN business_template_catalog t ON t.template_key = c.template_key
    ),
    w AS (   -- nearest definition of each widget_key wins
        SELECT DISTINCT ON (e.elem->>'widget_key')
               e.elem, ch.depth, COALESCE((e.elem->>'display_order')::INT, 0) AS ord
        FROM ch, jsonb_array_elements(ch.default_widgets) AS e(elem)
        WHERE COALESCE(e.elem->>'widget_key', '') <> ''
        ORDER BY e.elem->>'widget_key', ch.depth DESC
    ),
    ordered AS (
        SELECT elem, row_number() OVER (ORDER BY depth, ord, elem->>'widget_key') - 1 AS n FROM w
    ),
    hints AS (
        SELECT array_agg(h ORDER BY first_pos) AS arr FROM (
            SELECT h, min(ch.depth * 1000 + o) AS first_pos
            FROM ch, unnest(ch.ai_domain_hints) WITH ORDINALITY AS u(h, o)
            GROUP BY h) s
    )
    SELECT p_key,
           COALESCE((SELECT jsonb_agg(jsonb_set(elem, '{display_order}', to_jsonb(n::INT)) ORDER BY n) FROM ordered), '[]'::JSONB),
           COALESCE((SELECT jsonb_object_agg(k, v) FROM (
                SELECT DISTINCT ON (kv.key) kv.key AS k, kv.value AS v
                FROM ch, jsonb_each(ch.terminology) kv
                ORDER BY kv.key, ch.depth DESC) s), '{}'::JSONB),
           COALESCE((SELECT arr FROM hints), ARRAY[]::TEXT[]),
           (SELECT array_agg(ch.template_key ORDER BY ch.depth) FROM ch)
    WHERE EXISTS (SELECT 1 FROM ch);
$$;

COMMENT ON FUNCTION resolve_business_template(TEXT) IS
    'Flattened view of a business template: child widgets/terminology override ancestors; hints concatenated.';

-- ── flatten a workspace (staff) template ─────────────────────
CREATE OR REPLACE FUNCTION resolve_workspace_template(p_key TEXT)
    RETURNS TABLE (template_key TEXT, components TEXT[], nav_sections TEXT[], capabilities TEXT[], chain TEXT[])
    LANGUAGE sql STABLE AS $$
    WITH ch AS (
        SELECT c.template_key, c.depth, t.components, t.nav_sections, t.capabilities
        FROM template_chain('workspace', p_key) c
        JOIN workspace_templates t ON t.template_key = c.template_key AND t.is_active
    )
    SELECT p_key,
           COALESCE((SELECT array_agg(DISTINCT x ORDER BY x) FROM ch, unnest(ch.components)   x), ARRAY[]::TEXT[]),
           COALESCE((SELECT array_agg(DISTINCT x ORDER BY x) FROM ch, unnest(ch.nav_sections) x), ARRAY[]::TEXT[]),
           COALESCE((SELECT array_agg(DISTINCT x ORDER BY x) FROM ch, unnest(ch.capabilities) x), ARRAY[]::TEXT[]),
           (SELECT array_agg(ch.template_key ORDER BY ch.depth) FROM ch)
    WHERE EXISTS (SELECT 1 FROM ch);
$$;

-- ── seed the retail base + supermarket, wire inheritance ─────
INSERT INTO business_template_catalog
    (template_key, display_name, category, description, default_widgets, terminology, ai_domain_hints, status) VALUES
('retail', 'Retail Shop (generic)', 'Retail & Wholesale',
 'Generic retail base: point of sale, stock counting and customer credit. Kiosk, mini-market, hardware and agro-vet templates extend it.',
 '[{"widget_key":"POS_GRID","display_order":0},{"widget_key":"STOCK_COUNTER","display_order":1},{"widget_key":"DEBT_LEDGER","display_order":2}]',
 '{"customer":"customer","stock":"stock","sale":"sale"}',
 ARRAY['retail margin and stock turnover','supplier credit and reorder timing'],
 'published'),
('supermarket', 'Supermarket', 'Retail & Wholesale',
 'Multi-till supermarket: barcode/aisle inventory and cashier shift reconciliation on top of the retail base.',
 '[{"widget_key":"SHIFT_CASHDROP","display_order":0}]',
 '{"aisle":"aisle","shift":"cashier shift"}',
 ARRAY['multi-till cashier shift reconciliation','shrinkage and theft-loss control'],
 'published')
ON CONFLICT (template_key) DO NOTHING;

UPDATE business_template_catalog SET parent_template_key = 'retail'
    WHERE template_key IN ('kiosk','mini_market','hardware','agro_vet','supermarket')
      AND parent_template_key IS NULL;

-- ── browse view: published only, with the flattened widget set ──
CREATE OR REPLACE VIEW business_template_browse AS
SELECT c.template_key, c.display_name, c.category, c.description, c.parent_template_key, c.version,
       r.widgets AS resolved_widgets, r.terminology AS resolved_terminology,
       r.ai_domain_hints AS resolved_ai_domain_hints
FROM business_template_catalog c
CROSS JOIN LATERAL resolve_business_template(c.template_key) r
WHERE c.status = 'published';

-- ── RLS: global read-only catalog ────────────────────────────
ALTER TABLE business_template_catalog ENABLE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS catalog_read ON business_template_catalog;
CREATE POLICY catalog_read ON business_template_catalog
    AS PERMISSIVE FOR SELECT TO PUBLIC USING (TRUE);
DROP POLICY IF EXISTS bypass_rls ON business_template_catalog;
CREATE POLICY bypass_rls ON business_template_catalog
    AS PERMISSIVE FOR ALL TO senti_rls_bypass USING (TRUE) WITH CHECK (TRUE);
