"""
templates/ - per the brain/shujaa/ architecture: "Stores structured
response templates, report layouts, artifact templates, summaries, and
formatting definitions. These are OUTPUT templates rather than prompt
templates" (that distinction is explicit in the spec - prompts/ owns
prompt-construction templates, this owns output-artifact templates).

core/api/src/response_composer.rs already exists and is exactly this:
named bundles (board_pack, monthly_close, loan_offer, payroll_run,
audit_package, executive_summary), each mapping to real generator tools
(18 of them - Excel/Word/PDF/PPTX/Chart/CSV, via
core::tools::registry::register_generator_tools) that actually produce
files. This module wraps GET /api/v2/compose/bundles and
POST /api/v2/compose/:bundle_name - no template logic reimplemented,
Rust owns the bundle definitions and the generator tool execution.
"""
import os
from dataclasses import dataclass, field
from typing import Optional

import httpx

CORE_API_URL = os.getenv("CORE_API_URL", "http://localhost:8000")


class TemplatesError(Exception):
    pass


@dataclass
class Artifact:
    tool_name:    str
    success:      bool
    created_file: Optional[dict] = None
    error:        Optional[str] = None


@dataclass
class CompositionResult:
    bundle_name:   str
    artifacts:     list[Artifact] = field(default_factory=list)
    all_succeeded: bool = False


async def list_bundles(*, auth_token: str, timeout_secs: float = 15.0) -> list[dict]:
    """Returns whatever bundle_name/tools pairs Rust currently defines -
    not hardcoded here, so a new bundle added to response_composer.rs
    shows up automatically without a matching change in this module."""
    return await _call("GET", "/api/v2/compose/bundles", None, auth_token, timeout_secs)


async def compose(
    bundle_name: str,
    params:      dict,
    *,
    auth_token:   str,
    timeout_secs: float = 60.0,   # generator tools (PPTX/Excel/PDF) are slower than a typical API call
) -> CompositionResult:
    data = await _call("POST", f"/api/v2/compose/{bundle_name}", params, auth_token, timeout_secs)
    return CompositionResult(
        bundle_name=data["bundle_name"],
        artifacts=[
            Artifact(tool_name=a["tool_name"], success=a["success"],
                      created_file=a.get("created_file"), error=a.get("error"))
            for a in data.get("artifacts", [])
        ],
        all_succeeded=data.get("all_succeeded", False),
    )


async def _call(method: str, path: str, payload: Optional[dict], auth_token: str, timeout_secs: float):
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
        raise TemplatesError(f"core/api {method} {path} timed out after {timeout_secs}s") from e
    except httpx.HTTPStatusError as e:
        raise TemplatesError(f"core/api {method} {path} returned {e.response.status_code}: {e.response.text[:200]}") from e
    except httpx.HTTPError as e:
        raise TemplatesError(f"core/api {method} {path} connection error: {e}") from e
