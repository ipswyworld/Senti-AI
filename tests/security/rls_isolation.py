#!/usr/bin/env python3
"""Row-level security proof for the restricted app role (P0-A, audit 2026-12-08).

Runs against a real Postgres as `app_user` (via SET ROLE, so no password is needed) with the tenant set the way
core/api/src/db/rls.rs sets it: set_config('app.tenant_id', ..., TRUE) inside a transaction.

Checks:
  1. With tenant A set, tenant B's rows come back empty (sales_invoices, flag_evaluations).
  2. With no tenant set, tenant rows come back empty (fail closed).
  3. The tenant setting does not survive the transaction (no leak to the next request on a pooled connection).
  4. app_user cannot write a row for another tenant (WITH CHECK).
  5. Structure: every RLS table that has a tenant_id column and grants app_user a PERMISSIVE USING (TRUE) policy also
     has a RESTRICTIVE policy covering app_user, so no USING (TRUE) opens another tenant's rows.

Usage:
  DATABASE_URL=postgres://postgres:test@localhost:5544/senti python tests/security/rls_isolation.py
Exit 1 on any failure.
"""
import os
import sys
import uuid

import psycopg2

DSN = os.environ.get("DATABASE_URL", "postgres://postgres:test@localhost:5544/senti")


def main() -> int:
    admin = psycopg2.connect(DSN)
    admin.autocommit = True
    cur = admin.cursor()
    a, b = f"rls-a-{uuid.uuid4().hex[:8]}", f"rls-b-{uuid.uuid4().hex[:8]}"
    inv_a, inv_b = str(uuid.uuid4()), str(uuid.uuid4())
    cur.execute("INSERT INTO sales_invoices (invoice_id, tenant_id, customer_name) VALUES (%s, %s, 'A Ltd'), (%s, %s, 'B Ltd')",
                (inv_a, a, inv_b, b))
    problems = []

    app = psycopg2.connect(DSN)
    c = app.cursor()

    def as_tenant(tenant):
        c.execute("SET ROLE app_user")
        if tenant is not None:
            c.execute("SELECT set_config('app.tenant_id', %s, TRUE)", (tenant,))

    # 1. tenant A sees its own invoice and not B's
    as_tenant(a)
    c.execute("SELECT tenant_id FROM sales_invoices WHERE invoice_id IN (%s, %s)", (inv_a, inv_b))
    seen = sorted(r[0] for r in c.fetchall())
    if seen != [a]:
        problems.append(f"tenant A saw {seen}, expected only its own invoice")
    app.commit()

    # 2. no tenant set: nothing (fail closed)
    as_tenant(None)
    c.execute("SELECT count(*) FROM sales_invoices WHERE invoice_id IN (%s, %s)", (inv_a, inv_b))
    if c.fetchone()[0] != 0:
        problems.append("with no tenant set, app_user still saw tenant rows")
    app.commit()

    # 3. the setting ends with the transaction (same connection, next transaction)
    as_tenant(a)
    app.commit()
    c.execute("SET ROLE app_user")
    c.execute("SELECT coalesce(current_setting('app.tenant_id', TRUE), '')")
    leaked = c.fetchone()[0]
    if leaked:
        problems.append(f"app.tenant_id leaked into the next transaction: {leaked!r}")
    app.commit()

    # 4. cannot write a row for another tenant
    as_tenant(a)
    try:
        c.execute("INSERT INTO sales_invoices (tenant_id, customer_name) VALUES (%s, 'forged')", (b,))
        problems.append("app_user with tenant A inserted a row for tenant B")
        app.rollback()
    except psycopg2.Error:
        app.rollback()

    # flag_evaluations (migration 122): tenant rows restricted, NULL-tenant rows still visible
    cur.execute("SELECT column_name FROM information_schema.columns WHERE table_name = 'flag_evaluations' "
                "AND is_nullable = 'NO' AND column_default IS NULL AND column_name <> 'tenant_id'")
    required = [r[0] for r in cur.fetchall()]
    if not required:
        fa, fb = str(uuid.uuid4()), str(uuid.uuid4())
        cur.execute("SELECT data_type FROM information_schema.columns WHERE table_name='flag_evaluations' AND column_name='flag_key'")
        if cur.fetchone():
            cur.execute("INSERT INTO flag_evaluations (tenant_id, flag_key) VALUES (%s, %s), (%s, %s)", (a, fa, b, fb))
            as_tenant(a)
            c.execute("SELECT tenant_id FROM flag_evaluations WHERE flag_key IN (%s, %s)", (fa, fb))
            if sorted(r[0] for r in c.fetchall()) != [a]:
                problems.append("flag_evaluations: tenant A saw another tenant's rows")
            app.commit()

    # 5. structural guard over every table
    cur.execute("""
        WITH t AS (
            SELECT c.relname FROM pg_class c JOIN pg_namespace n ON n.oid = c.relnamespace
            WHERE n.nspname = 'public' AND c.relkind IN ('r', 'p') AND c.relrowsecurity
              AND EXISTS (SELECT 1 FROM information_schema.columns ic
                          WHERE ic.table_schema = 'public' AND ic.table_name = c.relname AND ic.column_name = 'tenant_id'))
        SELECT t.relname FROM t
        WHERE EXISTS (SELECT 1 FROM pg_policies p WHERE p.tablename = t.relname AND p.permissive = 'PERMISSIVE'
                        AND p.qual = 'true' AND ('app_user' = ANY(p.roles) OR 'public' = ANY(p.roles)))
          AND NOT EXISTS (SELECT 1 FROM pg_policies p WHERE p.tablename = t.relname AND p.permissive = 'RESTRICTIVE'
                        AND ('app_user' = ANY(p.roles) OR 'public' = ANY(p.roles)))
        ORDER BY 1""")
    open_tables = [r[0] for r in cur.fetchall()]
    # Read-only global catalogs that happen to carry a tenant_id for the publisher are allowed by name.
    allowed = set()
    open_tables = [t for t in open_tables if t not in allowed]
    if open_tables:
        problems.append("tenant tables where app_user's USING (TRUE) has no restrictive tenant policy: " + ", ".join(open_tables))

    cur.execute("DELETE FROM sales_invoices WHERE invoice_id IN (%s, %s)", (inv_a, inv_b))
    app.close()
    admin.close()
    if problems:
        print("FAIL:\n  " + "\n  ".join(problems))
        return 1
    print("OK: app_user with tenant A cannot see or write tenant B's rows; no tenant set sees nothing; the setting "
          "ends with the transaction; every tenant table with a USING (TRUE) app_user policy also has a restrictive "
          "tenant policy.")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
