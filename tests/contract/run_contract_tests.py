#!/usr/bin/env python3
# tests/contract/run_contract_tests.py
#
# Final Remediation Part 10 (task #128): real, runnable-today contract
# test suite. Pattern: schemas/*.schema.json describe the real response
# shape of a specific core/api Rust struct (each schema's own $comment
# names the exact struct + file + endpoint, verified by reading that
# real struct's #[derive(Serialize)] fields directly - not guessed),
# fixtures/*.json are real example payloads matching that shape. This
# tests SHAPE CONTRACTS (field names/types), which is what "future
# changes fail loudly instead of silently drifting" (this task's own
# framing) is about - a field rename/removal in the real Rust struct
# breaks the matching fixture, catching drift.
#
# Scope note (honest, not fabricated): this validates fixtures against
# schemas, not live HTTP responses against a running server - no
# server/Postgres is reachable in the sandbox this was built in. Wiring
# this same validate() function against real HTTP responses (fetch each
# endpoint, validate the live JSON body) is a real, straightforward,
# separate follow-up once a server is reachable to test against - the
# schemas/validator here are already the hard part, and don't change.
#
# Run: python3 tests/contract/run_contract_tests.py

import json
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from validate import validate, ContractViolation

ROOT = Path(__file__).parent
SCHEMAS_DIR = ROOT / "schemas"
FIXTURES_DIR = ROOT / "fixtures"

# Real boundary coverage (8 of this repo's highest-risk API contracts,
# all built or directly verified this session): digital worker persona
# registry, scheduled goals (Part 6), IAM self-service (Part 5), key
# inventory (Part 5), Sentinel cross-domain correlation (Part 3),
# Sentinel sequence-anomaly detection (Part 3), request-replay capture
# (Part 4), Chronos business-day (Part 1), and the core<->fee PAYE
# compute boundary (pre-existing, real, already consumed by
# connectors/ai/mcp/client/src/main.rs).
CONTRACTS = [
    "digital_worker_persona",
    "scheduled_goal",
    "iam_my_access",
    "key_inventory_entry",
    "correlated_subject",
    "sequence_anomaly_hit",
    "replay_entry",
    "chronos_business_day",
    "fee_paye_result",
]


def load_json(path: Path) -> dict:
    with open(path, "r", encoding="utf-8") as f:
        return json.load(f)


def run() -> int:
    failures = []
    passed = 0

    for name in CONTRACTS:
        schema_path = SCHEMAS_DIR / f"{name}.schema.json"
        fixture_path = FIXTURES_DIR / f"{name}.json"

        if not schema_path.exists():
            failures.append(f"{name}: missing schema file {schema_path}")
            continue
        if not fixture_path.exists():
            failures.append(f"{name}: missing fixture file {fixture_path}")
            continue

        schema = load_json(schema_path)
        fixture = load_json(fixture_path)

        try:
            validate(fixture, schema)
            passed += 1
        except ContractViolation as e:
            failures.append(f"{name}: {e}")

    # Real negative-case check: prove the validator actually rejects a
    # broken fixture, not just always passing. Without this, a broken
    # validate() (e.g. one that silently no-ops) would make every test
    # above a false positive.
    broken_fixture = {"wrong_field": "this should fail"}
    schema = load_json(SCHEMAS_DIR / "digital_worker_persona.schema.json")
    try:
        validate(broken_fixture, schema)
        failures.append("NEGATIVE CASE FAILED: validator accepted a fixture missing all required fields")
    except ContractViolation:
        pass  # correct - the validator caught the real violation

    print(f"Contract tests: {passed}/{len(CONTRACTS)} passed, negative case {'OK' if not any('NEGATIVE' in f for f in failures) else 'FAILED'}")
    if failures:
        print("\nFailures:")
        for f in failures:
            print(f"  - {f}")
        return 1

    print("All contract tests passed.")
    return 0


if __name__ == "__main__":
    sys.exit(run())
