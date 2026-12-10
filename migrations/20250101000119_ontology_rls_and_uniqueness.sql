-- A-58: ontology ingestion gaps that are fixable in the schema.
--
-- (1) kg_entities / kg_relationships had a RESTRICTIVE tenant policy for app_user but no PERMISSIVE one, so app_user
--     could see no rows at all (a restrictive policy only narrows what a permissive policy allows), and the
--     senti_rls_bypass role had a bypass policy but no table grant. Only the postgres superuser could use the graph.
-- (2) kg_relationships had no unique index, so idempotency lived in code under an advisory lock. Duplicates are
--     collapsed (keeping the oldest row) and a unique index now enforces it.
-- (3) bank_statement_lines had no row-level security at all.

DO $$
DECLARE t TEXT;
BEGIN
    FOREACH t IN ARRAY ARRAY['kg_entities', 'kg_relationships'] LOOP
        EXECUTE format('DROP POLICY IF EXISTS app_user_permissive ON %I', t);
        EXECUTE format('CREATE POLICY app_user_permissive ON %I AS PERMISSIVE FOR ALL TO app_user USING (TRUE) WITH CHECK (TRUE)', t);
    END LOOP;
END $$;

-- (2) one relationship per (tenant, from, to, type)
DELETE FROM kg_relationships r
USING kg_relationships older
WHERE r.tenant_id = older.tenant_id
  AND r.from_entity_id = older.from_entity_id
  AND r.to_entity_id = older.to_entity_id
  AND r.relationship_type = older.relationship_type
  AND (older.created_at, older.relationship_id) < (r.created_at, r.relationship_id);

CREATE UNIQUE INDEX IF NOT EXISTS uq_kg_relationships_edge
    ON kg_relationships (tenant_id, from_entity_id, to_entity_id, relationship_type);

-- (3) bank statement lines: same tenant isolation as every other tenant table
ALTER TABLE bank_statement_lines ENABLE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS tenant_isolation ON bank_statement_lines;
CREATE POLICY tenant_isolation ON bank_statement_lines
    AS RESTRICTIVE FOR ALL TO app_user
    USING (tenant_id = current_tenant_id())
    WITH CHECK (tenant_id = current_tenant_id());
DROP POLICY IF EXISTS app_user_permissive ON bank_statement_lines;
CREATE POLICY app_user_permissive ON bank_statement_lines
    AS PERMISSIVE FOR ALL TO app_user USING (TRUE) WITH CHECK (TRUE);
DROP POLICY IF EXISTS bypass_rls ON bank_statement_lines;
CREATE POLICY bypass_rls ON bank_statement_lines
    AS PERMISSIVE FOR ALL TO senti_rls_bypass USING (TRUE) WITH CHECK (TRUE);

-- grants (roles are created in an earlier migration; guarded so a fresh test DB without them still migrates)
DO $$
BEGIN
    IF EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'app_user') THEN
        GRANT SELECT, INSERT, UPDATE, DELETE ON kg_entities, kg_relationships, bank_statement_lines TO app_user;
    END IF;
    IF EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'senti_rls_bypass') THEN
        GRANT SELECT, INSERT, UPDATE, DELETE ON kg_entities, kg_relationships, bank_statement_lines TO senti_rls_bypass;
    END IF;
END $$;
