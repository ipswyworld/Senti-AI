#!/usr/bin/env python3
"""Optimistic-lock proof (A-24), against migration 20250101000116.

1. An UPDATE that does not mention `version` still bumps it (no code path can forget).
2. An UPDATE that supplies a STALE version is refused with SQLSTATE 40001 (the API maps it to 409).
3. An UPDATE that supplies the CURRENT version succeeds.
4. N writers that all read version V and all try to write with expected V: exactly ONE wins.
Exit 1 on any violation.
"""
import os
import sys
import threading
import uuid

import psycopg2

DSN = os.environ.get("DATABASE_URL", "postgres://postgres:test@localhost:5544/senti")
N = 20


def make_item():
    c = psycopg2.connect(DSN); c.autocommit = True; cur = c.cursor()
    tenant = "ver-" + uuid.uuid4().hex[:8]
    cur.execute("INSERT INTO tenants (tenant_id, name) VALUES (%s, 'v')", (tenant,))
    cur.execute("SELECT column_name FROM information_schema.columns WHERE table_name='business_entities' "
                "AND is_nullable='NO' AND column_default IS NULL")
    vals = {"id": str(uuid.uuid4()), "tenant_id": tenant, "custom_attributes": "{}"}
    for (col,) in cur.fetchall():
        vals.setdefault(col, "stock_item" if ("type" in col or "kind" in col) else "x")
    cur.execute(f"INSERT INTO business_entities ({', '.join(vals)}) VALUES ({', '.join(['%s'] * len(vals))})", list(vals.values()))
    c.close()
    return vals["id"]


def version(item):
    c = psycopg2.connect(DSN); cur = c.cursor()
    cur.execute("SELECT version FROM business_entities WHERE id=%s::uuid", (item,)); v = cur.fetchone()[0]; c.close(); return v


def main() -> int:
    item = make_item()
    ok = True

    c = psycopg2.connect(DSN); c.autocommit = True; cur = c.cursor()
    v0 = version(item)
    cur.execute("UPDATE business_entities SET custom_attributes = '{\"a\":1}' WHERE id=%s::uuid", (item,))
    ok &= version(item) == v0 + 1
    print("1. plain update bumps version:", version(item) == v0 + 1)

    try:
        cur.execute("UPDATE business_entities SET version = %s, custom_attributes = '{\"a\":2}' WHERE id=%s::uuid", (v0, item))
        print("2. stale version refused: False (update was accepted!)"); ok = False
    except psycopg2.Error as e:
        refused = e.pgcode == "40001"
        print("2. stale version refused with 40001:", refused); ok &= refused

    cur_v = version(item)
    cur.execute("UPDATE business_entities SET version = %s, custom_attributes = '{\"a\":3}' WHERE id=%s::uuid", (cur_v, item))
    print("3. current version accepted and bumped:", version(item) == cur_v + 1); ok &= version(item) == cur_v + 1

    base = version(item)
    wins, barrier = [], threading.Barrier(N)

    def writer(i):
        conn = psycopg2.connect(DSN); conn.autocommit = True; cu = conn.cursor()
        barrier.wait()
        try:
            cu.execute("UPDATE business_entities SET version = %s, custom_attributes = %s WHERE id=%s::uuid",
                       (base, '{"writer": %d}' % i, item))
            wins.append(i)
        except psycopg2.Error as e:
            assert e.pgcode == "40001", e
        conn.close()

    ts = [threading.Thread(target=writer, args=(i,)) for i in range(N)]
    [t.start() for t in ts]; [t.join() for t in ts]
    print(f"4. {N} writers with the same expected version: winners = {len(wins)} (must be 1); final version = base+{version(item) - base}")
    ok &= len(wins) == 1 and version(item) == base + 1
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main())
