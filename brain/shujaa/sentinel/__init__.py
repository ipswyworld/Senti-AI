"""
sentinel/ - real client for Senti Sentinel (task #69, #145 - the full,
real fraud/AML detection + alerting + playbook + simulation platform).
Closes sentinel/api/sentinel_client.py's REAL_ENDPOINTS mirror (Layer 12,
9 real endpoints cataloged but never called until this pass) into an
actual client, same conventions as workflows/, digital_workers/,
intelligence/.
"""
import os
from typing import Any, Optional

import httpx

CORE_API_URL = os.getenv("CORE_API_URL", "http://localhost:8000")


class SentinelError(Exception):
    pass


# ── DETECTIONS & ALERTS ───────────────────────────────────────────

async def run_detections(payload: dict, *, auth_token: str, timeout_secs: float = 30.0) -> dict:
    return await _call("POST", "/api/v2/sentinel/run-detections", payload, auth_token, timeout_secs)


async def create_alert(payload: dict, *, auth_token: str, timeout_secs: float = 15.0) -> dict:
    return await _call("POST", "/api/v2/sentinel/alerts", payload, auth_token, timeout_secs)


async def list_open_alerts(*, auth_token: str, timeout_secs: float = 15.0) -> list[dict]:
    return await _call("GET", "/api/v2/sentinel/alerts", None, auth_token, timeout_secs)


async def update_alert(alert_id: str, payload: dict, *, auth_token: str, timeout_secs: float = 15.0) -> dict:
    return await _call("PATCH", f"/api/v2/sentinel/alerts/{alert_id}", payload, auth_token, timeout_secs)


# ── PLAYBOOKS ──────────────────────────────────────────────────────

async def start_playbook_run(payload: dict, *, auth_token: str, timeout_secs: float = 15.0) -> dict:
    return await _call("POST", "/api/v2/sentinel/playbooks/start", payload, auth_token, timeout_secs)


async def advance_playbook_step(
    run_id: str, payload: dict, *, auth_token: str, timeout_secs: float = 15.0,
) -> dict:
    return await _call(
        "POST", f"/api/v2/sentinel/playbooks/runs/{run_id}/advance", payload, auth_token, timeout_secs,
    )


# ── SIMULATION LAB ─────────────────────────────────────────────────

async def run_simulation(payload: dict, *, auth_token: str, timeout_secs: float = 30.0) -> dict:
    return await _call("POST", "/api/v2/sentinel/simulation/run", payload, auth_token, timeout_secs)


async def list_simulation_runs(*, auth_token: str, timeout_secs: float = 15.0) -> list[dict]:
    return await _call("GET", "/api/v2/sentinel/simulation/runs", None, auth_token, timeout_secs)


async def cleanup_simulation_data(*, auth_token: str, timeout_secs: float = 15.0) -> dict:
    return await _call("POST", "/api/v2/sentinel/simulation/cleanup", None, auth_token, timeout_secs)


async def _call(method: str, path: str, payload: Optional[dict], auth_token: str, timeout_secs: float) -> Any:
    url = f"{CORE_API_URL.rstrip('/')}{path}"
    headers = {"Authorization": f"Bearer {auth_token}"}
    try:
        async with httpx.AsyncClient(timeout=timeout_secs) as client:
            if method == "GET":
                r = await client.get(url, headers=headers)
            elif method == "PATCH":
                r = await client.patch(url, json=payload or {}, headers=headers)
            else:
                r = await client.post(url, json=payload or {}, headers=headers)
            r.raise_for_status()
            return r.json()
    except httpx.TimeoutException as e:
        raise SentinelError(f"core/api {method} {path} timed out after {timeout_secs}s") from e
    except httpx.HTTPStatusError as e:
        raise SentinelError(f"core/api {method} {path} returned {e.response.status_code}: {e.response.text[:200]}") from e
    except httpx.HTTPError as e:
        raise SentinelError(f"core/api {method} {path} connection error: {e}") from e
