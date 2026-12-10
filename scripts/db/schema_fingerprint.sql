-- scripts/db/schema_fingerprint.sql
--
-- Prints one sorted, stable line per schema object that a migration can change: relations (kind, RLS flags, ACL),
-- columns, constraints, indexes, policies, triggers, functions, the platform roles, default privileges, and a few
-- data probes for the migrations that change rows (119 dedupe, 120 deactivation).
--
-- Two databases (or one database at two points in time) are schema-identical for rollback purposes when this
-- output is byte-identical. Used by scripts/db/test_migration_rollbacks.sh; run with
--     psql -X -At -v ON_ERROR_STOP=1 -f schema_fingerprint.sql
-- Read-only. Safe to run against production.

WITH lines(line) AS (
    -- relations in public: kind, RLS enabled/forced, owner-independent ACL
    SELECT format('rel|%s|%s|rls=%s|force=%s|acl=%s',
                  c.relname, c.relkind, c.relrowsecurity, c.relforcerowsecurity,
                  COALESCE((SELECT string_agg(a::text, ',' ORDER BY a::text)
                            FROM unnest(c.relacl) a
                            WHERE split_part(a::text, '=', 1) <> pg_get_userbyid(c.relowner)), ''))
    FROM pg_class c JOIN pg_namespace n ON n.oid = c.relnamespace
    WHERE n.nspname = 'public' AND c.relkind IN ('r', 'p', 'v', 'm', 'S', 'f')

    UNION ALL
    -- columns
    SELECT format('col|%s|%s|%s|notnull=%s|default=%s|generated=%s',
                  c.relname, a.attname, format_type(a.atttypid, a.atttypmod), a.attnotnull,
                  COALESCE(pg_get_expr(d.adbin, d.adrelid), ''), a.attgenerated)
    FROM pg_attribute a
    JOIN pg_class c ON c.oid = a.attrelid
    JOIN pg_namespace n ON n.oid = c.relnamespace
    LEFT JOIN pg_attrdef d ON d.adrelid = a.attrelid AND d.adnum = a.attnum
    WHERE n.nspname = 'public' AND c.relkind IN ('r', 'p', 'v', 'm') AND a.attnum > 0 AND NOT a.attisdropped

    UNION ALL
    -- constraints
    SELECT format('con|%s|%s|%s|%s', c.relname, con.conname, con.contype, pg_get_constraintdef(con.oid))
    FROM pg_constraint con
    JOIN pg_class c ON c.oid = con.conrelid
    JOIN pg_namespace n ON n.oid = c.relnamespace
    WHERE n.nspname = 'public'

    UNION ALL
    -- indexes
    SELECT format('idx|%s|%s', tablename, indexdef) FROM pg_indexes WHERE schemaname = 'public'

    UNION ALL
    -- row-level security policies
    SELECT format('pol|%s|%s|%s|%s|%s|using=%s|check=%s',
                  tablename, policyname, permissive, cmd,
                  (SELECT string_agg(r, ',' ORDER BY r) FROM unnest(roles) r),
                  COALESCE(qual, ''), COALESCE(with_check, ''))
    FROM pg_policies WHERE schemaname = 'public'

    UNION ALL
    -- triggers (user triggers only)
    SELECT format('trg|%s|%s|%s', c.relname, t.tgname, pg_get_triggerdef(t.oid))
    FROM pg_trigger t
    JOIN pg_class c ON c.oid = t.tgrelid
    JOIN pg_namespace n ON n.oid = c.relnamespace
    WHERE n.nspname = 'public' AND NOT t.tgisinternal

    UNION ALL
    -- functions: signature + body hash + ACL
    SELECT format('fn|%s(%s)|%s|acl=%s', p.proname, pg_get_function_identity_arguments(p.oid), md5(p.prosrc),
                  COALESCE((SELECT string_agg(a::text, ',' ORDER BY a::text) FROM unnest(p.proacl) a), ''))
    FROM pg_proc p JOIN pg_namespace n ON n.oid = p.pronamespace
    WHERE n.nspname = 'public'

    UNION ALL
    -- the platform roles (cluster-global, created by 20250100000013)
    SELECT format('role|%s|login=%s|super=%s|bypassrls=%s|inherit=%s|createrole=%s|createdb=%s',
                  rolname, rolcanlogin, rolsuper, rolbypassrls, rolinherit, rolcreaterole, rolcreatedb)
    FROM pg_roles WHERE rolname IN ('app_user', 'senti_rls_bypass', 'senti_readonly')

    UNION ALL
    -- role memberships of those roles
    SELECT format('member|%s|in=%s', m.rolname, g.rolname)
    FROM pg_auth_members am
    JOIN pg_roles m ON m.oid = am.member
    JOIN pg_roles g ON g.oid = am.roleid
    WHERE m.rolname IN ('app_user', 'senti_rls_bypass', 'senti_readonly')
       OR g.rolname IN ('app_user', 'senti_rls_bypass', 'senti_readonly')

    UNION ALL
    -- default privileges (ALTER DEFAULT PRIVILEGES)
    SELECT format('defacl|%s|%s|%s', COALESCE(n.nspname, '*'), d.defaclobjtype,
                  (SELECT string_agg(a::text, ',' ORDER BY a::text) FROM unnest(d.defaclacl) a))
    FROM pg_default_acl d LEFT JOIN pg_namespace n ON n.oid = d.defaclnamespace

    UNION ALL
    -- data probes for migrations that change rows
    SELECT 'data|studio_agents|personal_active=' || count(*) FILTER (WHERE tenant_id = 'personal' AND is_active)
           || '|total=' || count(*)
    FROM studio_agents
    UNION ALL
    SELECT 'data|kg_relationships|rows=' || count(*) FROM kg_relationships
)
SELECT line FROM lines ORDER BY line;
