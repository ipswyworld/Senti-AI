#!/usr/bin/env python3
"""What a developer API key may and may not do, over real HTTP (A-68).

Keys used to be refused everywhere, so nothing checked their limits. This creates real keys through the API and checks
that a read key reads but does not write, a test key never writes, a key is no way around its owner's workspace role,
a key and a sign-in token cannot be combined, and a revoked key stops working.

  JWT_SECRET=... DATABASE_URL=postgres://... BASE=http://127.0.0.1:8000 python tests/e2e/api_key_access.py
"""
import json
import os
import sys
import urllib.error
import urllib.request
import uuid

import psycopg2

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from api_smoke import BASE, DSN, call, check, results, token  # noqa: E402


def with_key(method, path, key, body=None, header="X-Senti-Key", also_token=None):
    req = urllib.request.Request(BASE + path, data=json.dumps(body).encode() if body is not None else None, method=method)
    req.add_header("content-type", "application/json")
    req.add_header(header, f"Bearer {key}" if header == "Authorization" else key)
    if also_token:
        req.add_header("Authorization", "Bearer " + also_token)
    try:
        with urllib.request.urlopen(req, timeout=60) as r:
            return r.status
    except urllib.error.HTTPError as e:
        return e.code


def main() -> int:
    db = psycopg2.connect(DSN)
    db.autocommit = True
    cur = db.cursor()
    tenant = f"keys-{uuid.uuid4().hex[:6]}"
    cur.execute("INSERT INTO tenants (tenant_id, name) VALUES (%s, 'keys')", (tenant,))
    people = {}
    for role in ("owner", "cashier"):
        user = f"key-{role}-{uuid.uuid4().hex[:6]}"
        cur.execute("INSERT INTO users (user_hash, tier) VALUES (%s, 'business')", (user,))
        cur.execute("INSERT INTO tenant_members (tenant_id, user_hash, role) VALUES (%s, %s, %s)", (tenant, user, role))
        people[role] = (user, token(user, "business", tenant))

    def new_key(role, permissions, environment="production"):
        status, body = call("POST", "/api/v2/developer/keys", people[role][1],
                            {"name": "e2e", "permissions": permissions, "environment": environment})
        if status != 200:
            raise SystemExit(f"could not create a key: {status} {body}")
        return body["key"], body["key_id"]

    units, unit = "/api/v2/business-units", {"name": "Key unit"}
    read, read_id = new_key("owner", ["read"])
    write, _ = new_key("owner", ["read", "write"])
    test, _ = new_key("owner", ["read", "write"], "sandbox")
    cashier, _ = new_key("cashier", ["read", "write"])

    def expect(name, got, wanted):
        check(name, got == wanted, f"expected {wanted}, got {got}")

    expect("a read key reads", with_key("GET", units, read), 200)
    expect("a read key works as a bearer token", with_key("GET", units, read, header="Authorization"), 200)
    expect("a read key does not write", with_key("POST", units, read, unit), 403)
    expect("a write key writes", with_key("POST", units, write, unit), 200)
    expect("a test key does not write", with_key("POST", units, test, unit), 403)
    expect("a cashier's key does not do an admin's work", with_key("POST", units, cashier, unit), 403)
    expect("a key cannot make keys", with_key("POST", "/api/v2/developer/keys", write, {"name": "x"}), 403)
    expect("a key and a token together are refused", with_key("GET", units, read, also_token=people["owner"][1]), 400)
    expect("an unknown key is refused", with_key("GET", units, "sk_live_" + "0" * 32), 401)

    call("GET", f"/api/v2/developer/keys/{read_id}", people["owner"][1])
    expect("opening a key's address does not revoke it", with_key("GET", units, read), 200)
    call("DELETE", f"/api/v2/developer/keys/{read_id}", people["owner"][1])
    expect("a revoked key stops working", with_key("GET", units, read), 401)

    cur.execute("DELETE FROM tenant_members WHERE user_hash = %s", (people["cashier"][0],))
    expect("a key stops working when its owner leaves the workspace", with_key("GET", units, cashier), 403)

    print(f"\n{sum(results)}/{len(results)} passed")
    return 0 if all(results) else 1


if __name__ == "__main__":
    sys.exit(main())
