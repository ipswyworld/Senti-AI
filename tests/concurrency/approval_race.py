#!/usr/bin/env python3
"""Concurrency proof for the approval single-use rule (P0-8 / A-25).

Fires N simultaneous callers at ONE approved approval token against a real Postgres and counts how many
"win" (would proceed to run the approved operation). The rule is that exactly one may.

  OLD pattern  (SELECT status='approved', then unconditional UPDATE ... 'consumed')  -> several winners
  NEW pattern  (single UPDATE ... WHERE status='approved' RETURNING)                 -> exactly one winner

The SQL here is the SQL in core/api/src/api/middleware/maker_checker.rs. Usage:
  DATABASE_URL=postgres://postgres:test@localhost:5544/senti python tests/concurrency/approval_race.py
Exit 1 if the new pattern ever lets more than one caller through.
"""
import os
import sys
import threading
import uuid

import psycopg2

DSN = os.environ.get("DATABASE_URL", "postgres://postgres:test@localhost:5544/senti")
N = 30

OLD_SELECT = "SELECT 1 FROM approval_requests WHERE request_id = %s AND status = 'approved' AND expires_at > NOW()"
OLD_UPDATE = "UPDATE approval_requests SET status = 'consumed' WHERE request_id = %s"
NEW_CONSUME = ("UPDATE approval_requests SET status = 'consumed' WHERE request_id = %s "
               "AND status = 'approved' AND expires_at > NOW() RETURNING request_id")


def fresh_token(cur) -> str:
    rid = str(uuid.uuid4())
    cur.execute(
        "INSERT INTO approval_requests (request_id, tenant_id, operation_type, operation_data, requested_by, "
        "status, approved_by, expires_at, trace_id) VALUES (%s, 't1', 'payment', '{}', 'maker', 'approved', 'checker', "
        "NOW() + interval '1 hour', 'trace')", (rid,))
    return rid


def race(pattern: str) -> int:
    setup = psycopg2.connect(DSN); setup.autocommit = True
    token = fresh_token(setup.cursor())
    wins, lock, barrier = [], threading.Lock(), threading.Barrier(N)

    def caller():
        conn = psycopg2.connect(DSN); conn.autocommit = True
        cur = conn.cursor()
        barrier.wait()
        if pattern == "old":
            cur.execute(OLD_SELECT, (token,))
            won = cur.fetchone() is not None
            if won:
                cur.execute(OLD_UPDATE, (token,))
        else:
            cur.execute(NEW_CONSUME, (token,))
            won = cur.fetchone() is not None
        if won:
            with lock:
                wins.append(1)
        conn.close()

    threads = [threading.Thread(target=caller) for _ in range(N)]
    [t.start() for t in threads]; [t.join() for t in threads]
    setup.close()
    return len(wins)


if __name__ == "__main__":
    old = max(race("old") for _ in range(5))
    new = [race("new") for _ in range(20)]
    print(f"OLD pattern, {N} concurrent callers, worst of 5 runs: {old} callers got through (rule: 1)")
    print(f"NEW pattern, {N} concurrent callers, 20 runs: winners per run = {sorted(set(new))} (rule: exactly 1)")
    sys.exit(0 if set(new) == {1} else 1)
