#!/usr/bin/env python3
"""Concurrency load test for the money paths over real HTTP (A-29).

The race scripts in tests/concurrency/ prove the SQL patterns one at a time. This drives the REAL backend binary with
many simultaneous requests and then checks the money invariants in Postgres:

  1. replay storm   : C callers POST the same credit sale with ONE idempotency key -> exactly one journal entry, and
                      the customer's balance rises once.
  2. sale burst     : N distinct credit sales at once -> the ledger's AR balance for the customer equals the sum of the
                      sales (no lost or doubled posting), and the JSONB display cache agrees with the ledger (A-26).
  3. payment burst  : N distinct debt payments at once -> every journal balances, the ledger AR balance falls by the
                      sum, and every payment is attributed to the customer.
  4. stock version  : C callers adjust one item with the SAME expected_version -> exactly one succeeds, the rest 409
                      (A-24), and the quantity moved once.
  5. latency        : p50 / p95 / max per scenario, and no 5xx anywhere.

It mints its own JWTs (HS256, the secret the server was started with), like tests/e2e/api_smoke.py:

  JWT_SECRET=... DATABASE_URL=postgres://postgres:test@localhost:5544/senti BASE=http://127.0.0.1:8765 \\
    python tests/load/money_paths_load.py [--n 150] [--c 50]

Exit 1 when any invariant fails or any request returns 5xx.
"""
import argparse
import json
import os
import statistics
import sys
import time
import urllib.error
import urllib.request
import uuid
from concurrent.futures import ThreadPoolExecutor
from decimal import Decimal
from itertools import cycle

import jwt  # PyJWT
import psycopg2

BASE = os.environ.get("BASE", "http://127.0.0.1:8765").rstrip("/")
SECRET = os.environ.get("JWT_SECRET", "")
DSN = os.environ.get("DATABASE_URL", "postgres://postgres:test@localhost:5544/senti")

# The accounts the ledger widgets post to (core/api/src/api/handlers/ledger_widgets.rs).
ACCOUNTS = [("1010", "Cash on Hand", "asset"), ("1020", "M-Pesa Float", "asset"), ("1030", "Bank", "asset"),
            ("1040", "Accounts Receivable", "asset"), ("1050", "Inventory", "asset"),
            ("4010", "Sales Revenue", "revenue"), ("5010", "Cost of Goods Sold", "expense"),
            ("5020", "Operating Expenses", "expense")]


def token(sub: str, tenant: str) -> str:
    now = int(time.time())
    claims = {"sub": sub, "tier": "business", "mode": "business", "tenant_id": tenant, "exp": now + 3600,
              "iat": now, "jti": str(uuid.uuid4()), "role": "owner", "branch_id": None}
    return jwt.encode(claims, SECRET, algorithm="HS256")


def call(method: str, path: str, tok: str, body=None):
    """(status, json body, seconds)."""
    data = json.dumps(body).encode() if body is not None else None
    req = urllib.request.Request(BASE + path, data=data, method=method)
    req.add_header("content-type", "application/json")
    req.add_header("authorization", "Bearer " + tok)
    start = time.perf_counter()
    try:
        with urllib.request.urlopen(req, timeout=60) as r:
            raw = r.read().decode() or "null"
            return r.status, json.loads(raw), time.perf_counter() - start
    except urllib.error.HTTPError as e:
        raw = e.read().decode()
        try:
            parsed = json.loads(raw)
        except ValueError:
            parsed = raw
        return e.code, parsed, time.perf_counter() - start
    except (urllib.error.URLError, TimeoutError) as e:
        return 599, str(e), time.perf_counter() - start


class Report:
    def __init__(self):
        self.failures: list[str] = []
        self.server_errors = 0

    def check(self, name: str, ok: bool, detail: str = ""):
        print(("PASS  " if ok else "FAIL  ") + name + ("" if ok else f"   -> {detail}"))
        if not ok:
            self.failures.append(name)

    def latency(self, name: str, results):
        if not results:
            self.check(f"{name}: something to send", False, "an earlier scenario left nothing to act on")
            return
        secs = sorted(r[2] for r in results)
        five = sum(1 for r in results if r[0] >= 500)
        self.server_errors += five
        p95 = secs[min(len(secs) - 1, int(len(secs) * 0.95))]
        print(f"      {name}: n={len(secs)} p50={statistics.median(secs) * 1000:.0f}ms "
              f"p95={p95 * 1000:.0f}ms max={secs[-1] * 1000:.0f}ms 5xx={five}")


def burst(c: int, fn, items):
    with ThreadPoolExecutor(max_workers=c) as pool:
        return list(pool.map(fn, items))


def setup(cur, tenant: str):
    cur.execute("INSERT INTO tenants (tenant_id, name) VALUES (%s, 'load') ON CONFLICT DO NOTHING", (tenant,))
    for code, name, kind in ACCOUNTS:
        cur.execute("INSERT INTO gl_accounts (tenant_id, code, name, account_type) VALUES (%s, %s, %s, %s)",
                    (tenant, code, name, kind))
    cur.execute("INSERT INTO business_entities (tenant_id, entity_type, display_name) "
                "VALUES (%s, 'CUSTOMER_DEBTOR', 'Load customer') RETURNING id", (tenant,))
    customer = str(cur.fetchone()[0])
    cur.execute("INSERT INTO business_entities (tenant_id, entity_type, display_name, unit_price, custom_attributes) "
                "VALUES (%s, 'INVENTORY_ITEM', 'Load item', 10, '{\"quantity\": 1000}') RETURNING id", (tenant,))
    item = str(cur.fetchone()[0])
    return customer, item


def ledger_ar(cur, tenant: str, customer: str) -> Decimal:
    cur.execute("SELECT COALESCE(SUM(balance_owed), 0) FROM customer_receivables WHERE tenant_id = %s AND entity_id = %s",
                (tenant, customer))
    return Decimal(cur.fetchone()[0])


def jsonb_owed(cur, customer: str) -> Decimal:
    cur.execute("SELECT COALESCE((custom_attributes->>'balance_owed')::numeric, 0) FROM business_entities WHERE id = %s",
                (customer,))
    return Decimal(cur.fetchone()[0])


def unbalanced_journals(cur, tenant: str) -> int:
    cur.execute("SELECT COUNT(*) FROM (SELECT j.journal_id FROM gl_journal_entries j JOIN gl_journal_lines l "
                "ON l.journal_id = j.journal_id WHERE j.tenant_id = %s GROUP BY j.journal_id "
                "HAVING SUM(l.debit) <> SUM(l.credit)) x", (tenant,))
    return cur.fetchone()[0]


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--n", type=int, default=150, help="requests per burst")
    ap.add_argument("--c", type=int, default=50, help="concurrent callers")
    args = ap.parse_args()
    if not SECRET:
        print("JWT_SECRET is required (the secret the backend was started with)")
        return 2

    db = psycopg2.connect(DSN)
    db.autocommit = True
    cur = db.cursor()
    tenant = f"load-{uuid.uuid4().hex[:8]}"
    customer, item = setup(cur, tenant)
    # Several staff of one business: the gateway allows a business user 100 requests a minute, and the limit stays on.
    staff = cycle([token(f"u-{uuid.uuid4().hex[:6]}", tenant) for _ in range(8)])
    rep = Report()

    # 1. replay storm: one idempotency key, many callers
    key = f"replay-{uuid.uuid4()}"
    sale = {"amount": "100.00", "payment_method": "credit", "customer_entity_id": customer, "idempotency_key": key}
    res = burst(args.c, lambda _: call("POST", "/api/v2/workspace/ledger/sale", next(staff), sale), range(args.c))
    rep.latency("replay storm", res)
    cur.execute("SELECT COUNT(*) FROM gl_journal_entries WHERE tenant_id = %s AND reference = %s", (tenant, key))
    journals = cur.fetchone()[0]
    rep.check("replay storm: exactly one journal for one idempotency key", journals == 1, f"{journals} journals")
    rep.check("replay storm: the balance rose once", ledger_ar(cur, tenant, customer) == Decimal("100.00"),
              f"ledger AR {ledger_ar(cur, tenant, customer)}")

    # 2. sale burst: N distinct credit sales
    before = ledger_ar(cur, tenant, customer)
    sales = [{"amount": f"{(i % 7) + 1}.25", "payment_method": "credit", "customer_entity_id": customer,
              "idempotency_key": f"sale-{uuid.uuid4()}"} for i in range(args.n)]
    res = burst(args.c, lambda b: call("POST", "/api/v2/workspace/ledger/sale", next(staff), b), sales)
    rep.latency("sale burst", res)
    ok_total = sum(Decimal(s["amount"]) for s, r in zip(sales, res) if r[0] == 200)
    rep.check("sale burst: every sale succeeded", all(r[0] == 200 for r in res),
              f"statuses {sorted({r[0] for r in res})}")
    after = ledger_ar(cur, tenant, customer)
    rep.check("sale burst: ledger AR rose by exactly the sum of the sales", after - before == ok_total,
              f"rose {after - before}, sales {ok_total}")
    rep.check("sale burst: JSONB display cache agrees with the ledger", jsonb_owed(cur, customer) == after,
              f"jsonb {jsonb_owed(cur, customer)} vs ledger {after}")

    # 3. payment burst: N distinct debt payments, smaller than the balance so the JSONB clamp never engages
    before = ledger_ar(cur, tenant, customer)
    pays = [{"amount": "1.00", "payment_method": ["cash", "mpesa", "bank"][i % 3], "customer_entity_id": customer,
             "idempotency_key": f"pay-{uuid.uuid4()}"} for i in range(min(args.n, int(before) - 1))]
    res = burst(args.c, lambda b: call("POST", "/api/v2/workspace/ledger/debt-payment", next(staff), b), pays)
    rep.latency("payment burst", res)
    paid = Decimal(sum(1 for r in res if r[0] == 200))
    after = ledger_ar(cur, tenant, customer)
    rep.check("payment burst: ledger AR fell by exactly the sum of the payments", before - after == paid,
              f"fell {before - after}, paid {paid}")
    rep.check("payment burst: every journal balances", unbalanced_journals(cur, tenant) == 0,
              f"{unbalanced_journals(cur, tenant)} unbalanced")
    cur.execute("SELECT COUNT(*) FROM gl_journal_entries j WHERE j.tenant_id = %s AND j.source = 'debt_payment' "
                "AND NOT EXISTS (SELECT 1 FROM gl_journal_lines l WHERE l.journal_id = j.journal_id "
                "AND l.counterparty_entity_id = %s)", (tenant, customer))
    rep.check("payment burst: every payment is attributed to the customer", cur.fetchone()[0] == 0)

    # 4. stock version: everyone holds the same version, only one may win
    cur.execute("SELECT version, (custom_attributes->>'quantity')::numeric FROM business_entities WHERE id = %s", (item,))
    version, qty_before = cur.fetchone()
    adj = {"entity_id": item, "quantity_delta": -1, "reason": "correction", "expected_version": version}
    res = burst(args.c, lambda _: call("POST", "/api/v2/workspace/stock/adjust", next(staff), adj), range(args.c))
    rep.latency("stock version", res)
    wins = sum(1 for r in res if r[0] == 200)
    conflicts = sum(1 for r in res if r[0] == 409)
    rep.check("stock version: exactly one caller with a stale-able version wins", wins == 1, f"{wins} won")
    rep.check("stock version: the others get 409, not an error", conflicts == args.c - 1,
              f"{conflicts} conflicts, statuses {sorted({r[0] for r in res})}")
    cur.execute("SELECT (custom_attributes->>'quantity')::numeric FROM business_entities WHERE id = %s", (item,))
    rep.check("stock version: the quantity moved exactly once", cur.fetchone()[0] == qty_before - 1)

    rep.check("no request returned 5xx", rep.server_errors == 0, f"{rep.server_errors} server errors")
    print(f"\n{len(rep.failures)} failure(s)" if rep.failures else "\nall money-path invariants held under load")
    return 1 if rep.failures else 0


if __name__ == "__main__":
    sys.exit(main())
