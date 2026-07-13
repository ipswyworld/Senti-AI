"""
digital_workers/ - real client for the Digital Workers persona layer
(core/api/src/digital_workers.rs, task #137, already-verified real:
persona_registry() covering personal/business/institutional tiers, each
persona composing a real allowed_tools list and real goal_templates that
dispatch through the real Planning Engine's create_goal).

Closes digital_workers/api/persona_client.py's REAL_ENDPOINTS mirror
(Layer 12, cataloged but never called) into an actual client, same
conventions as workflows/, world_model/, planning/.
"""
import os
from typing import Any, Optional

import httpx

CORE_API_URL = os.getenv("CORE_API_URL", "http://localhost:8000")


class DigitalWorkersError(Exception):
    pass


async def list_personas(*, auth_token: str, timeout_secs: float = 15.0) -> list[dict]:
    return await _call("GET", "/api/v2/digital-workers", None, auth_token, timeout_secs)


async def get_persona(persona_key: str, *, auth_token: str, timeout_secs: float = 15.0) -> dict:
    return await _call("GET", f"/api/v2/digital-workers/{persona_key}", None, auth_token, timeout_secs)


async def start_persona_goal(
    persona_key: str, goal_payload: dict, *, auth_token: str, timeout_secs: float = 15.0,
) -> dict:
    """goal_payload dispatches through the same real Planning Engine
    planning/__init__.py's create_and_track_goal calls directly - this is
    the pre-authored, per-persona path (a persona's goal_templates ARE
    the caller-specification create_goal expects), not a second planning
    engine."""
    return await _call(
        "POST", f"/api/v2/digital-workers/{persona_key}/goals",
        goal_payload, auth_token, timeout_secs,
    )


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
        raise DigitalWorkersError(f"core/api {method} {path} timed out after {timeout_secs}s") from e
    except httpx.HTTPStatusError as e:
        raise DigitalWorkersError(f"core/api {method} {path} returned {e.response.status_code}: {e.response.text[:200]}") from e
    except httpx.HTTPError as e:
        raise DigitalWorkersError(f"core/api {method} {path} connection error: {e}") from e
