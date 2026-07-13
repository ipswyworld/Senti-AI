"""
intelligence/ - real client for the three genuinely-distinct real
backends the root-level intelligence/ reference files (Layer 12)
catalog but never called until this pass:

  - digital_twin / forecasting / simulation (three root-level reference
    files, ONE real backend - confirmed directly, not three separate
    systems): senti_core::digital_twin, POST /api/v2/digital-twin/project.
  - decision_support: core/src/decision_engine (task #55), exposed at
    POST /api/v2/decisions/rank.
  - explainability: core/src/brain/explainability.rs (task #52), exposed
    at POST /api/v2/trust/assess.

NOT wired here (real, honest reasons, not oversights):
  - knowledge_graph/: redirects to world_model/graph/graph_client.py's
    endpoints - already a real, live client (brain/shujaa/world_model/),
    wiring a second one here would duplicate it.
  - optimization/: redirects to planning/optimization/
    optimization_reference.py - no independent endpoint of its own.
  - evaluation/: real backend is ai_lab/evaluations/, a different
    subsystem entirely, not a core/api HTTP route - out of scope for an
    httpx client.
  - routing/: root-level routing_status.py's own finding - 0% built,
    all 21 subfolders genuinely empty. Nothing exists to call.
"""
import os
from typing import Any, Optional

import httpx

CORE_API_URL = os.getenv("CORE_API_URL", "http://localhost:8000")


class IntelligenceError(Exception):
    pass


async def project_digital_twin(
    scenario_payload: dict, *, auth_token: str, timeout_secs: float = 20.0,
) -> dict:
    """Backs digital_twin/, forecasting/, and simulation/'s root-level
    reference files - all three point at this one real endpoint, not
    three real systems. scenario_payload is a FinancialState/
    ScenarioLever-shaped payload, passed through unmodified (see
    workflows/'s start_workflow docstring for why - not independently
    schema-verified field-by-field here)."""
    return await _call("POST", "/api/v2/digital-twin/project", scenario_payload, auth_token, timeout_secs)


async def rank_decisions(
    candidates_payload: dict, *, auth_token: str, timeout_secs: float = 15.0,
) -> dict:
    """Backs decision_support/ - core/src/decision_engine::rank_candidates
    via POST /api/v2/decisions/rank."""
    return await _call("POST", "/api/v2/decisions/rank", candidates_payload, auth_token, timeout_secs)


async def assess_trust(
    assessment_payload: dict, *, auth_token: str, timeout_secs: float = 15.0,
) -> dict:
    """Backs explainability/ - core/src/brain/explainability.rs via
    POST /api/v2/trust/assess."""
    return await _call("POST", "/api/v2/trust/assess", assessment_payload, auth_token, timeout_secs)


async def _call(method: str, path: str, payload: Optional[dict], auth_token: str, timeout_secs: float) -> Any:
    url = f"{CORE_API_URL.rstrip('/')}{path}"
    headers = {"Authorization": f"Bearer {auth_token}"}
    try:
        async with httpx.AsyncClient(timeout=timeout_secs) as client:
            if method == "GET":
                r = await client.get(url, headers=headers)
            else:
                r = await client.post(url, json=payload or {}, headers=headers)
            r.raise_for_status()
            return r.json()
    except httpx.TimeoutException as e:
        raise IntelligenceError(f"core/api {method} {path} timed out after {timeout_secs}s") from e
    except httpx.HTTPStatusError as e:
        raise IntelligenceError(f"core/api {method} {path} returned {e.response.status_code}: {e.response.text[:200]}") from e
    except httpx.HTTPError as e:
        raise IntelligenceError(f"core/api {method} {path} connection error: {e}") from e
