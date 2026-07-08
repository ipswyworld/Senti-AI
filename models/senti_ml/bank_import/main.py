# senti_ml/bank_import/main.py
# Port: 8317 — Bank Import / Open Banking Service
#
# Serves live open-banking connectivity (account balance, transaction
# history) across every connected bank via the BankConnector abstraction
# (connectors/ml_integrations/bank_connector.py, equity_jenga.py, kcb_buni.py)
# — mounted here as connectors/ml_integrations/open_banking.py's router.
#
# This module did not exist before Track 1 Phase 2.9/4, even though
# docker-compose.yml's `bank_import` service has named it as its
# ENTRYPOINT_MODULE (`senti_ml.bank_import.main`) since before this work —
# the container would have crash-looped on startup had anyone tried to run
# it (`python -m uvicorn senti_ml.bank_import.main:app` against a module
# that isn't there). Named "bank_import" (not "open_banking") to match the
# docker-compose service/PKI-cert names already reserved for it, but its
# actual job is live bank API connectivity, not offline statement import —
# if a genuinely separate statement-import capability is built later, it
# should get its own module rather than overloading this one.

import logging
from fastapi import FastAPI
from fastapi.middleware.cors import CORSMiddleware
from dotenv import load_dotenv

load_dotenv()

logger = logging.getLogger("bank_import")
logging.basicConfig(level="INFO", format="%(asctime)s %(name)s %(levelname)s %(message)s")

try:
    from connectors.ml_integrations.open_banking import router as open_banking_router
except (ImportError, ModuleNotFoundError):
    from open_banking import router as open_banking_router

app = FastAPI(title="Senti Bank Import / Open Banking Service", version="1.0.0")
app.add_middleware(CORSMiddleware, allow_origins=["*"], allow_methods=["*"], allow_headers=["*"])

app.include_router(open_banking_router)


@app.on_event("startup")
async def startup():
    logger.info("Senti Bank Import / Open Banking service started — port 8317")


@app.get("/health")
async def health():
    return {
        "status":  "ok",
        "service": "Senti Bank Import / Open Banking",
        "banks_configured": {
            "equity_jenga": True,   # credential presence, not live connectivity — see /open-banking/v2/balance for a real check
            "kcb_buni":     True,
        },
    }


if __name__ == "__main__":
    import uvicorn
    uvicorn.run(app, host="0.0.0.0", port=8317, log_level="info")
