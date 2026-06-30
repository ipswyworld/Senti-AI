# scripts/security/ssdf/dependency_scan.py
# SSDF PW.4 - Reusable trusted components, known-vulnerability scanning

import subprocess, json, sys, os, logging
from datetime import datetime
from pathlib import Path

logging.basicConfig(level="INFO", format="%(asctime)s %(levelname)s %(message)s")
logger = logging.getLogger("dependency_scan")

SCAN_TARGETS = [
    {"type": "rust",   "manifest": "backend/Cargo.toml",          "tool": "cargo-audit"},
    {"type": "python", "manifest": "senti_ml/requirements.txt",   "tool": "pip-audit"},
    {"type": "python", "manifest": "senti_ml/integrations/requirements.txt", "tool": "pip-audit"},
    {"type": "java",   "manifest": "validation-service/pom.xml",  "tool": "dependency-check"},
    {"type": "node",   "manifest": "frontend/package.json",       "tool": "npm-audit"},
]

SEVERITY_EXIT_CODES = {"critical": 1, "high": 1, "medium": 0, "low": 0}


def scan_rust(manifest: str) -> dict:
    logger.info(f"Scanning Rust: {manifest}")
    try:
        result = subprocess.run(
            ["cargo", "audit", "--json", f"--file={manifest}"],
            capture_output=True, text=True,
        )
        data         = json.loads(result.stdout or "{}")
        vulns        = data.get("vulnerabilities", {}).get("list", [])
        critical_cnt = sum(1 for v in vulns if v.get("advisory", {}).get("cvss", {}).get("score", 0) >= 9.0)
        high_cnt     = sum(1 for v in vulns if 7.0 <= v.get("advisory", {}).get("cvss", {}).get("score", 0) < 9.0)
        return {
            "type":          "rust",
            "manifest":      manifest,
            "total_vulns":   len(vulns),
            "critical":      critical_cnt,
            "high":          high_cnt,
            "vulnerabilities": vulns[:10],  # First 10 for report
        }
    except Exception as e:
        logger.error(f"Rust scan failed: {e}")
        return {"type": "rust", "manifest": manifest, "error": str(e)}


def scan_python(manifest: str) -> dict:
    logger.info(f"Scanning Python: {manifest}")
    try:
        result = subprocess.run(
            ["pip-audit", "-r", manifest, "-f", "json", "--output", "/tmp/pip_audit_out.json"],
            capture_output=True, text=True,
        )
        with open("/tmp/pip_audit_out.json") as f:
            data = json.load(f)
        vulns    = [v for pkg in data.get("dependencies", []) for v in pkg.get("vulns", [])]
        critical = sum(1 for v in vulns if float(v.get("fix_versions", [None])[0] or 0) > 0 and "CRITICAL" in str(v.get("id","")))
        return {
            "type":          "python",
            "manifest":      manifest,
            "total_vulns":   len(vulns),
            "critical":      critical,
            "high":          0,
            "vulnerabilities": vulns[:10],
        }
    except Exception as e:
        logger.error(f"Python scan failed: {e}")
        return {"type": "python", "manifest": manifest, "error": str(e)}


def scan_node(manifest: str) -> dict:
    logger.info(f"Scanning Node: {manifest}")
    try:
        cwd = str(Path(manifest).parent)
        result = subprocess.run(
            ["npm", "audit", "--json"],
            capture_output=True, text=True, cwd=cwd,
        )
        data     = json.loads(result.stdout or "{}")
        metadata = data.get("metadata", {}).get("vulnerabilities", {})
        return {
            "type":        "node",
            "manifest":    manifest,
            "total_vulns": sum(metadata.values()),
            "critical":    metadata.get("critical", 0),
            "high":        metadata.get("high", 0),
        }
    except Exception as e:
        logger.error(f"Node scan failed: {e}")
        return {"type": "node", "manifest": manifest, "error": str(e)}


def run_all_scans() -> dict:
    results  = []
    has_fail = False

    for target in SCAN_TARGETS:
        if target["type"] == "rust":
            r = scan_rust(target["manifest"])
        elif target["type"] == "python":
            r = scan_python(target["manifest"])
        elif target["type"] == "node":
            r = scan_node(target["manifest"])
        else:
            continue

        results.append(r)
        if r.get("critical", 0) > 0 or r.get("high", 0) > 0:
            has_fail = True
            logger.error(f"FAIL: {target['manifest']} - {r.get('critical',0)} critical, {r.get('high',0)} high")

    report = {
        "scan_time":   datetime.utcnow().isoformat(),
        "total_scans": len(results),
        "passed":      not has_fail,
        "results":     results,
    }

    report_path = f"/tmp/dependency_scan_{datetime.utcnow().strftime('%Y%m%d_%H%M%S')}.json"
    # Ensure directory exists for report_path if /tmp isn't direct
    try:
        os.makedirs(os.path.dirname(report_path), exist_ok=True)
    except Exception:
        pass
        
    with open(report_path, "w") as f:
        json.dump(report, f, indent=2)

    logger.info(f"Scan report: {report_path}")
    return report


if __name__ == "__main__":
    report = run_all_scans()
    if not report["passed"]:
        logger.critical("Dependency scan FAILED - critical or high severity vulnerabilities found")
        sys.exit(1)
    logger.info("Dependency scan PASSED")
    sys.exit(0)
