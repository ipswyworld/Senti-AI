"""
tool_use/ - per the brain/shujaa/ architecture: "Responsible for selecting,
invoking, monitoring, validating, and coordinating external tools,
services, workflows, APIs, and agents through the platform's tool
registry."

Honest scope, checked directly rather than assumed: the real tool registry
(core::tools::registry::TOOL_REGISTRY, ~110 tools) is Rust-only, in-process
static state with no HTTP listing endpoint - only /api/v2/mcp/tools exists,
and that's the MCP-connector subset, not the full registry. There is
nothing for this module to query or mirror live. Two honest choices given
that: duplicate the full ~110-tool registry as a hardcoded Python copy (goes
stale immediately, exactly the duplicate-source-of-truth trap this
architecture is meant to avoid), or provide the actual invocation mechanism
- the HTTP call shape every Python-executed tool already uses
(ExecutorKind::Python { worker_port, endpoint } in registry.rs) - plus only
the small set of well-known infrastructure service ports that are directly
verifiable against docker-compose.yml right now, clearly labeled as partial.
This module does the second thing.

If/when core/api grows a real `/api/v2/tools` listing endpoint (mirroring
what /api/v2/mcp/tools already does for the MCP subset), KNOWN_SERVICES
below should be replaced by a live lookup against it rather than extended
by hand - noted here so that's the obvious next step, not a decision to
re-derive later.
"""
import os
from dataclasses import dataclass
from typing import Optional

import httpx

# Verified directly against docker-compose.yml service PORT values, not
# recalled from memory - see the extraction that produced this list.
# Deliberately NOT the full ~110-tool registry (see module docstring).
KNOWN_SERVICES: dict[str, int] = {
    "fee_engine":          8300,
    "ml_worker":           8301,
    "knowledge_worker":    8302,
    "currency_worker":     8311,
    "subscriptions_worker":8313,
    "scheduled_jobs":      8314,
    "markets_worker":      8315,
    "bank_import":         8317,
    "erp_engine":          8318,
    "docgen":              8319,
    "business_engine":     8320,
    "validation_svc":      8321,
    "llm_worker":          8100,
    "embedding_worker":    8101,
    "rlm_worker":          8102,
    "intent_worker":       8103,
    "summary_worker":      8104,
}

# In docker-compose, every service is reachable by its service name on
# senti-net (e.g. http://fee_engine:8300). Outside compose (local dev, this
# module's own tests), localhost + the published port works instead. Env
# var lets either resolve without code changes.
_HOST_MODE = os.getenv("TOOL_USE_HOST_MODE", "localhost")  # "localhost" | "compose"


class ToolUseError(Exception):
    """Raised for any tool invocation failure - unknown service name,
    network error, timeout, or non-2xx response."""
    pass


@dataclass
class ToolResult:
    service:     str
    endpoint:    str
    status_code: int
    data:        dict


def _base_url(service: str) -> str:
    if service not in KNOWN_SERVICES:
        raise ToolUseError(
            f"Unknown service '{service}'. Known: {sorted(KNOWN_SERVICES)}. "
            f"If this is a real tool not in that list, it's likely one of "
            f"the ~90 Rust-native or institution-pack tools not covered by "
            f"KNOWN_SERVICES (see module docstring) - invoke it through "
            f"core/api's normal request path instead of this module."
        )
    port = KNOWN_SERVICES[service]
    host = service if _HOST_MODE == "compose" else "localhost"
    return f"http://{host}:{port}"


async def invoke(
    service:      str,
    endpoint:     str,
    payload:      Optional[dict] = None,
    method:       str = "POST",
    timeout_secs: float = 30.0,
) -> ToolResult:
    """Invoke a tool by (service, endpoint) - mirrors exactly what
    core::tools::registry.rs's ExecutorKind::Python { worker_port, endpoint }
    already does for every Python-executed tool in the real registry, so a
    caller who already knows a tool's port+endpoint (from documentation,
    from registry.rs itself, or from a future live listing endpoint) can
    invoke it consistently without hand-rolling the HTTP call each time."""
    base = _base_url(service)
    url  = f"{base}{endpoint if endpoint.startswith('/') else '/' + endpoint}"

    try:
        async with httpx.AsyncClient(timeout=timeout_secs) as client:
            if method.upper() == "GET":
                r = await client.get(url, params=payload or {})
            else:
                r = await client.post(url, json=payload or {})
            r.raise_for_status()
            data = r.json() if r.content else {}
    except httpx.TimeoutException as e:
        raise ToolUseError(f"{service}{endpoint} timed out after {timeout_secs}s") from e
    except httpx.HTTPStatusError as e:
        raise ToolUseError(f"{service}{endpoint} returned {e.response.status_code}: {e.response.text[:200]}") from e
    except httpx.HTTPError as e:
        raise ToolUseError(f"{service}{endpoint} connection error: {e}") from e

    return ToolResult(service=service, endpoint=endpoint, status_code=r.status_code, data=data)


async def health(service: str, timeout_secs: float = 5.0) -> bool:
    """Every known service exposes GET /health (same convention across
    every worker in this codebase - see any ml_workers/*.py or
    models/senti_ml/Dockerfile.worker's HEALTHCHECK)."""
    try:
        result = await invoke(service, "/health", method="GET", timeout_secs=timeout_secs)
        return result.status_code == 200
    except ToolUseError:
        return False
