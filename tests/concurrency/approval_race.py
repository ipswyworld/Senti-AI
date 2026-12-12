#!/usr/bin/env python3
"""Concurrency proof for the approval single-use rule (P0-8 / A-25).

Checks that a token is bound to its operation, scope, subject and approved amount, then fires N simultaneous callers at ONE approved approval token against a real Postgres and counts how many
"win" (would proceed to run the approved operation). The rule is that exactly one may.

  OLD pattern  (SELECT status='approved', then unconditional UPDATE ... 'consumed')  -> several winners
  NEW pattern  (single UPDATE ... WHERE status='approved' RETURNING)                 -> exactly one winner

The SQL here is the SQL in core/api/src/api/middleware/maker_checker.rs. Usage:
  DATABASE_URL=postgres://postgres:test@localhost:5544/senti python tests/concurrency/approval_race.py
Exit 1 if the new pattern ever lets more than one caller through.
"""
import os
import sys
import json
import threading
import uuid

import psycopg2

DSN = os.environ.get("DATABASE_URL", "postgres://postgres:test@localhost:5544/senti")
N = 30

OLD_SELECT = "SELECT 1 FROM approval_requests WHERE request_id = %s AND status = 'approved' AND expires_at > NOW()"
OLD_UPDATE = "UPDATE approval_requests SET status = 'consumed' WHERE request_id = %s"
# The consume statement in maker_checker.rs, with its bindings (operation type, scope, source id, approved fields).
NEW_CONSUME = ("UPDATE approval_requests SET status = 'consumed' WHERE request_id::TEXT = %s "
               "AND status = 'approved' AND expires_at > NOW() AND operation_type = %s AND tenant_id = %s "
               "AND (%s::TEXT IS NULL OR source_id = %s) AND operation_data @> %s::JSONB RETURNING request_id")
APPROVED = {"phone_number": "254700000001", "amount": 1000}


def consume(cur, token, op="payout_mpesa_b2c", tenant="t1", source_id=None, fields=None):
    cur.execute(NEW_CONSUME, (token, op, tenant, source_id, source_id, json.dumps(fields or APPROVED)))
    return cur.fetchone() is not None


def fresh_token(cur) -> str:
    rid = str(uuid.uuid4())
    cur.execute(
        "INSERT INTO approval_requests (request_id, tenant_id, operation_type, operation_data, requested_by, "
        "status, approved_by, expires_at, trace_id, source_id) VALUES (%s, 't1', 'payout_mpesa_b2c', %s, 'maker', "
        "'approved', 'checker', NOW() + interval '1 hour', 'trace', 'src-1')",
        (rid, json.dumps({**APPROVED, "remarks": "salary advance"})))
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
            won = consume(cur, token)
        if won:
            with lock:
                wins.append(1)
        conn.close()

    threads = [threading.Thread(target=caller) for _ in range(N)]
    [t.start() for t in threads]; [t.join() for t in threads]
    setup.close()
    return len(wins)


def bindings() -> list:
    """A token only fits the call it was approved for; a call it does not fit must leave it unconsumed."""
    conn = psycopg2.connect(DSN); conn.autocommit = True
    cur = conn.cursor()
    token = fresh_token(cur)
    misfits = {
        "different amount": dict(fields={**APPROVED, "amount": 1000000}),
        "different phone": dict(fields={**APPROVED, "phone_number": "254799999999"}),
        "amount missing": dict(fields={"phone_number": APPROVED["phone_number"], "amount": None}),
        "different operation": dict(op="payroll_approve"),
        "different tenant": dict(tenant="t2"),
        "different subject": dict(source_id="src-2"),
    }
    failures = [name for name, kw in misfits.items() if consume(cur, token, **kw)]
    if not consume(cur, token, source_id="src-1", fields={"amount": 1000.0, "phone_number": "254700000001"}):
        failures.append("the approved call itself (1000.0 == 1000) was refused")
    if consume(cur, token):
        failures.append("the token was usable twice")
    conn.close()
    return failures


if __name__ == "__main__":
    bad = bindings()
    print(f"BINDINGS: {'all held' if not bad else 'BROKEN: ' + ', '.join(bad)}")
    old = max(race("old") for _ in range(5))
    new = [race("new") for _ in range(20)]
    print(f"OLD pattern, {N} concurrent callers, worst of 5 runs: {old} callers got through (rule: 1)")
    print(f"NEW pattern, {N} concurrent callers, 20 runs: winners per run = {sorted(set(new))} (rule: exactly 1)")
    sys.exit(0 if set(new) == {1} and not bad else 1)
