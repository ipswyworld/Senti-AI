# senti_ml/erp/main.py
# Port: 8318 — ERP Engine
#
# AUDIT REMEDIATION (Part K1): docker-compose pointed erp_engine at
# `senti_ml.erp.main:app`, but the directory did not exist and the service
# crash-looped. Per connectors/erp/erp_gap.py, real partial coverage exists
# (an accounting-sync / canonical-schema slice under connectors/ml_integrations/
# erp/), while full third-party ERP platform connectors (SAP, Oracle NetSuite,
# Microsoft Dynamics) are an honest, unbuilt gap. This entrypoint makes the
# service boot and be truthful about exactly that: it reports which connectors
# are built and returns an explicit 501 for the unbuilt ones — never a silent
# success. As connectors are implemented, register them in _CONNECTORS.

import logging
import os
from typing import Any, Callable, Dict

from fastapi import FastAPI, HTTPException
from pydantic import BaseModel

logger = logging.getLogger("erp_engine")
logging.basicConfig(level="INFO", format="%(asctime)s %(name)s %(levelname)s %(message)s")

app = FastAPI(title="Senti ERP Engine", version="1.0.0")

# Third-party ERP platform connectors that are actually implemented. Currently
# empty at the platform-connector level (accounting-sync lives separately in
# connectors/ml_integrations/erp/). Advertise honestly.
_CONNECTORS: Dict[str, Callable[[Dict[str, Any]], Dict[str, Any]]] = {}

_KNOWN_PLATFORMS = ["sap", "netsuite", "dynamics", "quickbooks", "xero", "sage"]


class SyncRequest(BaseModel):
    platform: str
    operation: str = "sync"
    payload: Dict[str, Any] = {}


@app.get("/health")
async def health():
    return {
        "status": "ok",
        "service": "Senti ERP Engine",
        "connectors_built": sorted(_CONNECTORS.keys()),
    }


@app.get("/connectors")
async def connectors():
    return {
        "built": sorted(_CONNECTORS.keys()),
        "known_but_unbuilt": [p for p in _KNOWN_PLATFORMS if p not in _CONNECTORS],
        "note": "Accounting-sync canonical-schema coverage lives in connectors/ml_integrations/erp/.",
    }


@app.post("/sync")
async def sync(req: SyncRequest):
    connector = _CONNECTORS.get(req.platform.lower())
    if connector is None:
        raise HTTPException(
            status_code=501,
            detail=(
                f"ERP platform connector '{req.platform}' is not built yet. "
                f"Built: {sorted(_CONNECTORS.keys())}. "
                f"Each third-party ERP is a substantial vendor-specific integration."
            ),
        )
    return {"platform": req.platform, "operation": req.operation, "result": connector(req.payload)}


if __name__ == "__main__":
    import uvicorn
    uvicorn.run("senti_ml.erp.main:app", host="0.0.0.0", port=int(os.getenv("PORT", "8318")))
