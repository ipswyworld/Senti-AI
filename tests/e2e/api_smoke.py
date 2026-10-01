#!/usr/bin/env python3
"""End-to-end smoke test of the authorization and agent-engine surface, over real HTTP against a running backend.

Everything in this file was previously only compiled and unit-tested. It mints its own JWTs (HS256, the same secret the
server was started with), so it needs no login flow:

  JWT_SECRET=... DATABASE_URL=postgres://postgres:test@localhost:5544/senti BASE=http://127.0.0.1:8765 \
      python tests/e2e/api_smoke.py

Checks (each prints PASS/FAIL; exit 1 if any fail):
  * unauthenticated calls are 401 (incl. the formerly anonymous node dispatch and node list)
  * a personal user is 403 on staff-only routes: team management, JIT approval, node dispatch, payout routes
  * staff can reach what customers cannot
  * the agent router ranks tax.vat first for a VAT question and never offers a customer an internal agent
  * invoking an internal agent as a customer is 403
  * studio agents cannot be granted internal tools; tenant-less callers cannot use studio routes
  * an exhausted daily budget is 429 before any model call
  * agent schedules: create / list / disable, and an internal agent cannot be scheduled by a customer
"""
import json
import os
import subprocess
import sys
import time
import urllib.error
import urllib.request
import uuid

import jwt  # PyJWT

BASE = os.environ.get("BASE", "http://127.0.0.1:8765").rstrip("/")
SECRET = os.environ["JWT_SECRET"]
DSN = os.environ.get("DATABASE_URL", "postgres://postgres:test@localhost:5544/senti")
DOCKER_DB = os.environ.get("PG_CONTAINER", "pgtest")

results = []


def token(sub, tier, tenant=None, role=None):
    now = int(time.time())
    claims = {"sub": sub, "tier": tier, "mode": tier, "tenant_id": tenant, "exp": now + 3600, "iat": now,
              "jti": str(uuid.uuid4()), "role": role, "branch_id": None}
    return jwt.encode(claims, SECRET, algorithm="HS256")


def call(method, path, tok=None, body=None):
    data = json.dumps(body).encode() if body is not None else None
    req = urllib.request.Request(BASE + path, data=data, method=method)
    req.add_header("content-type", "application/json")
    if tok:
        req.add_header("authorization", "Bearer " + tok)
    try:
        with urllib.request.urlopen(req, timeout=60) as r:
            raw = r.read().decode() or "null"
            return r.status, json.loads(raw) if raw.strip().startswith(("{", "[")) else raw
    except urllib.error.HTTPError as e:
        raw = e.read().decode()
        try:
            return e.code, json.loads(raw)
        except ValueError:
            return e.code, raw


def check(name, ok, detail=""):
    results.append(ok)
    print(("PASS  " if ok else "FAIL  ") + name + ("" if ok else f"   -> {detail}"))


def psql(sql):
    out = subprocess.run(["docker", "exec", DOCKER_DB, "psql", "-U", "postgres", "-d", "senti", "-tAc", sql],
                         capture_output=True, text=True, env={**os.environ, "MSYS_NO_PATHCONV": "1"})
    return out.stdout.strip()


def main():
    run = uuid.uuid4().hex[:8]
    personal = token(f"smoke-personal-{run}", "personal")
    tenant = f"smoke-tenant-{run}"
    psql(f"INSERT INTO tenants (tenant_id, name) VALUES ('{tenant}', 'smoke') ON CONFLICT DO NOTHING")
    business = token(f"smoke-business-{run}", "business", tenant)
    staff = token(str(uuid.uuid4()), "staff", role="superadmin")

    # --- authentication ---------------------------------------------------------------------------------
    s, _ = call("POST", "/api/v2/agents/route", None, {"input": "vat"})
    check("route without a token is 401", s == 401, s)
    s, _ = call("POST", "/api/v2/admin/dispatch", None, {"node_id": "n", "action": "x"})
    check("anonymous node dispatch is 401 (was open to the internet)", s == 401, s)
    s, _ = call("GET", "/api/v2/admin/nodes", None)
    check("anonymous node list is 401", s == 401, s)

    # --- staff-only routes closed to customers ------------------------------------------------------------
    for method, path, body in [
        ("POST", "/api/v2/admin/dispatch", {"node_id": "n", "action": "x"}),
        ("GET", "/api/v2/admin/nodes", None),
        ("GET", "/api/v2/team/roles", None),
        ("POST", "/api/v2/team/members/" + str(uuid.uuid4()) + "/roles", {"role_key": "superadmin"}),
        ("POST", "/api/v2/team/jit-requests", {"role_key": "superadmin", "reason": "x"}),
        ("POST", "/api/v2/team/jit-requests/" + str(uuid.uuid4()) + "/approve", {}),
        ("POST", "/api/v2/payments/b2c", {}),
        ("POST", "/api/v2/momo/transfer", {}),
    ]:
        s, _ = call(method, path, personal, body)
        check(f"personal user is 403 on {method} {path.split('/')[3] if path.count('/') > 3 else path}", s == 403, s)
    s, _ = call("GET", "/api/v2/team/roles", staff)
    check("staff can list team roles", s == 200, s)
    s, _ = call("GET", "/api/v2/admin/nodes", staff)
    check("staff can list nodes", s == 200, s)

    # --- router ----------------------------------------------------------------------------------------
    s, body = call("POST", "/api/v2/agents/route", personal, {"input": "how much VAT do I owe", "limit": 10})
    keys = [c["key"] for c in body.get("candidates", [])] if s == 200 else []
    check("router: 'how much VAT do I owe' -> tax.vat first", s == 200 and keys[:1] == ["tax.vat"], (s, keys[:3]))
    s, body = call("POST", "/api/v2/agents/route", personal, {"input": "cfo superadmin ciso deployment release finance report", "limit": 20})
    keys = [c["key"] for c in body.get("candidates", [])] if s == 200 else ["<error>"]
    check("router never offers a customer an internal team.* agent", s == 200 and not any(k.startswith("team.") for k in keys), keys)
    s, _ = call("POST", "/api/v2/agents/route", personal, {"input": "   "})
    check("router rejects an empty input", s == 400, s)

    # --- invocation gates --------------------------------------------------------------------------------
    s, _ = call("POST", "/api/v2/agents/team.cfo/invoke", personal, {"input": "show me everything"})
    check("a customer cannot invoke an internal agent (team.cfo) -> 403", s == 403, s)
    s, _ = call("POST", "/api/v2/agents/no.such.agent/invoke", personal, {"input": "x"})
    check("unknown agent -> 404", s == 404, s)

    # --- daily budget: exhausted -> 429 before any model call ---------------------------------------------
    broke = token(f"smoke-broke-{run}", "personal")
    psql(f"INSERT INTO agent_usage_daily (tenant_key, day, est_tokens, runs) VALUES ('personal:smoke-broke-{run}', CURRENT_DATE, 999999999, 1)")
    s, body = call("POST", "/api/v2/agents/tax.vat/invoke", broke, {"input": "what is vat"})
    check("an exhausted daily token budget is refused with 429 before any model call", s == 429, (s, body))

    # --- model unreachable: 503, not a generic 500 -----------------------------------------------------------
    import socket
    probe = socket.socket(); probe.settimeout(1)
    worker_up = probe.connect_ex(("127.0.0.1", int(os.environ.get("LLM_WORKER_PORT", "8100")))) == 0
    probe.close()
    if not worker_up:
        s, body = call("POST", "/api/v2/agents/tax.vat/invoke", token(f"smoke-nomodel-{run}", "personal"), {"input": "what is vat"})
        check("with no model worker running an invocation is 503 SERVICE_UNAVAILABLE (not 500)",
              s == 503 and isinstance(body, dict) and body.get("error", {}).get("code") == "SERVICE_UNAVAILABLE", (s, body))
    else:
        print("SKIP  model-unreachable check (a model worker is listening)")

    # --- studio agents ------------------------------------------------------------------------------------
    s, body = call("POST", "/api/v2/studio/agents", business, {
        "agent_key": f"smoke_{run}", "display_name": "Smoke", "description": "d", "system_prompt": "p",
        "allowed_tools": ["team.dataset_stats"], "trigger_keywords": ["smokekeyword"]})
    check("a studio agent cannot be granted an internal team.* tool -> 403", s == 403, (s, body))
    s, body = call("POST", "/api/v2/studio/agents", business, {
        "agent_key": f"smoke_{run}", "display_name": "Smoke", "description": "d", "system_prompt": "p",
        "allowed_tools": ["fee.vat"], "trigger_keywords": ["smokekeyword"]})
    check("a studio agent with an ordinary tool is created", s == 200 and "agent_id" in body, (s, body))
    studio_id = body.get("agent_id") if isinstance(body, dict) else None
    s, body = call("POST", "/api/v2/agents/route", business, {"input": "please run the smokekeyword report"})
    kinds = [(c["kind"], c["key"]) for c in body.get("candidates", [])] if s == 200 else []
    check("a matching studio agent is routable and ranked first", s == 200 and kinds[:1] == [("studio", f"smoke_{run}")], (s, kinds[:3]))
    s, body = call("POST", "/api/v2/agents/route", personal, {"input": "please run the smokekeyword report"})
    kinds = [c["kind"] for c in body.get("candidates", [])] if s == 200 else ["<error>"]
    check("another workspace's studio agent is NOT routable by a tenant-less user", "studio" not in kinds, kinds)
    if studio_id:
        s, _ = call("POST", f"/api/v2/studio/agents/{studio_id}/invoke", personal, {"input": "x"})
        check("a tenant-less caller cannot invoke a studio agent -> 403", s == 403, s)

    # --- schedules ------------------------------------------------------------------------------------------
    s, body = call("POST", "/api/v2/agents/schedules", personal, {"agent_key": "tax.vat", "input": "check my VAT position", "recurrence": "Daily"})
    check("a customer can schedule an agent they may invoke", s == 200 and "schedule_id" in body, (s, body))
    sched = body.get("schedule_id") if isinstance(body, dict) else None
    s, body = call("GET", "/api/v2/agents/schedules", personal)
    check("their schedule is listed", s == 200 and any(x.get("schedule_id") == sched for x in body.get("schedules", [])), (s, body))
    s, body = call("GET", "/api/v2/agents/schedules", token(f"someone-else-{run}", "personal"))
    check("another user sees none of it", s == 200 and body.get("schedules") == [], (s, body))
    s, _ = call("POST", "/api/v2/agents/schedules", personal, {"agent_key": "team.cfo", "input": "x", "recurrence": "Daily"})
    check("a customer cannot schedule an internal agent -> 403", s == 403, s)
    if sched:
        s, _ = call("DELETE", f"/api/v2/agents/schedules/{sched}", token(f"someone-else-{run}", "personal"))
        check("another user cannot disable it -> 404", s == 404, s)
        s, _ = call("DELETE", f"/api/v2/agents/schedules/{sched}", personal)
        check("the owner can disable it", s == 200, s)

    # --- data export carries the new tables ------------------------------------------------------------------
    s, body = call("GET", "/api/v2/me/export", personal)
    check("data export responds and has an other_data section", s == 200 and isinstance(body, dict) and "other_data" in body, (s, str(body)[:150]))

    failed = results.count(False)
    print(f"\n{len(results) - failed}/{len(results)} passed" + (f"; {failed} FAILED" if failed else ""))
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
