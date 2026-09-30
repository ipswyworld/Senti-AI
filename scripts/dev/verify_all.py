#!/usr/bin/env python3
"""Re-verify everything that can be verified WITHOUT a database, in one command.

  python scripts/dev/verify_all.py              fast checks + the Python test suite
  python scripts/dev/verify_all.py --rust       also cargo test for the fee engine and the agent registry
  python scripts/dev/verify_all.py --network    also the dependency-advisory gate (needs internet)
  python scripts/dev/verify_all.py --rust --network

Prints a PASS/FAIL table and exits 1 if anything failed, so it is usable in CI or before a push.

What it does NOT cover, and why: the `backend` crate (core/api) cannot be compiled or tested here
because sqlx checks its queries against a live Postgres at compile time. Everything under it is verified
indirectly: pure logic lives in separate crates/files that are tested on their own (agent tier rule,
staff-route matcher), and CI's `cargo test`/`cargo clippy --workspace` covers the rest with a database.
"""
import argparse
import subprocess
import sys
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
PY = sys.executable


def run(name, cmd, timeout=1800):
    start = time.time()
    try:
        r = subprocess.run(cmd, cwd=ROOT, capture_output=True, text=True, timeout=timeout)
        ok, tail = r.returncode == 0, (r.stdout + r.stderr).strip().splitlines()[-1:] or [""]
    except subprocess.TimeoutExpired:
        ok, tail = False, [f"timed out after {timeout}s"]
    except FileNotFoundError as e:
        ok, tail = False, [f"tool not found: {e.filename}"]
    return name, ok, time.time() - start, tail[0][:110]


def workflows_parse():
    import yaml
    for f in sorted((ROOT / ".github" / "workflows").glob("*.yml")):
        text = f.read_text(encoding="utf-8")
        if not text.strip():
            raise SystemExit(f"{f.name} is empty (an empty workflow file implies CI that does not exist)")
        yaml.safe_load(text)


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--rust", action="store_true")
    ap.add_argument("--network", action="store_true")
    args = ap.parse_args()

    steps = [
        ("mock-data guard", [PY, "scripts/ci/no_mock_data.py"]),
        ("agent tier check (404 agents)", [PY, "scripts/ci/check_agent_tiers.py"]),
        ("staff-route check", [PY, "scripts/ci/check_staff_routes.py"]),
        ("route-auth ratchet (A-08/A-49/A-53)", [PY, "scripts/ci/check_route_auth.py"]),
        ("tool-backend ratchet (A-47)", [PY, "scripts/ci/check_tool_backends.py"]),
        ("fee-image imports vs requirements-fee.txt", [PY, "scripts/ci/check_fee_image_imports.py"]),
        ("NSSF/SHIF/levy cross-engine drift", [PY, "tests/regression/nssf_cross_engine_check.py"]),
        ("PAYE/VAT/TOT cross-engine drift", [PY, "tests/regression/kra_cross_engine_check.py"]),
        ("workflows parse, none empty", [PY, "-c", "import sys; sys.path.insert(0, 'scripts/dev'); import verify_all; verify_all.workflows_parse()"]),
        ("ruff: syntax, undefined names, redefinitions", ["ruff", "check", "--select", "E9,F821,F811,F823", "models/senti_ml/tools", "models/senti_ml/reasoning_engine", "scripts", "tests"]),
        ("python suite (models/senti_ml/tests)", [PY, "-m", "pytest", "models/senti_ml/tests", "-q", "--no-header", "-p", "no:cacheprovider", "-W", "ignore"]),
    ]
    if args.rust:
        steps += [
            ("cargo test -p senti-agent-registry", ["cargo", "test", "-p", "senti-agent-registry"]),
            ("cargo test -p fee", ["cargo", "test", "-p", "fee"]),
        ]
    if args.network:
        steps.append(("dependency-advisory gate", [PY, "scripts/security/ssdf/dependency_scan.py"]))

    results = []
    for name, cmd in steps:
        print(f"... {name}", flush=True)
        results.append(run(name, cmd))

    print("\n" + "-" * 100)
    for name, ok, secs, tail in results:
        print(f"{'PASS' if ok else 'FAIL'}  {name:48} {secs:6.1f}s  {tail}")
    failed = [r for r in results if not r[1]]
    print("-" * 100)
    print(f"{len(results) - len(failed)}/{len(results)} passed" + ("" if not failed else f"; FAILED: {', '.join(r[0] for r in failed)}"))
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
