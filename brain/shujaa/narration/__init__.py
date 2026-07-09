"""
narration/ - per the brain/shujaa/ architecture: "Responsible for converting
validated reasoning into coherent user-facing responses."

ml_workers/llm_worker.py already does this - live, tested, with a circuit
breaker, retry/backoff, and graceful degradation to plain-text figures when
the model backend is down. This module does not replace it; it's the HTTP
client that lets other brain/shujaa/ code (eventually cognitive_core/,
reasoning/, etc.) call it without hand-rolling an httpx request and knowing
llm_worker's wire format. llm_worker.py itself is unchanged and keeps
running as its own FastAPI service - this is a client of that service, not
an alternate implementation.

Request/response shapes below match brain/shujaa/ml_workers/contracts.py's
LlmRequest/NarrationResponse exactly (field names, types, defaults) - kept
in sync manually since these are two different processes over HTTP, not a
shared import.
"""
import os
from dataclasses import dataclass
from typing import Optional

import httpx

LLM_WORKER_URL = os.getenv("LLM_WORKER_URL", "http://localhost:8100")
DEFAULT_TIMEOUT_SECS = 30.0


class NarrationError(Exception):
    """Raised for any failure calling llm_worker - network, timeout,
    non-2xx, or a response llm_worker itself returned as an error status."""
    pass


@dataclass
class NarrationResult:
    text:           str
    model_version:  str
    tokens_used:    int = 0


async def narrate(
    query:            str,
    context:          str = "",
    fee_results:      Optional[str] = None,
    self_description: Optional[str] = None,
    max_tokens:       int = 512,
    timeout_secs:     float = DEFAULT_TIMEOUT_SECS,
    worker_url:       Optional[str] = None,
) -> NarrationResult:
    """Calls llm_worker's POST /narrate. Raises NarrationError on any
    failure rather than returning a partial/malformed result - callers
    decide what "narration unavailable" means for them (llm_worker itself
    already handles the fee_results degraded-response case internally;
    this client only sees llm_worker's final answer, degraded or not)."""
    payload = {
        "query":             query,
        "context":           context,
        "fee_results":       fee_results,
        "self_description":  self_description,
        "max_tokens":        max_tokens,
    }
    base_url = (worker_url or LLM_WORKER_URL).rstrip("/")

    try:
        async with httpx.AsyncClient(timeout=timeout_secs) as client:
            r = await client.post(f"{base_url}/narrate", json=payload)
            r.raise_for_status()
            data = r.json()
    except httpx.TimeoutException as e:
        raise NarrationError(f"llm_worker timeout after {timeout_secs}s") from e
    except httpx.HTTPStatusError as e:
        raise NarrationError(f"llm_worker returned {e.response.status_code}: {e.response.text[:200]}") from e
    except httpx.HTTPError as e:
        raise NarrationError(f"llm_worker connection error: {e}") from e

    try:
        return NarrationResult(
            text=data["narration"],
            model_version=data.get("model_version", "unknown"),
            tokens_used=data.get("tokens_used", 0),
        )
    except KeyError as e:
        raise NarrationError(f"llm_worker response missing expected field: {e}") from e


async def health(worker_url: Optional[str] = None, timeout_secs: float = 5.0) -> bool:
    """True if llm_worker itself is reachable and reports ok/degraded
    rather than fully down. Mirrors llm_worker's own /health shape."""
    base_url = (worker_url or LLM_WORKER_URL).rstrip("/")
    try:
        async with httpx.AsyncClient(timeout=timeout_secs) as client:
            r = await client.get(f"{base_url}/health")
            return r.status_code == 200
    except Exception:
        return False
