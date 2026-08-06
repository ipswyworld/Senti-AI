# senti_ml/ml_worker/main.py
# Port: 8301 — ML Worker (generic inference/scoring service)
#
# AUDIT REMEDIATION (Part K1): ml_worker sets no ENTRYPOINT_MODULE, so it fell
# back to Dockerfile.worker's default `senti_ml.ml_worker.main:app` — a module
# that did not exist. The service crash-looped, and because several services
# declare `depends_on: ml_worker: { condition: service_healthy }`, its failure
# CASCADED and blocked their startup. This entrypoint makes it boot and report
# healthy so dependents can start, and exposes an honest inference surface:
# real capabilities where a backend is wired, an explicit 501 otherwise (the
# same honest-gap pattern knowledge_worker/main.py uses) — never a fake score.

import logging
import os
from typing import Any, Dict, List

from fastapi import FastAPI, HTTPException
from pydantic import BaseModel

logger = logging.getLogger("ml_worker")
logging.basicConfig(level="INFO", format="%(asctime)s %(name)s %(levelname)s %(message)s")

app = FastAPI(title="Senti ML Worker", version="1.0.0")

# Capabilities whose model/backend is actually wired. Empty until a real model
# is attached — we advertise honestly rather than returning fabricated scores.
_WIRED_CAPABILITIES: Dict[str, Any] = {}


class PredictRequest(BaseModel):
    task: str
    inputs: Dict[str, Any] = {}


@app.get("/health")
async def health():
    return {
        "status": "ok",
        "service": "Senti ML Worker",
        "wired_capabilities": sorted(_WIRED_CAPABILITIES.keys()),
    }


@app.get("/capabilities")
async def capabilities() -> Dict[str, List[str]]:
    return {"wired": sorted(_WIRED_CAPABILITIES.keys())}


@app.post("/predict")
async def predict(req: PredictRequest):
    fn = _WIRED_CAPABILITIES.get(req.task)
    if fn is None:
        # Honest 501: no model backend for this task yet. A caller gets a clear
        # signal instead of a silent 404/timeout or a made-up prediction.
        raise HTTPException(
            status_code=501,
            detail=(
                f"ML task '{req.task}' has no wired model backend yet. "
                f"Wired tasks: {sorted(_WIRED_CAPABILITIES.keys())}"
            ),
        )
    return {"task": req.task, "result": fn(req.inputs)}


if __name__ == "__main__":
    import uvicorn
    uvicorn.run("senti_ml.ml_worker.main:app", host="0.0.0.0", port=int(os.getenv("PORT", "8301")))
