#!/usr/bin/env bash
# DAST against a running Senti backend with OWASP ZAP (A-08).
#
#   BASE=http://127.0.0.1:8765 JWT_SECRET=... tests/dast/run_zap.sh
#
# Runs two ZAP scans in Docker:
#   1. zap-api-scan.py   - active scan of every operation in openapi.yaml (only 13 paths today: the spec is partial,
#                          which is why the baseline scan below also runs)
#   2. zap-baseline.py   - passive scan of what the spider reaches (headers, cookies, information leaks)
# Both send a business-tier bearer token so authenticated routes are exercised, not just the 401 they give anonymous
# callers. Findings are filtered by tests/dast/zap_rules.tsv (IGNORE only with a reason; FAIL for what must never
# ship). Reports land in tests/dast/reports/ (git-ignored).
#
# Exit status: non-zero when any FAIL-level rule fires (ZAP's -I is NOT passed, so warnings do not fail the run
# unless zap_rules.tsv promotes them).
#
# CI: the Tests job in ci.yml runs this against the compose stack and uploads the reports.
set -euo pipefail

BASE="${BASE:-http://127.0.0.1:8765}"
: "${JWT_SECRET:?JWT_SECRET is required (the secret the backend was started with)}"
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$HERE/../.." && pwd)"
REPORTS="$HERE/reports"
mkdir -p "$REPORTS"
chmod 777 "$REPORTS"   # ZAP runs as its own user inside the container
ZAP_IMAGE="${ZAP_IMAGE:-ghcr.io/zaproxy/zaproxy:stable}"

TOKEN="$(python - <<'PY'
import os, time, uuid, jwt
now = int(time.time())
print(jwt.encode({"sub": "dast-" + uuid.uuid4().hex[:6], "tier": "business", "mode": "business",
                  "tenant_id": "dast-tenant", "exp": now + 7200, "iat": now, "jti": str(uuid.uuid4()),
                  "role": "owner", "branch_id": None}, os.environ["JWT_SECRET"], algorithm="HS256"))
PY
)"

# ZAP runs in a container: reach a backend on the host through host.docker.internal.
TARGET="${BASE/127.0.0.1/host.docker.internal}"
TARGET="${TARGET/localhost/host.docker.internal}"
AUTH=(-z "-config replacer.full_list(0).description=auth -config replacer.full_list(0).enabled=true \
-config replacer.full_list(0).matchtype=REQ_HEADER -config replacer.full_list(0).matchstr=Authorization \
-config replacer.full_list(0).regex=false -config replacer.full_list(0).replacement=Bearer\ ${TOKEN}")

run_zap() {
  docker run --rm --add-host=host.docker.internal:host-gateway \
    -v "$ROOT:/zap/wrk:rw" -t "$ZAP_IMAGE" "$@"
}

status=0
# The spec's servers are https://api.senti.ai/v2; the gateway serves the same paths under /api/v2.
echo "== ZAP API scan (openapi.yaml) against $TARGET"
run_zap zap-api-scan.py -t /zap/wrk/openapi.yaml -f openapi -O "$TARGET/api/v2" \
  -c tests/dast/zap_rules.tsv -r tests/dast/reports/api-scan.html -J tests/dast/reports/api-scan.json \
  "${AUTH[@]}" || status=$?

echo "== ZAP baseline scan against $TARGET"
run_zap zap-baseline.py -t "$TARGET" \
  -c tests/dast/zap_rules.tsv -r tests/dast/reports/baseline.html -J tests/dast/reports/baseline.json \
  "${AUTH[@]}" || status=$(( status > $? ? status : $? ))

echo "Reports: $REPORTS"
exit "$status"
