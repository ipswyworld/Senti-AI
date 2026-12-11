#!/usr/bin/env python3
"""Concurrency proof for payroll approval (P0-8): one payroll run must be posted to the GL exactly once.

Fires N simultaneous approvers at ONE draft payroll run and counts journal postings.

  OLD pattern  (SELECT ... status='draft', post the journal, then UPDATE ... 'approved')      -> several postings
  NEW pattern  (one transaction: SELECT ... status='draft' FOR UPDATE, post, UPDATE, commit)   -> exactly one

The NEW pattern is what models/senti_ml/business/payroll/engine.py::approve_and_post does. "Posting the journal" is
an HTTP call to the ledger in the real code; here it is an insert into a postings table after a short delay, which
is the window the race needs. Runs in its own schema (created and dropped), so it does not depend on payroll_runs'
full column list. Usage:
  DATABASE_URL=postgres://postgres:test@localhost:5544/senti python tests/concurrency/payroll_approval_race.py
Exit 1 if the new pattern ever posts more than once.
"""
import os
import sys
import threading
import time
import uuid

import psycopg2

DSN = os.environ.get("DATABASE_URL", "postgres://postgres:test@localhost:5544/senti")
N = 20
SCHEMA = "concurrency_proof_payroll"


def setup():
    c = psycopg2.connect(DSN); c.autocommit = True
    cur = c.cursor()
    cur.execute(f"DROP SCHEMA IF EXISTS {SCHEMA} CASCADE")
    cur.execute(f"CREATE SCHEMA {SCHEMA}")
    cur.execute(f"CREATE TABLE {SCHEMA}.runs (run_id UUID PRIMARY KEY, status TEXT NOT NULL)")
    cur.execute(f"CREATE TABLE {SCHEMA}.postings (run_id UUID NOT NULL)")
    return c


def fresh_run(cur) -> str:
    rid = str(uuid.uuid4())
    cur.execute(f"INSERT INTO {SCHEMA}.runs VALUES (%s, 'draft')", (rid,))
    return rid


def approve_old(rid, barrier):
    c = psycopg2.connect(DSN); c.autocommit = True
    cur = c.cursor()
    barrier.wait()
    cur.execute(f"SELECT 1 FROM {SCHEMA}.runs WHERE run_id = %s AND status = 'draft'", (rid,))
    if cur.fetchone():
        time.sleep(0.05)                                  # the ledger HTTP call
        cur.execute(f"INSERT INTO {SCHEMA}.postings VALUES (%s)", (rid,))
        cur.execute(f"UPDATE {SCHEMA}.runs SET status = 'approved' WHERE run_id = %s", (rid,))
    c.close()


def approve_new(rid, barrier):
    c = psycopg2.connect(DSN)
    cur = c.cursor()
    barrier.wait()
    try:
        cur.execute(f"SELECT 1 FROM {SCHEMA}.runs WHERE run_id = %s AND status = 'draft' FOR UPDATE", (rid,))
        if cur.fetchone():
            time.sleep(0.05)                              # the ledger HTTP call, with the run row locked
            post = psycopg2.connect(DSN); post.autocommit = True   # posted outside this transaction, as in the code
            post.cursor().execute(f"INSERT INTO {SCHEMA}.postings VALUES (%s)", (rid,))
            post.close()
            cur.execute(f"UPDATE {SCHEMA}.runs SET status = 'approved' WHERE run_id = %s", (rid,))
        c.commit()
    finally:
        c.close()


def race(fn) -> int:
    admin = setup()
    cur = admin.cursor()
    rid = fresh_run(cur)
    barrier = threading.Barrier(N)
    threads = [threading.Thread(target=fn, args=(rid, barrier)) for _ in range(N)]
    for t in threads: t.start()
    for t in threads: t.join()
    cur.execute(f"SELECT count(*) FROM {SCHEMA}.postings WHERE run_id = %s", (rid,))
    n = cur.fetchone()[0]
    cur.execute(f"DROP SCHEMA {SCHEMA} CASCADE")
    admin.close()
    return n


def main() -> int:
    old = race(approve_old)
    print(f"OLD pattern: {N} concurrent approvals posted the payroll journal {old} time(s)")
    worst = 0
    for i in range(10):
        worst = max(worst, race(approve_new))
    print(f"NEW pattern: worst case over 10 runs = {worst} posting(s) (must be exactly 1)")
    return 0 if worst == 1 else 1


if __name__ == "__main__":
    sys.exit(main())
