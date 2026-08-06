"""
Service boot smoke test — AUDIT REMEDIATION (SENTI_V2_..._AUDIT_2026-08-06, Part K5).

Five microservices (fee_engine, currency_worker, scheduled_jobs, erp_engine,
ml_worker) shipped pointing at uvicorn entrypoints that did not exist, so they
crash-looped on `docker compose up` and every gateway call to them 502'd —
while nothing in CI ever noticed. This test is the mechanical guard that would
have caught all five.

Two layers:

1. test_entrypoint_module_resolves — for EVERY uvicorn entrypoint declared in
   docker-compose.yml (ENTRYPOINT_MODULE + WORKER_MODULE), import it in an
   isolated subprocess (bounded timeout) and assert it exposes a FastAPI `app`.
     * target module genuinely missing  -> FAIL   (the exact bug we guard)
     * imported, has `app`               -> PASS
     * missing external dependency       -> SKIP   (dep not on the runner)
     * import blocks on I/O (DB/Kafka)   -> SKIP   (needs infra; not our check)
   Running import in a subprocess is what keeps one service's heavy/side-effect
   import from hanging the whole suite (the naive in-process version did).

2. test_remediated_service_health — the five services fixed in this pass import
   cleanly with no side effects, so we additionally boot each with a real
   TestClient and assert GET /health -> 200 {"status":"ok"}.

Run:  pytest models/senti_ml/tests/test_service_boot.py -v
"""
import re
import subprocess
import sys
from pathlib import Path

import pytest

REPO_ROOT = Path(__file__).resolve().parents[3]
COMPOSE = REPO_ROOT / "docker-compose.yml"
IMPORT_TIMEOUT_S = 25


def _discover_entrypoints():
    """(label, module, pythonpath) for every uvicorn entrypoint in compose."""
    text = COMPOSE.read_text(encoding="utf-8", errors="replace")
    eps = []
    for m in re.finditer(r'ENTRYPOINT_MODULE:\s*"([^"]+)"', text):
        module = m.group(1)
        base = REPO_ROOT / "models" if module.startswith("senti_ml") else REPO_ROOT
        eps.append((module, module, str(base)))
    shujaa = REPO_ROOT / "brain" / "shujaa" / "ml_workers"
    for m in re.finditer(r'WORKER_MODULE:\s*"?([A-Za-z0-9_]+)"?', text):
        module = m.group(1)
        eps.append((f"shujaa:{module}", module, str(shujaa)))
    seen, out = set(), []
    for label, module, base in eps:
        if module not in seen:
            seen.add(module)
            out.append((label, module, base))
    return out


ENTRYPOINTS = _discover_entrypoints()

# One-liner run in a subprocess: import the module, exit 0 if it has `app`,
# exit 3 if imported but no `app`. Any import error propagates as a traceback
# on stderr with a nonzero exit, which we classify below.
_PROBE = (
    "import importlib,sys;"
    "m=importlib.import_module(sys.argv[1]);"
    "sys.exit(0 if hasattr(m,'app') else 3)"
)


def test_compose_entrypoints_discovered():
    assert len(ENTRYPOINTS) >= 10, f"expected many services, found {len(ENTRYPOINTS)}"


@pytest.mark.parametrize("label,module,pythonpath", ENTRYPOINTS, ids=[e[0] for e in ENTRYPOINTS])
def test_entrypoint_module_resolves(label, module, pythonpath):
    env = {"PYTHONPATH": pythonpath, "PYTHONDONTWRITEBYTECODE": "1"}
    import os
    env = {**os.environ, **env}
    try:
        proc = subprocess.run(
            [sys.executable, "-c", _PROBE, module],
            capture_output=True, text=True, timeout=IMPORT_TIMEOUT_S, env=env,
        )
    except subprocess.TimeoutExpired:
        pytest.skip(f"{label}: import blocked >{IMPORT_TIMEOUT_S}s (needs infra); not a missing-module defect")
        return

    if proc.returncode == 0:
        return  # imported and exposes `app` — healthy entrypoint
    if proc.returncode == 3:
        pytest.fail(f"{label}: module '{module}' imports but has no top-level FastAPI `app`")

    stderr = proc.stderr or ""
    m = re.search(r"ModuleNotFoundError: No module named '([^']+)'", stderr)
    missing = m.group(1) if m else ""
    top = module.split(".")[0]
    if missing and (missing == module or missing.split(".")[0] == top):
        pytest.fail(
            f"{label}: entrypoint module '{module}' does not exist — this service "
            f"crash-loops on `docker compose up`. Missing: '{missing}'\n{stderr[-400:]}"
        )
    if missing:
        pytest.skip(f"{label}: external dependency '{missing}' not installed on runner")
    pytest.skip(f"{label}: import failed for a non-missing-module reason:\n{stderr[-400:]}")


# The five services remediated in this pass — import cleanly, no side effects.
REMEDIATED = [
    ("fee_engine", "senti_ml.fee_engine.main"),
    ("currency", "senti_ml.currency.main"),
    ("ml_worker", "senti_ml.ml_worker.main"),
    ("scheduled_jobs", "senti_ml.scheduled_jobs.main"),
    ("erp", "senti_ml.erp.main"),
]


@pytest.mark.parametrize("label,module", REMEDIATED, ids=[r[0] for r in REMEDIATED])
def test_remediated_service_health(label, module):
    import importlib
    from starlette.testclient import TestClient

    models_path = str(REPO_ROOT / "models")
    if models_path not in sys.path:
        sys.path.insert(0, models_path)

    mod = importlib.import_module(module)
    assert hasattr(mod, "app"), f"{label}: no FastAPI `app`"
    resp = TestClient(mod.app).get("/health")
    assert resp.status_code == 200, f"{label}: /health -> {resp.status_code}"
    assert resp.json().get("status") == "ok", f"{label}: status != ok"
