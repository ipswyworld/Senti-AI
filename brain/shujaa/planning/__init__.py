"""
planning/ - per the brain/shujaa/ architecture: "Decomposes objectives into
executable plans, selects strategies, sequences tasks, allocates tools and
agents, and tracks execution progress."

core/api/src/planning.rs already exists and is real: caller-specified goal
creation (POST /api/v2/goals), fetch (GET /api/v2/goals/:id), and
step-by-step execution (POST /api/v2/goals/:id/execute-next), backed by
real `goals`/`goal_steps` Postgres tables. Its own header comment states
the gap directly: "LLM-driven automatic decomposition is real future work,
not attempted here." That's this module's actual job - turn a natural-
language objective into the ordered-steps payload Rust's create_goal
already expects, then delegate to Rust for everything after that
(creation, persistence, execution, tracking). This does not reimplement
goal storage/execution in Python - Rust stays the source of truth for goal
state, same principle as self_model/ and policy/ in Phase 1.

Auth note, stated plainly: core/api's /api/v2/goals routes require a valid
Claims-bearing JWT (see planning.rs's `claims: Claims` extractor). This
module doesn't invent a service-to-service auth mechanism - callers pass
an auth_token they already have (e.g. the request's own bearer token,
propagated through whatever eventually calls into cognitive_core/) through
to create_goal()/get_goal()/execute_next_step() below.
"""
import os
from dataclasses import dataclass, field
from typing import Optional

import httpx

import tool_use
from reasoning import reason, ReasoningMode, ReasoningError

CORE_API_URL = os.getenv("CORE_API_URL", "http://localhost:8000")


class PlanningError(Exception):
    pass


@dataclass
class DecomposedStep:
    description: str
    tool_name:   Optional[str] = None
    tool_params: Optional[dict] = None
    # Indices (into the plan's own steps list, 0-based) this step depends
    # on. Matches planning.rs's GoalStepInput.depends_on exactly (task
    # #164: create_goal now real-validates this via
    # swarms_missions::DependencyGraph and rejects cycles before writing
    # anything). Left empty by default, which reproduces the pre-#164
    # behavior (strict sequential order) - _parse_steps below does not
    # attempt to infer dependencies from prose, that's real future work,
    # not guessed here.
    depends_on:  list[int] = field(default_factory=list)


@dataclass
class DecomposedPlan:
    objective: str
    steps:     list[DecomposedStep] = field(default_factory=list)


async def decompose_goal(objective: str, context: str = "", timeout_secs: float = 30.0) -> DecomposedPlan:
    """The actual new piece: ask the model to break a natural-language
    objective into ordered steps. Uses reasoning/'s DEDUCTIVE mode (goal
    decomposition is fundamentally "apply the rule 'break big things into
    smaller executable things' to this specific objective" - a deductive
    task, not a creative one) rather than calling rlm_worker directly, so
    this benefits from the same mode-framing reasoning/ already provides
    instead of duplicating a second prompt-construction path.

    This is a best-effort parse of prose into steps (the RLM analysis
    endpoint doesn't have a "return N ordered steps" native shape) - if
    the response can't be split into at least one real step, raises
    PlanningError rather than returning an empty/fake plan silently."""
    try:
        result = await reason(
            query=f"Break this objective into a short ordered list of concrete steps: {objective}",
            mode=ReasoningMode.DEDUCTIVE,
            domain="planning",
            context=context,
            timeout_secs=timeout_secs,
        )
    except ReasoningError as e:
        raise PlanningError(f"decomposition failed: {e}") from e

    steps = _parse_steps(result.decision_draft) or _parse_steps(result.justification)
    if not steps:
        raise PlanningError(
            f"could not extract concrete steps from the model's response for objective: {objective!r}"
        )
    return DecomposedPlan(objective=objective, steps=steps)


def _parse_steps(text: str) -> list[DecomposedStep]:
    """Splits numbered ('1.', '1)') or bulleted ('-', '*') lines into
    steps. Deliberately simple/regex-based rather than requiring the model
    to return structured JSON (RLM's schema is fixed - decision_draft/
    justification/confidence/evidence - and reasoning/ shouldn't grow a
    planning-specific response shape just for this one caller)."""
    import re
    steps = []
    for line in text.splitlines():
        line = line.strip()
        m = re.match(r"^(?:\d+[.)]|[-*])\s+(.+)$", line)
        if m:
            desc = m.group(1).strip()
            if desc:
                steps.append(DecomposedStep(description=desc))
    return steps


async def create_and_track_goal(
    plan:            DecomposedPlan,
    auth_token:      str,
    parent_goal_id:  Optional[str] = None,
    timeout_secs:    float = 15.0,
) -> dict:
    """Delegates to Rust's real POST /api/v2/goals - this module never
    writes to the goals/goal_steps tables directly. Returns whatever Rust
    returns (a GoalView-shaped dict), unmodified, so callers see exactly
    what core/api considers the goal's real state."""
    payload = {
        "description": plan.objective,
        "steps": [
            {
                "description": s.description, "tool_name": s.tool_name,
                "tool_params": s.tool_params, "depends_on": s.depends_on,
            }
            for s in plan.steps
        ],
        "parent_goal_id": parent_goal_id,
    }
    return await _call_core_api("POST", "/api/v2/goals", payload, auth_token, timeout_secs)


async def get_goal_checkpoints(
    goal_id:      str,
    auth_token:   str,
    timeout_secs: float = 15.0,
) -> list[dict]:
    """Task #164: real wrapper for GET /api/v2/goals/:id/checkpoints -
    the sequence-numbered CheckpointSystem trail (created, step started,
    step resolved, goal completed) planning.rs now records for real.
    Returns whatever Rust's CheckpointView list serializes to, unmodified
    - same "don't guess at a schema" rule as world_model/'s get_neighbors."""
    return await _call_core_api("GET", f"/api/v2/goals/{goal_id}/checkpoints", None, auth_token, timeout_secs)


async def get_goal(goal_id: str, auth_token: str, timeout_secs: float = 15.0) -> dict:
    return await _call_core_api("GET", f"/api/v2/goals/{goal_id}", None, auth_token, timeout_secs)


async def execute_next_step(goal_id: str, auth_token: str, timeout_secs: float = 30.0) -> dict:
    return await _call_core_api("POST", f"/api/v2/goals/{goal_id}/execute-next", None, auth_token, timeout_secs)


async def _call_core_api(
    method: str, path: str, payload: Optional[dict], auth_token: str, timeout_secs: float,
) -> dict:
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
        raise PlanningError(f"core/api {method} {path} timed out after {timeout_secs}s") from e
    except httpx.HTTPStatusError as e:
        raise PlanningError(f"core/api {method} {path} returned {e.response.status_code}: {e.response.text[:200]}") from e
    except httpx.HTTPError as e:
        raise PlanningError(f"core/api {method} {path} connection error: {e}") from e
