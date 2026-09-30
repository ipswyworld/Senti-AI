-- migrations/20250101000116_optimistic_lock_versions.sql
--
-- Optimistic locking (MASTER_WORK_QUEUE A-24). Row locks (FOR UPDATE) serialise two writers; they do not protect
-- a client that READ a record, waited, and then writes based on what it saw. A `version` that increments on every
-- UPDATE lets a writer say "apply this only if it is still version N" and get a 409 when it is not.
--
-- The increment is a trigger, not application code, so no code path (present or future, Rust or SQL) can change a
-- row and forget to bump it. Callers opt in by sending `expected_version`; a caller that does not is unchanged.

CREATE OR REPLACE FUNCTION bump_row_version() RETURNS trigger AS $$
BEGIN
    -- If the writer supplied a version it must be the stored one (compare-and-set); otherwise just increment.
    IF NEW.version IS DISTINCT FROM OLD.version THEN
        RAISE EXCEPTION 'stale_version: row is at version %, writer had %', OLD.version, NEW.version
            USING ERRCODE = '40001';              -- serialization_failure: the API maps this to HTTP 409
    END IF;
    NEW.version := OLD.version + 1;
    RETURN NEW;
END;
$$ LANGUAGE plpgsql;

DO $$
DECLARE t TEXT;
BEGIN
    FOREACH t IN ARRAY ARRAY['business_entities', 'settlement_batches', 'customer_onboarding',
                             'compliance_cases', 'tenant_workspace_config']
    LOOP
        IF to_regclass(t) IS NOT NULL THEN
            EXECUTE format('ALTER TABLE %I ADD COLUMN IF NOT EXISTS version BIGINT NOT NULL DEFAULT 1', t);
            EXECUTE format('DROP TRIGGER IF EXISTS trg_bump_version ON %I', t);
            EXECUTE format('CREATE TRIGGER trg_bump_version BEFORE UPDATE ON %I FOR EACH ROW EXECUTE FUNCTION bump_row_version()', t);
        END IF;
    END LOOP;
END $$;
