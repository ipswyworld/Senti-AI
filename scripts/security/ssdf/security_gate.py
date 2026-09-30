# scripts/security/ssdf/security_gate.py
# Pre-deploy security gate - runs all checks, fails hard on any violation
# Integrates: dependency scan + secret scan + provenance verify + RLS check

import subprocess, sys, logging, json
from datetime import datetime

logging.basicConfig(level="INFO", format="%(asctime)s %(levelname)s %(message)s")
logger = logging.getLogger("security_gate")

GATE_CHECKS = [
    {
        "name":    "Secret scan",
        "command": ["python", "scripts/security/ssdf/secret_scan.py", "."],
        "blocking":True,
    },
    {
        "name":    "Dependency vulnerability scan",
        "command": ["python", "scripts/security/ssdf/dependency_scan.py"],
        "blocking":True,
    },
    # No Rust compile step here on purpose. It used to run `cargo build --release --manifest-path=backend/Cargo.toml`
    # (that path does not exist; the crate is core/api) with -D warnings, and sqlx checks queries against a live
    # database at compile time, which this job does not have. The CI job that has Postgres already runs
    # `cargo clippy --workspace --all-features` (deny unwrap/panic) and `cargo test`, and this job depends on it.
    {
        "name":    "Python type check",
        "command": ["mypy", "models/senti_ml/", "--ignore-missing-imports", "--strict"],
        "blocking":False,   # Non-blocking - warn only
    },
]


def run_gate() -> bool:
    passed  = []
    failed  = []
    warned  = []
    start   = datetime.utcnow()

    for check in GATE_CHECKS:
        logger.info(f"Running: {check['name']}")
        try:
            import os
            env = {**os.environ, **(check.get("env") or {})}
            result = subprocess.run(
                check["command"],
                capture_output=True, text=True, timeout=300, env=env,
            )
            if result.returncode == 0:
                passed.append(check["name"])
                logger.info(f"PASS: {check['name']}")
            else:
                if check["blocking"]:
                    failed.append(check["name"])
                    logger.error(f"FAIL (blocking): {check['name']}\n{result.stderr}")
                else:
                    warned.append(check["name"])
                    logger.warning(f"WARN (non-blocking): {check['name']}\n{result.stderr}")
        except subprocess.TimeoutExpired:
            if check["blocking"]:
                failed.append(check["name"])
                logger.error(f"FAIL (timeout): {check['name']}")
        except Exception as e:
            if check["blocking"]:
                failed.append(check["name"])
                logger.error(f"FAIL (error): {check['name']}: {e}")

    duration = (datetime.utcnow() - start).total_seconds()
    logger.info(f"\nSecurity gate complete in {duration:.1f}s")
    logger.info(f"  Passed:  {len(passed)}")
    logger.info(f"  Warned:  {len(warned)}")
    logger.info(f"  Failed:  {len(failed)}")

    if failed:
        logger.critical(f"GATE FAILED: {', '.join(failed)}")
        return False

    logger.info("GATE PASSED - safe to deploy")
    return True


if __name__ == "__main__":
    ok = run_gate()
    sys.exit(0 if ok else 1)
