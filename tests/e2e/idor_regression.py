#!/usr/bin/env python3
"""Permanent IDOR regression suite (A-08).

Workspace A creates one record of each kind through the API. Workspace B (a different tenant, signed in as its owner)
then tries to read, change and delete each record by its id. Every attempt must be refused with 403 or 404; B must
never get a 2xx. As a control, A must still be able to read its own record, so a broken route cannot pass by
refusing everyone. A fixture that cannot be created is reported as SKIP, never as a pass.

Every IDOR found in this codebase so far (compliance cases, settlement batches, approvals, studio agents, goal
checkpoints, onboarding) belongs here. Add a CASE whenever a new :id route ships.

  JWT_SECRET=... DATABASE_URL=postgres://postgres:test@localhost:5544/senti BASE=http://127.0.0.1:8765 \\
    python tests/e2e/idor_regression.py

Exit 1 on any cross-tenant success, or when nothing could be checked at all.
"""
import os
import sys
import uuid

import psycopg2

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from api_smoke import call, token  # noqa: E402  (same JWT minting and HTTP helper)

DSN = os.environ.get("DATABASE_URL", "postgres://postgres:test@localhost:5544/senti")
REFUSED = {403, 404}

# (name, create (method, path, body), id keys to look for in the response,
#  owner control (method, path) or None, attacks [(method, path, body)])  -- "{id}" is filled in, in paths and bodies.
CASES = [
    ("compliance case",
     ("POST", "/api/v2/compliance/cases", {"subject_ref": "idor-subject", "case_type": "aml"}), ["case_id", "id"],
     None,
     [("POST", "/api/v2/compliance/cases/{id}/assign", {"investigator": "attacker"}),
      ("POST", "/api/v2/compliance/cases/{id}/close", {"resolution": "closed by attacker"}),
      ("POST", "/api/v2/compliance/cases/{id}/notes", {"note": "attacker note"}),
      ("GET", "/api/v2/compliance/cases/{id}/notes", None),
      ("GET", "/api/v2/compliance/cases/{id}/evidence", None),
      ("POST", "/api/v2/compliance/evidence", {"case_id": "{id}", "user_hash": "attacker", "doc_type": "audit",
                                              "storage_path": "idor/x.txt", "content_base64": "aGVsbG8="})]),
    ("business unit",
     ("POST", "/api/v2/business-units", {"name": "IDOR unit"}), ["unit_id", "id"],
     ("GET", "/api/v2/business-units/{id}/members"),
     [("PATCH", "/api/v2/business-units/{id}", {"name": "renamed by attacker"}),
      ("POST", "/api/v2/business-units/{id}/members", {"user_hash": "attacker", "role": "member"}),
      ("GET", "/api/v2/business-units/{id}/members", None),
      ("DELETE", "/api/v2/business-units/{id}", None)]),
    ("goal",
     ("POST", "/api/v2/goals", {"description": "IDOR goal", "steps": [{"description": "step"}]}), ["goal_id", "id"],
     ("GET", "/api/v2/goals/{id}"),
     [("GET", "/api/v2/goals/{id}", None),
      ("GET", "/api/v2/goals/{id}/checkpoints", None),
      ("POST", "/api/v2/goals/{id}/execute-next", {})]),
    ("studio agent",
     ("POST", "/api/v2/studio/agents",
      {"agent_key": f"idor_{uuid.uuid4().hex[:6]}", "display_name": "IDOR agent", "allowed_tools": [],
       "trigger_keywords": []}), ["agent_id", "id"],
     ("GET", "/api/v2/studio/agents/{id}"),
     [("GET", "/api/v2/studio/agents/{id}", None),
      ("PATCH", "/api/v2/studio/agents/{id}", {"display_name": "hijacked"}),
      ("POST", "/api/v2/studio/agents/{id}/invoke", {"input": "hello"}),
      ("POST", "/api/v2/studio/agents/{id}/test", {"sample_input": "hello"}),
      ("DELETE", "/api/v2/studio/agents/{id}", None)]),
    ("approval request",
     ("POST", "/api/v2/approvals", {"operation_type": "credit_limit_change", "operation_data": {"limit": 1000},
                                    "source_id": "cust-1"}), ["request_id", "id"],
     None,
     [("POST", "/api/v2/approvals/{id}/approve", {"reason": "attacker"}),
      ("POST", "/api/v2/approvals/{id}/reject", {"reason": "attacker"})]),
    ("onboarding",
     ("POST", "/api/v2/onboarding", {"customer_ref": "idor-cust", "full_name": "IDOR Customer",
                                     "customer_type": "individual"}), ["onboarding_id", "id"],
     ("GET", "/api/v2/onboarding/{id}"),
     [("GET", "/api/v2/onboarding/{id}", None),
      ("POST", "/api/v2/onboarding/{id}/documents", {}),
      ("POST", "/api/v2/onboarding/{id}/assess", {})]),
    ("plugin",
     ("POST", "/api/v2/plugins", {"plugin_key": f"idor_{uuid.uuid4().hex[:6]}", "display_name": "IDOR plugin",
                                  "plugin_type": "workflow"}), ["plugin_id"],
     ("GET", "/api/v2/plugins/{id}"),
     [("GET", "/api/v2/plugins/{id}", None),
      ("PATCH", "/api/v2/plugins/{id}", {"display_name": "hijacked"}),
      ("POST", "/api/v2/plugins/{id}/deactivate", {}),
      ("POST", "/api/v2/plugins/{id}/activate", {}),
      ("POST", "/api/v2/plugins/{id}/publish", {}),
      ("DELETE", "/api/v2/plugins/{id}", None)]),
    ("edit log entry",
     ("POST", "/api/v2/collaboration/idor-doc/edits", {"entry_type": "comment", "content": "IDOR comment"}),
     ["entry_id"],
     None,
     [("POST", "/api/v2/collaboration/edits/{id}/resolve", {})]),
]


def find_id(body, keys):
    if isinstance(body, dict):
        for k in keys:
            if body.get(k):
                return str(body[k])
        for v in body.values():
            found = find_id(v, keys)
            if found:
                return found
    return None


def fill(body, rid):
    return None if body is None else {k: rid if v == "{id}" else v for k, v in body.items()}


def main() -> int:
    db = psycopg2.connect(DSN)
    db.autocommit = True
    cur = db.cursor()
    tenant_a, tenant_b = f"idor-a-{uuid.uuid4().hex[:6]}", f"idor-b-{uuid.uuid4().hex[:6]}"
    owner_a, owner_b = f"own-a-{uuid.uuid4().hex[:6]}", f"own-b-{uuid.uuid4().hex[:6]}"
    for tenant, owner in ((tenant_a, owner_a), (tenant_b, owner_b)):
        cur.execute("INSERT INTO tenants (tenant_id, name) VALUES (%s, 'idor') ON CONFLICT DO NOTHING", (tenant,))
        cur.execute("INSERT INTO users (user_hash) VALUES (%s) ON CONFLICT DO NOTHING", (owner,))
        # Owners, so the workspace-role gate (A-49) is not what refuses B: the tenant check must.
        cur.execute("INSERT INTO tenant_members (tenant_id, user_hash, role) VALUES (%s, %s, 'owner') "
                    "ON CONFLICT DO NOTHING", (tenant, owner))
    tok_a, tok_b = token(owner_a, "business", tenant_a, "owner"), token(owner_b, "business", tenant_b, "owner")

    leaks, skips, checked = [], [], 0
    for name, (cm, cpath, cbody), keys, control, attacks in CASES:
        status, body = call(cm, cpath, tok_a, cbody)
        rid = find_id(body, keys) if 200 <= status < 300 else None
        if not rid:
            skips.append(f"{name}: could not create the fixture ({status})")
            print(f"SKIP  {name}: create returned {status}")
            continue
        if control:
            s, _ = call(control[0], control[1].format(id=rid), tok_a)
            if not 200 <= s < 300:
                skips.append(f"{name}: the owner cannot read its own record ({s})")
                print(f"SKIP  {name}: owner control returned {s}")
                continue
        for method, path, abody in attacks:
            checked += 1
            s, resp = call(method, path.format(id=rid), tok_b, fill(abody, rid))
            ok = s in REFUSED
            print(("PASS  " if ok else "LEAK  ") + f"{name}: B {method} {path} -> {s}")
            if not ok:
                leaks.append(f"{name}: {method} {path} returned {s} to another workspace: {str(resp)[:160]}")

    print(f"\n{checked} cross-tenant attempts, {len(leaks)} leak(s), {len(skips)} skipped fixture(s)")
    for line in leaks:
        print("  LEAK " + line)
    for line in skips:
        print("  SKIP " + line)
    if not checked:
        print("nothing was checked: no fixture could be created")
    return 1 if leaks or not checked else 0


if __name__ == "__main__":
    sys.exit(main())
