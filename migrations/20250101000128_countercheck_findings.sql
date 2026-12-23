-- migrations/20250101000128_countercheck_findings.sql
--
-- Phase 11 (docs/architecture/new_additions.md): the Countercheck Engine's "Issues Found" queue.
--
-- The FEE says whether a figure is arithmetically and legally right; Countercheck asks whether it makes sense for
-- this workspace: an unbalanced journal, a supplier invoice entered twice, a claim paid without approval, an expense
-- line three times its usual month. Each checker in core/api/src/countercheck writes what it finds here instead of
-- interrupting the user, so problems stay visible and auditable until someone deals with them.
--
--   fingerprint   stable identity of one problem (checker + rule + the record it concerns). At most one
--                 open/acknowledged row per (tenant, fingerprint): a re-run refreshes last_seen_at and seen_count
--                 instead of adding a duplicate. A problem that stops being detected is closed as resolved by the
--                 next run of its checker. A dismissed fingerprint is not raised again.
--   fix_action    when one_click_fix_available, the exact action POST .../findings/:id/fix applies (for example
--                 cancelling the second copy of a duplicated supplier invoice). NULL otherwise.
--   escalation_path  who should act: accountant, manager, owner or compliance.

CREATE TABLE IF NOT EXISTS countercheck_findings (
    finding_id              UUID          PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id               TEXT          NOT NULL,
    checker                 TEXT          NOT NULL,
    rule_name               TEXT          NOT NULL,
    subject_ref             TEXT          NOT NULL,
    fingerprint             TEXT          NOT NULL,
    severity                TEXT          NOT NULL,
    confidence              NUMERIC(4,3)  NOT NULL,
    reason                  TEXT          NOT NULL,
    recommended_fix         TEXT          NOT NULL,
    one_click_fix_available BOOLEAN       NOT NULL DEFAULT FALSE,
    fix_action              JSONB,
    escalation_path         TEXT          NOT NULL,
    evidence                JSONB         NOT NULL DEFAULT '{}',
    status                  TEXT          NOT NULL DEFAULT 'open',
    status_note             TEXT,
    status_changed_by       TEXT,
    status_changed_at       TIMESTAMPTZ,
    first_seen_at           TIMESTAMPTZ   NOT NULL DEFAULT NOW(),
    last_seen_at            TIMESTAMPTZ   NOT NULL DEFAULT NOW(),
    seen_count              INT           NOT NULL DEFAULT 1,
    CONSTRAINT countercheck_checker_chk CHECK (checker IN
        ('financial','fraud','compliance','policy','history','document','data_quality')),
    CONSTRAINT countercheck_severity_chk CHECK (severity IN ('low','medium','high','critical')),
    CONSTRAINT countercheck_confidence_chk CHECK (confidence >= 0 AND confidence <= 1),
    CONSTRAINT countercheck_status_chk CHECK (status IN ('open','acknowledged','resolved','dismissed')),
    CONSTRAINT countercheck_escalation_chk CHECK (escalation_path IN ('accountant','manager','owner','compliance')),
    CONSTRAINT countercheck_fix_chk CHECK (one_click_fix_available = (fix_action IS NOT NULL))
);

CREATE UNIQUE INDEX IF NOT EXISTS ux_countercheck_active_fingerprint
    ON countercheck_findings (tenant_id, fingerprint) WHERE status IN ('open','acknowledged');
CREATE INDEX IF NOT EXISTS idx_countercheck_queue
    ON countercheck_findings (tenant_id, status, severity, last_seen_at DESC);
CREATE INDEX IF NOT EXISTS idx_countercheck_dismissed
    ON countercheck_findings (tenant_id, fingerprint) WHERE status = 'dismissed';

COMMENT ON TABLE countercheck_findings IS
    'Countercheck Engine (Phase 11) Issues Found queue: one row per detected problem, deduplicated by fingerprint.';

ALTER TABLE countercheck_findings ENABLE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS tenant_isolation ON countercheck_findings;
CREATE POLICY tenant_isolation ON countercheck_findings
    AS RESTRICTIVE FOR ALL TO app_user
    USING (tenant_id = current_tenant_id())
    WITH CHECK (tenant_id = current_tenant_id());
DROP POLICY IF EXISTS app_user_permissive ON countercheck_findings;
CREATE POLICY app_user_permissive ON countercheck_findings
    AS PERMISSIVE FOR ALL TO app_user USING (TRUE) WITH CHECK (TRUE);
DROP POLICY IF EXISTS bypass_rls ON countercheck_findings;
CREATE POLICY bypass_rls ON countercheck_findings
    AS PERMISSIVE FOR ALL TO senti_rls_bypass USING (TRUE) WITH CHECK (TRUE);

GRANT SELECT, INSERT, UPDATE ON countercheck_findings TO app_user;

-- The tenant-facing widget for the queue (widget catalog, migration 114).
INSERT INTO widget_catalog
    (widget_key, display_name, category, description, data_source_key, required_tier, required_permission,
     required_module, required_roles, default_w, default_h, min_w, min_h, max_w, max_h, resizable, implementation_status)
VALUES
    ('COUNTERCHECK_ISSUES', 'Issues Found', 'Governance & Risk',
     'Problems the Countercheck Engine found in the books: unbalanced journals, duplicate invoices and claims, '
     'payments without approval, unusual spending, missing KRA PINs.',
     'countercheck_findings', 'business', NULL, NULL, ARRAY['owner','org_admin','admin','accountant','manager']::TEXT[],
     6, 4, 3, 2, 12, 8, TRUE, 'available')
ON CONFLICT (widget_key) DO NOTHING;
