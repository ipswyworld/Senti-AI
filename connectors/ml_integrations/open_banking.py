# connectors/ml_integrations/open_banking.py
# Open banking HTTP surface — routes requests to whichever BankConnector
# implementation matches the requested bank_code (connectors/ml_integrations/
# bank_connector.py). Mounted into models/senti_ml/bank_import/main.py,
# which is what actually serves this on port 8317 (see docker-compose.yml's
# `bank_import` service).
#
# Previously this file called the Equity JENGA API directly with no
# abstraction and was never mounted into any running app — confirmed via
# repo-wide search, `senti_ml.bank_import.main` (the module docker-compose's
# ENTRYPOINT_MODULE names) didn't exist at all, so the `bank_import`
# container would have crash-looped on `python -m uvicorn
# senti_ml.bank_import.main:app` had anyone tried to start it. Fixed as part
# of Track 1 Phase 2.9/4: this module is now genuinely multi-bank (routes on
# `bank_code`) and POST+JSON-body shaped to match how
# core::tools::executor::ToolExecutor calls Python tools.

import logging
from typing import Optional
from fastapi import APIRouter
from pydantic import BaseModel

try:
    from connectors.ml_integrations.equity_jenga import EquityJengaConnector
except (ImportError, ModuleNotFoundError):
    from equity_jenga import EquityJengaConnector

try:
    from connectors.ml_integrations.kcb_buni import KcbBuniConnector
except (ImportError, ModuleNotFoundError):
    from kcb_buni import KcbBuniConnector

try:
    from connectors.ml_integrations.investec_za import InvestecConnector
except (ImportError, ModuleNotFoundError):
    from investec_za import InvestecConnector

logger = logging.getLogger("open_banking")
router = APIRouter(prefix="/open-banking", tags=["Open Banking"])

# One shared connector instance per supported bank — cheap, stateless aside
# from an in-memory token cache each connector already manages internally.
# Track 3 Wave 3.4 adds Investec (South Africa) — the first non-Kenya
# BankConnector implementation.
_CONNECTORS = {
    "equity_jenga": EquityJengaConnector(),
    "kcb_buni":     KcbBuniConnector(),
    "investec_za":  InvestecConnector(),
}

DEFAULT_BANK_CODE = "equity_jenga"


def _connector_for(bank_code: Optional[str]):
    code = (bank_code or DEFAULT_BANK_CODE).lower()
    connector = _CONNECTORS.get(code)
    if connector is None:
        return None, {
            "success": False,
            "error": f"Unknown bank_code '{code}'. Supported: {list(_CONNECTORS.keys())}",
        }
    return connector, None


class BalanceRequest(BaseModel):
    account_number: str
    bank_code:      Optional[str] = DEFAULT_BANK_CODE
    country_code:   Optional[str] = "KE"


class TransactionsRequest(BaseModel):
    account_number: str
    from_date:      str
    to_date:        str
    bank_code:      Optional[str] = DEFAULT_BANK_CODE
    country_code:   Optional[str] = "KE"
    limit:          Optional[int] = 100


@router.post("/v2/balance")
async def get_account_balance_v2(body: BalanceRequest):
    """
    Multi-bank account balance lookup. Used by Senti AI tool
    `banking.open_banking_balance` (core::tools::registry) — this is the
    endpoint the Rust ToolExecutor POSTs to.
    """
    connector, err = _connector_for(body.bank_code)
    if err:
        return err
    try:
        return await connector.get_account_balance(body.account_number, body.country_code or "KE")
    except Exception as e:
        logger.error(f"open_banking balance error [{body.bank_code}]: {e}")
        return {"success": False, "error": str(e)}


@router.post("/v2/transactions")
async def get_account_transactions_v2(body: TransactionsRequest):
    """
    Multi-bank transaction history. Used by Senti AI tool
    `banking.open_banking_transactions`.
    """
    connector, err = _connector_for(body.bank_code)
    if err:
        return err
    try:
        return await connector.get_transactions(
            body.account_number, body.from_date, body.to_date,
            limit=body.limit or 100, country_code=body.country_code or "KE",
        )
    except Exception as e:
        logger.error(f"open_banking transactions error [{body.bank_code}]: {e}")
        return {"success": False, "error": str(e)}


# ── Legacy GET routes ─────────────────────────────────────────────
# Kept for any existing manual/browser callers; internally now delegate to
# the same BankConnector-backed logic above rather than a second parallel
# JENGA implementation.

@router.get("/account-balance/{account_id}")
async def get_account_balance(account_id: str, country_code: str = "KE"):
    connector = _CONNECTORS[DEFAULT_BANK_CODE]
    return await connector.get_account_balance(account_id, country_code)


@router.get("/transactions/{account_id}")
async def get_account_transactions(
    account_id:   str,
    country_code: str = "KE",
    from_date:    str = "2025-01-01",
    to_date:      str = "2025-12-31",
    limit:        int = 100,
):
    connector = _CONNECTORS[DEFAULT_BANK_CODE]
    return await connector.get_transactions(account_id, from_date, to_date, limit=limit, country_code=country_code)
