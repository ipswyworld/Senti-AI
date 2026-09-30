# scripts/security/ssdf/dependency_scan.py
# SSDF PW.4 - Reusable trusted components, known-vulnerability scanning
#
# Rewritten for audit findings P0-7 / A-05 (MASTER_WORK_QUEUE.md). The previous version scanned
# paths that do not exist (backend/Cargo.toml, senti_ml/requirements.txt, frontend/package.json,
# validation-service/pom.xml) and treated a scan that errored as a pass, so it could never fail.
#
# This gate:
#   1. scans the files that really exist (root Cargo.lock, the pinned requirements files, the npm workspace lock),
#   2. FAILS if a scan cannot run or its output cannot be read (no silent passes),
#   3. FAILS on any advisory that is not in advisory_baseline.json (a new vulnerability),
#   4. FAILS on a baseline entry whose `expires` date has passed while it is still present (time-boxed),
#   5. WARNS about baseline entries that no longer appear (remove them).
#
# The baseline is a documented allowlist of known-open advisories, each with a tracking id and an
# expiry date. It is not a place to hide things: adding an entry needs a reason and a date.
#
# Usage:
#   python scripts/security/ssdf/dependency_scan.py                  # gate (exit 1 on failure)
#   python scripts/security/ssdf/dependency_scan.py --write-baseline # regenerate baseline from current findings
#
# Requires on PATH: cargo-audit, pip-audit, npm.

import argparse
import json
import logging
import re
import shutil
import subprocess
import sys
import tempfile
from datetime import date, datetime, timedelta
from pathlib import Path

logging.basicConfig(level="INFO", format="%(levelname)s %(message)s")
log = logging.getLogger("dependency_scan")

ROOT = Path(__file__).resolve().parents[3]
BASELINE_PATH = Path(__file__).with_name("advisory_baseline.json")

# Only fully pinned (==) files can be audited without resolving the whole tree. Ranges are skipped with a warning.
PYTHON_REQUIREMENTS = [
    "models/senti_ml/requirements.txt",
    "models/senti_ml/requirements-fee.txt",
    "knowledge/ingestion/data_pipeline/requirements.txt",
    "models/senti_ml/training/requirements_training.txt",
]
NODE_GATED_SEVERITIES = {"high", "critical"}   # moderate/low are reported, not gated
BASELINE_DEFAULT_EXPIRY_DAYS = 90


class ScanError(Exception):
    """A scan could not run or its output could not be parsed. Always fails the gate."""


def _run(cmd, cwd=ROOT):
    exe = shutil.which(cmd[0])
    if exe is None:
        raise ScanError(f"'{cmd[0]}' is not installed / not on PATH")
    return subprocess.run([exe] + cmd[1:], cwd=cwd, capture_output=True, text=True)


# ------------------------------------------------------------------ scanners: each returns {id: {"package","scope","severity"}}
def scan_rust() -> dict:
    r = _run(["cargo", "audit", "--json"])
    try:
        data = json.loads(r.stdout)
        vulns = data["vulnerabilities"]["list"]
    except Exception as e:                                   # cargo-audit exits non-zero when it finds vulns; bad JSON is the real failure
        raise ScanError(f"cargo audit produced unreadable output ({e}): {r.stderr.strip()[:300]}") from e
    return {
        v["advisory"]["id"]: {"package": f"{v['package']['name']} {v['package']['version']}", "scope": "rust", "severity": "unknown"}
        for v in vulns
    }


def _is_fully_pinned(path: Path) -> bool:
    for line in path.read_text(encoding="utf-8").splitlines():
        line = line.split("#")[0].strip()
        if line and "==" not in line:
            return False
    return True


def scan_python() -> dict:
    found = {}
    for rel in PYTHON_REQUIREMENTS:
        path = ROOT / rel
        if not path.exists():
            raise ScanError(f"{rel} does not exist; update PYTHON_REQUIREMENTS")
        if not _is_fully_pinned(path):
            log.warning("SKIPPED %s: not fully pinned (==), cannot be audited without resolving the tree", rel)
            continue
        with tempfile.NamedTemporaryFile(suffix=".json", delete=False) as tmp:
            out = Path(tmp.name)
        r = _run(["pip-audit", "-r", rel, "--no-deps", "--disable-pip", "-f", "json", "-o", str(out)])
        try:
            data = json.loads(out.read_text(encoding="utf-8"))
        except Exception as e:
            raise ScanError(f"pip-audit on {rel} produced unreadable output ({e}): {r.stderr.strip()[-300:]}") from e
        finally:
            out.unlink(missing_ok=True)
        for dep in data.get("dependencies", []):
            for v in dep.get("vulns", []):
                found[v["id"]] = {"package": f"{dep['name']} {dep['version']}", "scope": "python", "severity": "unknown"}
    return found


def scan_node() -> dict:
    r = _run(["npm", "audit", "--json"])
    try:
        data = json.loads(r.stdout)
        vulns = data["vulnerabilities"]
    except Exception as e:
        raise ScanError(f"npm audit produced unreadable output ({e}): {r.stderr.strip()[:300]}") from e
    found = {}
    for name, entry in vulns.items():
        for via in entry.get("via", []):
            if not isinstance(via, dict):                    # a string just names another vulnerable package
                continue
            sev = via.get("severity", "unknown")
            m = re.search(r"(GHSA-[\w-]+)", via.get("url", ""))
            adv_id = m.group(1) if m else f"npm:{via.get('source')}"
            found[adv_id] = {"package": via.get("name", name), "scope": "node", "severity": sev}
    return found


# ------------------------------------------------------------------ baseline
def load_baseline() -> dict:
    if not BASELINE_PATH.exists():
        return {}
    return {e["id"]: e for e in json.loads(BASELINE_PATH.read_text(encoding="utf-8"))["known_open"]}


def gated(finding: dict) -> bool:
    return finding["scope"] != "node" or finding["severity"] in NODE_GATED_SEVERITIES


def write_baseline(findings: dict):
    old = load_baseline()
    expiry = (date.today() + timedelta(days=BASELINE_DEFAULT_EXPIRY_DAYS)).isoformat()
    entries = []
    for adv_id, f in sorted(findings.items()):
        if not gated(f):
            continue
        prev = old.get(adv_id, {})
        entries.append({
            "id": adv_id, "scope": f["scope"], "package": f["package"],
            "tracked": prev.get("tracked", "TODO: set a MASTER_WORK_QUEUE.md id"),
            "reason": prev.get("reason", "TODO: why this cannot be fixed yet"),
            "expires": prev.get("expires", expiry),
        })
    BASELINE_PATH.write_text(json.dumps({"_note": "Known-open advisories. Each needs a tracking id, a reason and an expiry; the gate fails after the expiry. Do not add entries to silence a new finding without fixing or tracking it.",
                                         "known_open": entries}, indent=2) + "\n", encoding="utf-8")
    log.info("wrote %d entries to %s", len(entries), BASELINE_PATH.name)


# ------------------------------------------------------------------ gate
def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--write-baseline", action="store_true")
    args = ap.parse_args()

    findings = {}
    try:
        for name, fn in (("rust", scan_rust), ("python", scan_python), ("node", scan_node)):
            got = fn()
            log.info("%-6s %d advisories found (%d gated)", name, len(got), sum(1 for f in got.values() if gated(f)))
            findings.update(got)
    except ScanError as e:
        log.error("SCAN FAILED: %s", e)
        return 1

    if args.write_baseline:
        write_baseline(findings)
        return 0

    baseline = load_baseline()
    today = date.today()
    failures = []

    for adv_id, f in sorted(findings.items()):
        if not gated(f):
            continue
        entry = baseline.get(adv_id)
        if entry is None:
            failures.append(f"NEW  {adv_id} ({f['scope']}: {f['package']}) is not in the baseline; fix it or track it")
        elif datetime.strptime(entry["expires"], "%Y-%m-%d").date() < today:
            failures.append(f"EXPIRED  {adv_id} ({f['package']}) baseline expired {entry['expires']} (tracked: {entry['tracked']}); fix it or renew with a reason")

    for adv_id in sorted(set(baseline) - set(findings)):
        log.warning("STALE baseline entry %s no longer reported; remove it from advisory_baseline.json", adv_id)

    if failures:
        for line in failures:
            log.error(line)
        log.error("dependency gate FAILED (%d problems)", len(failures))
        return 1
    log.info("dependency gate passed: %d gated advisories, all known and unexpired", sum(1 for f in findings.values() if gated(f)))
    return 0


if __name__ == "__main__":
    sys.exit(main())
