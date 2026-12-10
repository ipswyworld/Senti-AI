# Smoke tests run against target slot before traffic switch

import argparse
import base64
import hashlib
import hmac
import json
import logging
import os
import sys
import time
import uuid

import httpx

logging.basicConfig(level="INFO", format="%(asctime)s %(levelname)s %(message)s")
logger = logging.getLogger("smoke_tests")

# Routes that need a signed-in caller. Without a token each must answer 401. With a valid token each must be wired
# and accept the token: anything but 401/404/405. A 5xx is accepted because the downstream workers (business engine,
# markets, currency, docgen, validation) are not started in the smoke stack; the gateway answering for them is the check.
PROTECTED = [
    ("GL trial balance",   "GET", "/api/v2/gl/trial-balance"),
    ("Markets search",     "GET", "/api/v2/markets/instruments/search"),
    ("Currency rates",     "GET", "/api/v2/currency/rates"),
    ("DocGen VAT return",  "POST", "/api/v2/generate/tax/vat-return"),
    ("Sanitizer",          "POST", "/api/v2/sanitize/text"),
    # The earlier list probed /markets/health, /generate/health and /sanitize/health, which are not routes; they only
    # looked fine because unauthenticated requests were refused before routing.
]
NOT_WIRED = {401, 404, 405}

PUBLIC = [
    {"name": "Health check",         "path": "/health",            "method": "GET",  "expect": [200]},
    {"name": "Auth endpoint exists", "path": "/api/v2/auth/login", "method": "POST", "expect": [400, 422]},
    {"name": "Injection blocked",    "path": "/api/v2/chat/message", "method": "POST",
     "body": {"content": "'; DROP TABLE users; --", "session_id": "test"}, "expect": [400, 401]},
]


def _b64(data: bytes) -> str:
    return base64.urlsafe_b64encode(data).rstrip(b"=").decode()


def mint_token(secret: str) -> str:
    """HS256 JWT with the claims the gateway issues (same shape as tests/e2e/api_smoke.py)."""
    now = int(time.time())
    header = {"alg": "HS256", "typ": "JWT"}
    claims = {"sub": "smoke-test-user", "tier": "staff", "mode": "staff", "tenant_id": None, "exp": now + 600,
              "iat": now, "jti": str(uuid.uuid4()), "role": "superadmin", "branch_id": None}
    signing_input = f"{_b64(json.dumps(header).encode())}.{_b64(json.dumps(claims).encode())}"
    sig = hmac.new(secret.encode(), signing_input.encode(), hashlib.sha256).digest()
    return f"{signing_input}.{_b64(sig)}"


def run_tests(base_url: str, jwt_secret: str = "") -> bool:
    client = httpx.Client(base_url=base_url, timeout=10, verify=False)
    passed = failed = 0

    def check(name, ok, status, expected):
        nonlocal passed, failed
        if ok:
            logger.info(f"PASS [{status}] {name}")
            passed += 1
        else:
            logger.error(f"FAIL [{status}] {name} (expected {expected})")
            failed += 1

    def call(method, path, body=None, token=None):
        headers = {"Authorization": f"Bearer {token}"} if token else {}
        if method == "GET":
            return client.get(path, headers=headers)
        return client.post(path, json=body or {}, headers=headers)

    for t in PUBLIC:
        try:
            r = call(t["method"], t["path"], t.get("body"))
            check(t["name"], r.status_code in t["expect"], r.status_code, t["expect"])
        except Exception as e:
            check(t["name"], False, f"error: {e}", t["expect"])

    for name, method, path in PROTECTED:
        try:
            r = call(method, path)
            check(f"{name}: refused without a token", r.status_code == 401, r.status_code, 401)
        except Exception as e:
            check(f"{name}: refused without a token", False, f"error: {e}", 401)

    if jwt_secret:
        token = mint_token(jwt_secret)
        for name, method, path in PROTECTED:
            try:
                r = call(method, path, token=token)
                check(f"{name}: wired and accepts a token", r.status_code not in NOT_WIRED, r.status_code,
                      f"not {sorted(NOT_WIRED)}")
            except Exception as e:
                check(f"{name}: wired and accepts a token", False, f"error: {e}", "a response")
        try:
            r = call("GET", "/api/v2/not-a-real-path", token=token)
            check("Unknown path is 404", r.status_code == 404, r.status_code, 404)
        except Exception as e:
            check("Unknown path is 404", False, f"error: {e}", 404)
    else:
        logger.warning("SMOKE_JWT_SECRET not set: skipping the signed-in checks")

    logger.info(f"Smoke tests: {passed} passed, {failed} failed")
    return failed == 0


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("--port", type=int, default=8000)
    parser.add_argument("--host", default="127.0.0.1")
    args = parser.parse_args()

    ok = run_tests(f"http://{args.host}:{args.port}", os.environ.get("SMOKE_JWT_SECRET", ""))
    sys.exit(0 if ok else 1)
