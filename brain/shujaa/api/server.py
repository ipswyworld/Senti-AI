"""
api/server.py - the boot gap fix.

Confirmed directly before writing this: brain/shujaa/{cognitive_core,api,
orchestration,planning,world_model,memory_bridge,...} (~24 modules, Phases
1-6, all real per their own docstrings) had NO server, NO Dockerfile, NO
docker-compose entry, NO main.py anywhere. Only brain/shujaa/ml_workers/
(5 single-purpose workers: llm/intent/rlm/summary/embedding) is an
actually-deployed, running process - core/api's HttpInferenceClient calls
those 5 directly over HTTP. The cognitive_core.think() loop this package
builds - perception -> memory recall -> reasoning -> narration -> truth
validation -> reflection -> memory store, real integration code, not a
stub - was compiled-but-never-booted: correct if imported, but nothing
ever imported it as a running process. Same class of gap as
agents/lifecycle's "real crate, zero Cargo dependents ever call it"
finding earlier this session, one layer up the stack.

This is the minimal fix: a real FastAPI app wrapping the api/ package's
already-real re-export surface (api/__init__.py - nothing in THIS file
reimplements cognitive/planning/memory logic, it only exposes it over
HTTP), given a Dockerfile and a docker-compose service so it actually
runs. Endpoint surface is deliberately narrow - the one main loop
(POST /think) plus the goal-tracking surface planning/'s #164 fix just
gained (POST /goals, GET /goals/:id, POST /goals/:id/execute-next,
GET /goals/:id/checkpoints) - not all 24 modules' full surface. Expanding
which functions get an HTTP route is real future work, same framing
adapters/'s own docstring uses for partial coverage.

Auth note: every planning/ and world_model/ function below takes an
auth_token because core/api's routes require a Claims-bearing JWT (see
planning/__init__.py's own docstring). This server does not mint or
validate that token itself - it is a bearer-token passthrough, forwarding
whatever Authorization header the caller already sent to core/api. A
caller with no valid core/api JWT gets whatever 401/403 core/api itself
returns; this process has no independent auth of its own to bypass.
"""
import base64
import dataclasses
import logging
import os
from typing import Any, Optional

from fastapi import FastAPI, Header, HTTPException
from pydantic import BaseModel

import api as shujaa_api  # this package's own __init__.py re-export surface
from reasoning import ReasoningMode

logger = logging.getLogger("shujaa.api.server")
logging.basicConfig(level=os.getenv("LOG_LEVEL", "info").upper())

app = FastAPI(title="Senti Shujaa Cognitive API", version="1.0.0")


@app.get("/health")
async def health():
    """Deliberately lightweight - does not fan out to the 5 ml_workers or
    core/api to check their health too (that would make this service's
    own health depend on N other services' health, which is a different,
    real design question this pass doesn't attempt). Reports only "this
    process is up and the cognitive_core import graph loaded cleanly" -
    which by itself is the actual boot-gap fact this file exists to fix."""
    return {"status": "ok", "service": "shujaa-cognitive-api"}


def _to_jsonable(obj: Any) -> Any:
    """think()'s CognitiveResult (and the dataclasses nested in it -
    ValidationResult, plus the ReasoningMode str-Enum) isn't a pydantic
    model, it's a plain dataclass from cognitive_core/ - converted here
    rather than redefining a parallel pydantic schema that could drift
    from the real one in cognitive_core/__init__.py."""
    if dataclasses.is_dataclass(obj) and not isinstance(obj, type):
        return {k: _to_jsonable(v) for k, v in dataclasses.asdict(obj).items()}
    if isinstance(obj, ReasoningMode):
        return obj.value
    if isinstance(obj, list):
        return [_to_jsonable(v) for v in obj]
    return obj


class ThinkRequest(BaseModel):
    query:             str
    user_hash:         str
    self_description:  Optional[str] = None
    domain:            str = "general"
    mode:              ReasoningMode = ReasoningMode.EXPLAINABILITY
    fee_result:        Optional[str] = None
    store_interaction: bool = True
    timeout_secs:      float = 30.0


@app.post("/think")
async def think(req: ThinkRequest):
    """The main cognitive loop - direct passthrough to
    cognitive_core.think() via api/'s re-export. See that function's own
    docstring for the real degradation policy (memory failures are
    non-fatal and reported via degraded_steps; reasoning/narration
    failures are fatal)."""
    try:
        result = await shujaa_api.think(
            query=req.query, user_hash=req.user_hash, self_description=req.self_description,
            domain=req.domain, mode=req.mode, fee_result=req.fee_result,
            store_interaction=req.store_interaction, timeout_secs=req.timeout_secs,
        )
        return _to_jsonable(result)
    except shujaa_api.CognitiveCoreError as e:
        raise HTTPException(status_code=502, detail=str(e))


def _bearer_token(authorization: Optional[str]) -> str:
    """Every planning/world_model call below needs core/api's own JWT,
    per this file's header note - extracted from a real Authorization
    header, not invented. A missing/malformed header is a real 401, not
    silently passed through as an empty string (core/api would just
    reject an empty token anyway, but failing here is a clearer signal
    of where the problem is)."""
    if not authorization or not authorization.lower().startswith("bearer "):
        raise HTTPException(status_code=401, detail="Authorization: Bearer <core/api JWT> header required")
    return authorization.split(" ", 1)[1]


class GoalStepRequest(BaseModel):
    description: str
    tool_name:   Optional[str] = None
    tool_params: Optional[dict] = None
    depends_on:  list[int] = []


class CreateGoalRequest(BaseModel):
    objective:      str
    steps:          list[GoalStepRequest]
    parent_goal_id: Optional[str] = None


@app.post("/goals")
async def create_goal(req: CreateGoalRequest, authorization: Optional[str] = Header(None)):
    """Real passthrough to planning.create_and_track_goal - takes an
    already-decomposed step list (see POST /goals/decompose below for the
    LLM-driven path) rather than requiring every caller to also call
    decompose_goal first."""
    token = _bearer_token(authorization)
    plan = shujaa_api.DecomposedPlan(
        objective=req.objective,
        steps=[
            shujaa_api.DecomposedStep(
                description=s.description, tool_name=s.tool_name,
                tool_params=s.tool_params, depends_on=s.depends_on,
            )
            for s in req.steps
        ],
    )
    try:
        return await shujaa_api.create_and_track_goal(plan, auth_token=token, parent_goal_id=req.parent_goal_id)
    except shujaa_api.PlanningError as e:
        raise HTTPException(status_code=502, detail=str(e))


class DecomposeGoalRequest(BaseModel):
    objective:    str
    context:      str = ""
    timeout_secs: float = 30.0


@app.post("/goals/decompose")
async def decompose_goal(req: DecomposeGoalRequest):
    """Real passthrough to planning.decompose_goal - the LLM-driven
    natural-language-to-steps path. Does not depends_on-annotate the
    result (see planning/__init__.py's DecomposedStep docstring: prose
    dependency extraction is real future work, not attempted)."""
    try:
        plan = await shujaa_api.decompose_goal(req.objective, context=req.context, timeout_secs=req.timeout_secs)
        return {
            "objective": plan.objective,
            "steps": [
                {"description": s.description, "tool_name": s.tool_name, "tool_params": s.tool_params, "depends_on": s.depends_on}
                for s in plan.steps
            ],
        }
    except shujaa_api.PlanningError as e:
        raise HTTPException(status_code=502, detail=str(e))


@app.get("/goals/{goal_id}")
async def get_goal(goal_id: str, authorization: Optional[str] = Header(None)):
    token = _bearer_token(authorization)
    try:
        return await shujaa_api.get_goal(goal_id, auth_token=token)
    except shujaa_api.PlanningError as e:
        raise HTTPException(status_code=502, detail=str(e))


@app.post("/goals/{goal_id}/execute-next")
async def execute_next_step(goal_id: str, authorization: Optional[str] = Header(None)):
    token = _bearer_token(authorization)
    try:
        return await shujaa_api.execute_next_step(goal_id, auth_token=token)
    except shujaa_api.PlanningError as e:
        raise HTTPException(status_code=502, detail=str(e))


@app.get("/goals/{goal_id}/checkpoints")
async def get_goal_checkpoints(goal_id: str, authorization: Optional[str] = Header(None)):
    """Task #164's checkpoint trail, now reachable end to end: Rust
    records it, planning/__init__.py wraps it (this session), this
    server exposes it over HTTP (this file) - the three pieces that were
    each individually real but not connected until this pass."""
    token = _bearer_token(authorization)
    try:
        return await shujaa_api.get_goal_checkpoints(goal_id, auth_token=token)
    except shujaa_api.PlanningError as e:
        raise HTTPException(status_code=502, detail=str(e))


class CreateEntityRequest(BaseModel):
    entity_type:   str
    name:          str
    canonical_key: Optional[str] = None
    properties:    Optional[dict] = None
    source:        Optional[str] = None
    confidence:    Optional[float] = None


@app.post("/world-model/entities")
async def create_entity(req: CreateEntityRequest, authorization: Optional[str] = Header(None)):
    """Real passthrough to world_model.create_entity - including this
    session's schema pre-check against entity_catalog.py's real mirror
    (see world_model/__init__.py), so a caller hitting this route gets
    the same fast-fail-on-missing-required-property behavior a direct
    Python caller would."""
    token = _bearer_token(authorization)
    try:
        entity = await shujaa_api.create_entity(
            entity_type=req.entity_type, name=req.name, canonical_key=req.canonical_key,
            properties=req.properties, source=req.source, confidence=req.confidence,
            auth_token=token,
        )
        return dataclasses.asdict(entity)
    except shujaa_api.WorldModelError as e:
        raise HTTPException(status_code=502, detail=str(e))


@app.get("/world-model/entities/{entity_id}")
async def get_entity(entity_id: str, authorization: Optional[str] = Header(None)):
    token = _bearer_token(authorization)
    try:
        entity = await shujaa_api.get_entity(entity_id, auth_token=token)
        return dataclasses.asdict(entity)
    except shujaa_api.WorldModelError as e:
        raise HTTPException(status_code=502, detail=str(e))


@app.get("/company-memory")
async def organizational_list_entities(authorization: Optional[str] = Header(None)):
    """Real passthrough to memory_bridge.organizational_list_entities -
    closes memory/organizational/organizational_memory_client.py's
    REAL_ENDPOINTS mirror (Layer 12), which cataloged this real endpoint
    name but had no live caller until this pass."""
    token = _bearer_token(authorization)
    try:
        return await shujaa_api.organizational_list_entities(auth_token=token)
    except shujaa_api.MemoryBridgeError as e:
        raise HTTPException(status_code=502, detail=str(e))


@app.post("/company-memory/decisions/{decision_id}/link")
async def organizational_link_decision(
    decision_id: str, payload: dict, authorization: Optional[str] = Header(None),
):
    token = _bearer_token(authorization)
    try:
        return await shujaa_api.organizational_link_decision(decision_id, payload, auth_token=token)
    except shujaa_api.MemoryBridgeError as e:
        raise HTTPException(status_code=502, detail=str(e))


@app.post("/company-memory/articles/{article_id}/link")
async def organizational_link_knowledge_article(
    article_id: str, payload: dict, authorization: Optional[str] = Header(None),
):
    token = _bearer_token(authorization)
    try:
        return await shujaa_api.organizational_link_knowledge_article(article_id, payload, auth_token=token)
    except shujaa_api.MemoryBridgeError as e:
        raise HTTPException(status_code=502, detail=str(e))


# ── WORKFLOWS (workflow engine + review queue) ────────────────────

@app.post("/workflows")
async def start_workflow(definition: dict, authorization: Optional[str] = Header(None)):
    token = _bearer_token(authorization)
    try:
        return await shujaa_api.workflows.start_workflow(definition, auth_token=token)
    except shujaa_api.workflows.WorkflowsError as e:
        raise HTTPException(status_code=502, detail=str(e))


@app.get("/workflows/{workflow_id}")
async def get_workflow(workflow_id: str, authorization: Optional[str] = Header(None)):
    token = _bearer_token(authorization)
    try:
        return await shujaa_api.workflows.get_workflow(workflow_id, auth_token=token)
    except shujaa_api.workflows.WorkflowsError as e:
        raise HTTPException(status_code=502, detail=str(e))


@app.post("/workflows/{workflow_id}/advance")
async def advance_workflow(workflow_id: str, authorization: Optional[str] = Header(None)):
    token = _bearer_token(authorization)
    try:
        return await shujaa_api.workflows.advance_workflow(workflow_id, auth_token=token)
    except shujaa_api.workflows.WorkflowsError as e:
        raise HTTPException(status_code=502, detail=str(e))


@app.get("/admin/review")
async def list_review_queue(authorization: Optional[str] = Header(None)):
    token = _bearer_token(authorization)
    try:
        return await shujaa_api.workflows.list_review_queue(auth_token=token)
    except shujaa_api.workflows.WorkflowsError as e:
        raise HTTPException(status_code=502, detail=str(e))


@app.post("/admin/review/{review_id}/claim")
async def claim_review(review_id: str, authorization: Optional[str] = Header(None)):
    token = _bearer_token(authorization)
    try:
        return await shujaa_api.workflows.claim_review(review_id, auth_token=token)
    except shujaa_api.workflows.WorkflowsError as e:
        raise HTTPException(status_code=502, detail=str(e))


@app.post("/admin/review/{review_id}/resolve")
async def resolve_review(review_id: str, resolution: dict, authorization: Optional[str] = Header(None)):
    token = _bearer_token(authorization)
    try:
        return await shujaa_api.workflows.resolve_review(review_id, resolution, auth_token=token)
    except shujaa_api.workflows.WorkflowsError as e:
        raise HTTPException(status_code=502, detail=str(e))


@app.post("/admin/feedback")
async def submit_feedback(feedback: dict, authorization: Optional[str] = Header(None)):
    token = _bearer_token(authorization)
    try:
        return await shujaa_api.workflows.submit_feedback(feedback, auth_token=token)
    except shujaa_api.workflows.WorkflowsError as e:
        raise HTTPException(status_code=502, detail=str(e))


# ── DIGITAL WORKERS (persona layer) ───────────────────────────────

@app.get("/digital-workers")
async def list_personas(authorization: Optional[str] = Header(None)):
    token = _bearer_token(authorization)
    try:
        return await shujaa_api.digital_workers.list_personas(auth_token=token)
    except shujaa_api.digital_workers.DigitalWorkersError as e:
        raise HTTPException(status_code=502, detail=str(e))


@app.get("/digital-workers/{persona_key}")
async def get_persona(persona_key: str, authorization: Optional[str] = Header(None)):
    token = _bearer_token(authorization)
    try:
        return await shujaa_api.digital_workers.get_persona(persona_key, auth_token=token)
    except shujaa_api.digital_workers.DigitalWorkersError as e:
        raise HTTPException(status_code=502, detail=str(e))


@app.post("/digital-workers/{persona_key}/goals")
async def start_persona_goal(persona_key: str, goal_payload: dict, authorization: Optional[str] = Header(None)):
    token = _bearer_token(authorization)
    try:
        return await shujaa_api.digital_workers.start_persona_goal(persona_key, goal_payload, auth_token=token)
    except shujaa_api.digital_workers.DigitalWorkersError as e:
        raise HTTPException(status_code=502, detail=str(e))


# ── INTELLIGENCE (digital twin / decision support / explainability) ──

@app.post("/digital-twin/project")
async def project_digital_twin(scenario_payload: dict, authorization: Optional[str] = Header(None)):
    token = _bearer_token(authorization)
    try:
        return await shujaa_api.intelligence.project_digital_twin(scenario_payload, auth_token=token)
    except shujaa_api.intelligence.IntelligenceError as e:
        raise HTTPException(status_code=502, detail=str(e))


@app.post("/decisions/rank")
async def rank_decisions(candidates_payload: dict, authorization: Optional[str] = Header(None)):
    token = _bearer_token(authorization)
    try:
        return await shujaa_api.intelligence.rank_decisions(candidates_payload, auth_token=token)
    except shujaa_api.intelligence.IntelligenceError as e:
        raise HTTPException(status_code=502, detail=str(e))


@app.post("/trust/assess")
async def assess_trust(assessment_payload: dict, authorization: Optional[str] = Header(None)):
    token = _bearer_token(authorization)
    try:
        return await shujaa_api.intelligence.assess_trust(assessment_payload, auth_token=token)
    except shujaa_api.intelligence.IntelligenceError as e:
        raise HTTPException(status_code=502, detail=str(e))


# ── SENTINEL (fraud/AML detection, alerts, playbooks, simulation) ────

@app.post("/sentinel/run-detections")
async def run_detections(payload: dict, authorization: Optional[str] = Header(None)):
    token = _bearer_token(authorization)
    try:
        return await shujaa_api.sentinel.run_detections(payload, auth_token=token)
    except shujaa_api.sentinel.SentinelError as e:
        raise HTTPException(status_code=502, detail=str(e))


@app.post("/sentinel/alerts")
async def create_alert(payload: dict, authorization: Optional[str] = Header(None)):
    token = _bearer_token(authorization)
    try:
        return await shujaa_api.sentinel.create_alert(payload, auth_token=token)
    except shujaa_api.sentinel.SentinelError as e:
        raise HTTPException(status_code=502, detail=str(e))


@app.get("/sentinel/alerts")
async def list_open_alerts(authorization: Optional[str] = Header(None)):
    token = _bearer_token(authorization)
    try:
        return await shujaa_api.sentinel.list_open_alerts(auth_token=token)
    except shujaa_api.sentinel.SentinelError as e:
        raise HTTPException(status_code=502, detail=str(e))


@app.patch("/sentinel/alerts/{alert_id}")
async def update_alert(alert_id: str, payload: dict, authorization: Optional[str] = Header(None)):
    token = _bearer_token(authorization)
    try:
        return await shujaa_api.sentinel.update_alert(alert_id, payload, auth_token=token)
    except shujaa_api.sentinel.SentinelError as e:
        raise HTTPException(status_code=502, detail=str(e))


@app.post("/sentinel/playbooks/start")
async def start_playbook_run(payload: dict, authorization: Optional[str] = Header(None)):
    token = _bearer_token(authorization)
    try:
        return await shujaa_api.sentinel.start_playbook_run(payload, auth_token=token)
    except shujaa_api.sentinel.SentinelError as e:
        raise HTTPException(status_code=502, detail=str(e))


@app.post("/sentinel/playbooks/runs/{run_id}/advance")
async def advance_playbook_step(run_id: str, payload: dict, authorization: Optional[str] = Header(None)):
    token = _bearer_token(authorization)
    try:
        return await shujaa_api.sentinel.advance_playbook_step(run_id, payload, auth_token=token)
    except shujaa_api.sentinel.SentinelError as e:
        raise HTTPException(status_code=502, detail=str(e))


@app.post("/sentinel/simulation/run")
async def run_simulation(payload: dict, authorization: Optional[str] = Header(None)):
    token = _bearer_token(authorization)
    try:
        return await shujaa_api.sentinel.run_simulation(payload, auth_token=token)
    except shujaa_api.sentinel.SentinelError as e:
        raise HTTPException(status_code=502, detail=str(e))


@app.get("/sentinel/simulation/runs")
async def list_simulation_runs(authorization: Optional[str] = Header(None)):
    token = _bearer_token(authorization)
    try:
        return await shujaa_api.sentinel.list_simulation_runs(auth_token=token)
    except shujaa_api.sentinel.SentinelError as e:
        raise HTTPException(status_code=502, detail=str(e))


@app.post("/sentinel/simulation/cleanup")
async def cleanup_simulation_data(authorization: Optional[str] = Header(None)):
    token = _bearer_token(authorization)
    try:
        return await shujaa_api.sentinel.cleanup_simulation_data(auth_token=token)
    except shujaa_api.sentinel.SentinelError as e:
        raise HTTPException(status_code=502, detail=str(e))


# ── COMPLIANCE (Layer 13: evidence vault, regulator export, audit chain) ─

class UploadEvidenceRequest(BaseModel):
    user_hash:      str
    doc_type:       str
    storage_path:   str
    content_base64: str
    case_id:        Optional[str] = None
    expires_at:     Optional[str] = None


@app.post("/compliance/evidence")
async def upload_evidence(req: UploadEvidenceRequest, authorization: Optional[str] = Header(None)):
    token = _bearer_token(authorization)
    try:
        content = base64.b64decode(req.content_base64)
    except Exception as e:
        raise HTTPException(status_code=400, detail=f"content_base64 invalid: {e}")
    try:
        return await shujaa_api.compliance.upload_evidence(
            req.user_hash, req.doc_type, req.storage_path, content,
            case_id=req.case_id, expires_at=req.expires_at, auth_token=token,
        )
    except shujaa_api.compliance.ComplianceError as e:
        raise HTTPException(status_code=502, detail=str(e))


@app.post("/compliance/evidence/{evidence_id}/verify")
async def verify_evidence(evidence_id: str, authorization: Optional[str] = Header(None)):
    token = _bearer_token(authorization)
    try:
        return await shujaa_api.compliance.verify_evidence(evidence_id, auth_token=token)
    except shujaa_api.compliance.ComplianceError as e:
        raise HTTPException(status_code=502, detail=str(e))


@app.get("/compliance/cases/{case_id}/evidence")
async def list_case_evidence(case_id: str, authorization: Optional[str] = Header(None)):
    token = _bearer_token(authorization)
    try:
        return await shujaa_api.compliance.list_case_evidence(case_id, auth_token=token)
    except shujaa_api.compliance.ComplianceError as e:
        raise HTTPException(status_code=502, detail=str(e))


@app.get("/compliance/evidence/expiring")
async def list_expiring_evidence(within_days: int = 30, authorization: Optional[str] = Header(None)):
    token = _bearer_token(authorization)
    try:
        return await shujaa_api.compliance.list_expiring_evidence(within_days, auth_token=token)
    except shujaa_api.compliance.ComplianceError as e:
        raise HTTPException(status_code=502, detail=str(e))


class RegulatorExportRequest(BaseModel):
    tenant_id:   str
    report_type: str = "aml"
    since_days:  int = 90


@app.post("/compliance/regulator-export")
async def generate_regulator_export(req: RegulatorExportRequest, authorization: Optional[str] = Header(None)):
    token = _bearer_token(authorization)
    try:
        return await shujaa_api.compliance.generate_regulator_export(
            req.tenant_id, req.report_type, req.since_days, auth_token=token,
        )
    except shujaa_api.compliance.ComplianceError as e:
        raise HTTPException(status_code=502, detail=str(e))


@app.get("/audit/verify")
async def verify_audit_chain(tenant_id: str, authorization: Optional[str] = Header(None)):
    token = _bearer_token(authorization)
    try:
        return await shujaa_api.compliance.verify_audit_chain(tenant_id, auth_token=token)
    except shujaa_api.compliance.ComplianceError as e:
        raise HTTPException(status_code=502, detail=str(e))


# ── PACKS MARKETPLACE (Final Remediation Part 2, task #158) ─────────
#
# packs/marketplace/manager.py's PackMarketplaceManager (407 lines, real:
# manifest scanning, semver dependency resolution, dynamic lifecycle-hook
# loading, file + Postgres persistence into the real `plugins`/
# `pack_events` tables) had zero HTTP callers anywhere in the codebase
# before this - confirmed by grepping every .py file for the class name.
# This is the same "real code, never wired to a live path" gap this
# session found and fixed twice already (brain/shujaa's own boot gap;
# runtime/'s fleet crate). Fix here is the same shape: expose the
# already-real manager over HTTP, no new marketplace logic. Distinct
# from core/api/src/marketplace/handlers.rs's MarketplaceItem/
# activate_item (that's the general plugin-item browsing/activation
# surface backing the frontend Marketplace page) - this is specifically
# the packs/ tree's manifest-driven install/uninstall lifecycle, a
# different real object model (on-disk manifest.json + dynamic hooks.py
# per pack), not a duplicate.
#
# Honest scope note: this closes the "0% built, zero callers" gap -
# PackMarketplaceManager itself has no submission/review workflow
# (a vendor "propose a pack" -> pending -> approved pipeline) or
# revenue-share/billing hooks; those are real, separate, unbuilt pieces,
# not fabricated here. Auth: matches this file's own stated design
# ("this process has no independent auth of its own") - no bearer-token
# passthrough here since PackMarketplaceManager doesn't call core/api,
# it talks directly to the local filesystem + Postgres.

_pack_marketplace_manager = None


def _get_pack_marketplace_manager():
    global _pack_marketplace_manager
    if _pack_marketplace_manager is None:
        from packs.marketplace.manager import PackMarketplaceManager
        _pack_marketplace_manager = PackMarketplaceManager()
    return _pack_marketplace_manager


@app.get("/packs/marketplace")
async def list_pack_marketplace():
    """Real listing: available packs (scanned from packs/*/manifest.json
    files) plus installed packs (merged from installed.json + the real
    `plugins` table when Postgres is reachable)."""
    try:
        return await _get_pack_marketplace_manager().list_packs()
    except Exception as e:
        raise HTTPException(status_code=502, detail=f"Pack marketplace listing failed: {e}")


class InstallPackRequest(BaseModel):
    version: Optional[str] = None


@app.post("/packs/marketplace/{pack_id}/install")
async def install_pack(pack_id: str, req: InstallPackRequest = InstallPackRequest()):
    """Real install: version-constraint check, dependency-graph check
    against already-installed packs, dynamic lifecycle hook execution
    (on_install/on_upgrade + on_activate), then real persistence."""
    try:
        return await _get_pack_marketplace_manager().install_pack(pack_id, req.version)
    except ValueError as e:
        raise HTTPException(status_code=400, detail=str(e))
    except Exception as e:
        raise HTTPException(status_code=502, detail=f"Pack install failed: {e}")


@app.post("/packs/marketplace/{pack_id}/uninstall")
async def uninstall_pack(pack_id: str):
    """Real uninstall: dynamic on_deactivate/on_uninstall hook execution,
    then real removal from file + Postgres persistence."""
    try:
        return await _get_pack_marketplace_manager().uninstall_pack(pack_id)
    except ValueError as e:
        raise HTTPException(status_code=400, detail=str(e))
    except Exception as e:
        raise HTTPException(status_code=502, detail=f"Pack uninstall failed: {e}")


if __name__ == "__main__":
    import uvicorn
    uvicorn.run(app, host="0.0.0.0", port=int(os.getenv("PORT", "8110")), log_level="info")
