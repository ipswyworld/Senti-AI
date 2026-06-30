# Smoke tests run against target slot before traffic switch

import sys
import argparse
import httpx
import logging

logging.basicConfig(level="INFO", format="%(asctime)s %(levelname)s %(message)s")
logger = logging.getLogger("smoke_tests")

TESTS = [
    {"name": "Health check",          "path": "/health",                  "method": "GET",  "expect": 200},
    {"name": "Auth endpoint exists",  "path": "/api/v2/auth/login",       "method": "POST", "expect": [400, 422]},
    {"name": "GL trial balance",      "path": "/api/v2/gl/trial-balance", "method": "GET",  "expect": [200, 400]},
    {"name": "Markets health",        "path": "/api/v2/markets/health",   "method": "GET",  "expect": [200, 503]},
    {"name": "Currency endpoint",     "path": "/api/v2/currency/rates",   "method": "GET",  "expect": [200, 400]},
    {"name": "DocGen health",         "path": "/api/v2/generate/health",  "method": "GET",  "expect": [200, 404]},
    {"name": "Validation service",    "path": "/api/v2/sanitize/health",  "method": "GET",  "expect": [200, 502]},
    {"name": "Invalid path 404",      "path": "/not-a-real-path",         "method": "GET",  "expect": [404, 301]},
    {"name": "Injection blocked",     "path": "/api/v2/chat/message",     "method": "POST",
     "body": {"content": "'; DROP TABLE users; --", "session_id": "test"},
     "expect": 400},
]


def run_tests(base_url: str) -> bool:
    client  = httpx.Client(base_url=base_url, timeout=10, verify=False)
    passed  = 0
    failed  = 0

    for test in TESTS:
        try:
            if test["method"] == "GET":
                resp = client.get(test["path"])
            else:
                resp = client.post(test["path"], json=test.get("body", {}))

            expected = test["expect"]
            ok = (
                resp.status_code == expected
                if isinstance(expected, int)
                else resp.status_code in expected
            )

            if ok:
                logger.info(f"PASS [{resp.status_code}] {test['name']}")
                passed += 1
            else:
                logger.error(f"FAIL [{resp.status_code}] {test['name']} (expected {expected})")
                failed += 1

        except Exception as e:
            logger.error(f"ERROR {test['name']}: {e}")
            failed += 1

    logger.info(f"Smoke tests: {passed} passed, {failed} failed")
    return failed == 0


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("--port", type=int, default=8000)
    parser.add_argument("--host", default="127.0.0.1")
    args = parser.parse_args()

    ok = run_tests(f"http://{args.host}:{args.port}")
    sys.exit(0 if ok else 1)
