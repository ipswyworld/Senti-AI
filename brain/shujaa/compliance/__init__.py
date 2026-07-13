"""
compliance/ - real client for Layer 13's compliance work: the evidence
vault write/verify/query paths that never existed before this pass
(task #165 fix - core/api/src/compliance/evidence.rs), plus the
regulator-export bundle that was previously a fabricated
"success": true response (core/api/src/api/admin.rs::
generate_regulator_export, fixed same pass).

Same conventions as workflows/, digital_workers/, intelligence/,
sentinel/: real httpx client over already-real core/api endpoints, every
function takes auth_token, no logic reimplemented here.
"""
import base64
import os
from typing import Any, Optional

import httpx

CORE_API_URL = os.getenv("CORE_API_URL", "http://localhost:8000")


class ComplianceError(Exception):
    pass


async def upload_evidence(
    user_hash: str,
    doc_type: str,
    storage_path: str,
    content: bytes,
    case_id: Optional[str] = None,
    expires_at: Optional[str] = None,
    *,
    auth_token: str,
    timeout_secs: float = 20.0,
) -> dict:
    """content is real raw bytes - base64-encoded HERE, hashed server-
    side in evidence.rs (never trusted from the caller). Matches
    evidence.rs's UploadEvidencePayload exactly."""
    payload = {
        "user_hash": user_hash, "doc_type": doc_type, "storage_path": storage_path,
        "content_base64": base64.b64encode(content).decode("ascii"),
        "case_id": case_id, "expires_at": expires_at,
    }
    return await _call("POST", "/api/v2/compliance/evidence", payload, auth_token, timeout_secs)


async def verify_evidence(evidence_id: str, *, auth_token: str, timeout_secs: float = 15.0) -> dict:
    return await _call("POST", f"/api/v2/compliance/evidence/{evidence_id}/verify", None, auth_token, timeout_secs)


async def list_case_evidence(case_id: str, *, auth_token: str, timeout_secs: float = 15.0) -> list[dict]:
    return await _call("GET", f"/api/v2/compliance/cases/{case_id}/evidence", None, auth_token, timeout_secs)


async def list_expiring_evidence(
    within_days: int = 30, *, auth_token: str, timeout_secs: float = 15.0,
) -> list[dict]:
    return await _call(
        "GET", f"/api/v2/compliance/evidence/expiring?within_days={within_days}",
        None, auth_token, timeout_secs,
    )


async def generate_regulator_export(
    tenant_id: str, report_type: str = "aml", since_days: int = 90,
    *, auth_token: str, timeout_secs: float = 30.0,
) -> dict:
    """Real, structured JSON bundle (compliance_cases + watchlist_hits +
    evidence) as of the Layer 13 fix - previously fabricated. See
    admin.rs::generate_regulator_export's own header for the honest
    scope limit (data bundle, not a formatted PDF/CSV document)."""
    payload = {"tenant_id": tenant_id, "type": report_type, "since_days": since_days}
    return await _call(
        "POST", "/api/v2/admin/compliance/regulator-export", payload, auth_token, timeout_secs,
    )


async def verify_audit_chain(tenant_id: str, *, auth_token: str, timeout_secs: float = 15.0) -> dict:
    """Backs both audit/tamper_evidence/ and audit/reconciliation/ - one
    real backend, two framings of the same ChainVerificationResult."""
    return await _call(
        "GET", f"/api/v2/admin/audit/verify?tenant_id={tenant_id}", None, auth_token, timeout_secs,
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
        raise ComplianceError(f"core/api {method} {path} timed out after {timeout_secs}s") from e
    except httpx.HTTPStatusError as e:
        raise ComplianceError(f"core/api {method} {path} returned {e.response.status_code}: {e.response.text[:200]}") from e
    except httpx.HTTPError as e:
        raise ComplianceError(f"core/api {method} {path} connection error: {e}") from e
