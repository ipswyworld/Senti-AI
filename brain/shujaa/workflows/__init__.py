"""
workflows/ - real client for the Workflow Engine + Review Queue, closing
the loop on workflows/CHARTER.md's real backends (Layer 12 root-level
reference files, cataloged but never called until this pass):

  - workflows/automation/automation_client.py's "builder" endpoint ->
    core/api/src/workflows.rs (POST /api/v2/workflows, GET
    /api/v2/workflows/:id, POST /api/v2/workflows/:id/advance) - the
    real StateMachineDefinition-backed engine. triggers/conditions/
    actions (core/src/event_processor, core/src/command_processor) are
    internal Rust library modules with no HTTP surface of their own -
    honestly not wired here, there is no endpoint to call.
  - workflows/approvals/approvals_client.py -> core/api/src/enterprise/
    review_queue.rs (GET /api/v2/admin/review, POST
    /api/v2/admin/review/:id/claim, POST /api/v2/admin/review/:id/resolve,
    POST /api/v2/admin/feedback).

Same conventions as planning/, world_model/, memory_bridge/: every
function takes auth_token (core/api's routes are Claims-gated), no logic
is reimplemented here, Rust stays the source of truth.
"""
import os
from typing import Any, Optional

import httpx

CORE_API_URL = os.getenv("CORE_API_URL", "http://localhost:8000")


class WorkflowsError(Exception):
    pass


# ── WORKFLOW ENGINE (core/api/src/workflows.rs) ──────────────────

async def start_workflow(definition: dict, *, auth_token: str, timeout_secs: float = 15.0) -> dict:
    """definition is a StateMachineDefinition-shaped payload - not
    re-typed into a dataclass here since its real shape wasn't
    independently confirmed field-by-field against workflows.rs the way
    e.g. world_model's Entity was, and passing it through raw is more
    honest than guessing at a schema (same rule world_model's
    get_neighbors uses)."""
    return await _call("POST", "/api/v2/workflows", definition, auth_token, timeout_secs)


async def get_workflow(workflow_id: str, *, auth_token: str, timeout_secs: float = 15.0) -> dict:
    return await _call("GET", f"/api/v2/workflows/{workflow_id}", None, auth_token, timeout_secs)


async def advance_workflow(workflow_id: str, *, auth_token: str, timeout_secs: float = 15.0) -> dict:
    return await _call("POST", f"/api/v2/workflows/{workflow_id}/advance", None, auth_token, timeout_secs)


# ── REVIEW QUEUE / APPROVALS (core/api/src/enterprise/review_queue.rs) ──

async def list_review_queue(*, auth_token: str, timeout_secs: float = 15.0) -> list[dict]:
    return await _call("GET", "/api/v2/admin/review", None, auth_token, timeout_secs)


async def claim_review(review_id: str, *, auth_token: str, timeout_secs: float = 15.0) -> dict:
    return await _call("POST", f"/api/v2/admin/review/{review_id}/claim", None, auth_token, timeout_secs)


async def resolve_review(
    review_id: str, resolution: dict, *, auth_token: str, timeout_secs: float = 15.0,
) -> dict:
    return await _call("POST", f"/api/v2/admin/review/{review_id}/resolve", resolution, auth_token, timeout_secs)


async def submit_feedback(feedback: dict, *, auth_token: str, timeout_secs: float = 15.0) -> dict:
    return await _call("POST", "/api/v2/admin/feedback", feedback, auth_token, timeout_secs)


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
        raise WorkflowsError(f"core/api {method} {path} timed out after {timeout_secs}s") from e
    except httpx.HTTPStatusError as e:
        raise WorkflowsError(f"core/api {method} {path} returned {e.response.status_code}: {e.response.text[:200]}") from e
    except httpx.HTTPError as e:
        raise WorkflowsError(f"core/api {method} {path} connection error: {e}") from e
