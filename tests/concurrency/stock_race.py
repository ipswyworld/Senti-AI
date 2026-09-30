#!/usr/bin/env python3
"""Lost-update proof for stock adjustment (P0-8 / A-25). SQL mirrors adjust_stock_inner in
core/api/src/api/handlers/ledger_widgets.rs.

N concurrent adjustments of +1 on one item. Correct final quantity is start + N.
  OLD: plain SELECT, then UPDATE to (read + delta)            -> updates are lost
  NEW: SELECT ... FOR UPDATE inside the transaction           -> exactly start + N
Exit 1 if the NEW pattern loses any update.
"""
import os
import sys
import threading
import uuid

import psycopg2

DSN = os.environ.get("DATABASE_URL", "postgres://postgres:test@localhost:5544/senti")
N = 25


def cols(cur):
    cur.execute("SELECT column_name, is_nullable, column_default FROM information_schema.columns "
                "WHERE table_name = 'business_entities'")
    return cur.fetchall()


def make_item(tenant: str) -> str:
    conn = psycopg2.connect(DSN); conn.autocommit = True
    cur = conn.cursor()
    cur.execute("INSERT INTO tenants (tenant_id, name) VALUES (%s, %s)", (tenant, "race"))
    required = [c for c, nullable, default in cols(cur) if nullable == "NO" and default is None]
    values = {"id": str(uuid.uuid4()), "tenant_id": tenant, "custom_attributes": '{"quantity": 0}'}
    for c in required:
        values.setdefault(c, "stock_item" if "type" in c or "kind" in c else "x")
    cur.execute(f"INSERT INTO business_entities ({', '.join(values)}) VALUES ({', '.join(['%s'] * len(values))})",
                list(values.values()))
    conn.close()
    return values["id"]


def run(pattern: str) -> float:
    tenant = "race-" + uuid.uuid4().hex[:8]
    item = make_item(tenant)
    barrier = threading.Barrier(N)

    def worker():
        conn = psycopg2.connect(DSN)          # transactional, like sqlx's tx
        cur = conn.cursor()
        barrier.wait()
        lock = " FOR UPDATE" if pattern == "new" else ""
        cur.execute("SELECT custom_attributes FROM business_entities WHERE id = %s::uuid AND tenant_id = %s" + lock,
                    (item, tenant))
        qty = cur.fetchone()[0].get("quantity", 0)
        cur.execute("UPDATE business_entities SET custom_attributes = jsonb_set(custom_attributes, '{quantity}', "
                    "to_jsonb(%s::float8)) WHERE id = %s::uuid AND tenant_id = %s", (qty + 1, item, tenant))
        conn.commit(); conn.close()

    ts = [threading.Thread(target=worker) for _ in range(N)]
    [t.start() for t in ts]; [t.join() for t in ts]
    conn = psycopg2.connect(DSN); cur = conn.cursor()
    cur.execute("SELECT custom_attributes->>'quantity' FROM business_entities WHERE id = %s::uuid", (item,))
    final = float(cur.fetchone()[0]); conn.close()
    return final


if __name__ == "__main__":
    old = [run("old") for _ in range(5)]
    new = [run("new") for _ in range(10)]
    print(f"OLD: {N} concurrent +1 adjustments, final quantity per run {old} (correct = {N})")
    print(f"NEW: final quantity per run {sorted(set(new))} (correct = {N})")
    sys.exit(0 if set(new) == {float(N)} else 1)
