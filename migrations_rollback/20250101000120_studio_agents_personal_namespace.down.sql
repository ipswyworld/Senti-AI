-- DOWN for 20250101000120_studio_agents_personal_namespace.sql   (runbook: docs/runbooks/migration_rollback.md)
--
-- 120 changed data only: it deactivated every studio agent stored under the shared tenant 'personal'.
-- This down script reactivates exactly the rows recorded by capture_before_20250101000120.sql. Without that capture
-- it changes nothing and says so: Postgres cannot tell which rows 120 touched, and reactivating every 'personal'
-- agent would also revive ones a user had switched off on purpose. In that case recover the is_active values from
-- the pre-migration backup instead (runbook, "Data-only migrations").
--
-- SECURITY: reactivated personal agents are visible to and editable by every personal-tier user (the A-63 leak).
-- The API no longer serves studio routes without a workspace, so they stay unreachable, but prefer a forward fix.
-- Idempotent.

BEGIN;

DO $$
DECLARE n INT;
BEGIN
    IF to_regclass('rollback_capture.m20250101000120_studio_agents') IS NULL THEN
        RAISE WARNING '120 down: no pre-migration capture (rollback_capture.m20250101000120_studio_agents); '
                      'no rows reactivated. Restore studio_agents.is_active from the pre-migration backup if needed.';
    ELSE
        UPDATE studio_agents s SET is_active = TRUE
        FROM rollback_capture.m20250101000120_studio_agents c
        WHERE s.agent_id = c.agent_id AND s.tenant_id = 'personal' AND s.is_active = FALSE;
        GET DIAGNOSTICS n = ROW_COUNT;
        RAISE NOTICE '120 down: reactivated % captured personal-tier studio agents', n;
    END IF;

    IF to_regclass('public._sqlx_migrations') IS NOT NULL THEN
        DELETE FROM _sqlx_migrations WHERE version = 20250101000120;
    END IF;
END $$;

COMMIT;
