# senti_ml/integrations/open_banking.py
# Open banking connector - Equity Bank JENGA API (Kenya)
# Other African open banking APIs added as they become available

import os, logging
import httpx
from fastapi import APIRouter
from dotenv import load_dotenv

load_dotenv()

JENGA_BASE_URL  = os.getenv("JENGA_BASE_URL",  "https://sandbox.jengahq.io")
JENGA_API_KEY   = os.getenv("JENGA_API_KEY",   "")
JENGA_MERCHANT  = os.getenv("JENGA_MERCHANT_CODE", "")

logger = logging.getLogger("open_banking")
router = APIRouter(prefix="/open-banking", tags=["Open Banking"])


async def get_jenga_token() -> str:
    """Get JENGA API bearer token."""
    async with httpx.AsyncClient(timeout=15) as client:
        resp = await client.post(
            f"{JENGA_BASE_URL}/authentication/api/v3/authenticate/merchant",
            json={
                "merchantCode": JENGA_MERCHANT,
                "consumerSecret": JENGA_API_KEY,
            },
        )
        return resp.json().get("accessToken", "")


@router.get("/account-balance/{account_id}")
async def get_account_balance(account_id: str, country_code: str = "KE"):
    """
    Get account balance via Equity JENGA API.
    Available for Equity Bank Kenya account holders.
    """
    if not JENGA_API_KEY:
        return {"error": "Equity JENGA API not configured"}

    token = await get_jenga_token()
    if not token:
        return {"error": "JENGA authentication failed"}

    async with httpx.AsyncClient(timeout=15) as client:
        resp = await client.get(
            f"{JENGA_BASE_URL}/account/v2/accounts/balances/{country_code}/{account_id}",
            headers={
                "Authorization": f"Bearer {token}",
                "Content-Type":  "application/json",
            },
        )
        data = resp.json()
        return {
            "source":        "jenga_equity",
            "account_id":    account_id,
            "balance":       data.get("balances", [{}])[0].get("amount"),
            "currency":      data.get("balances", [{}])[0].get("currency", "KES"),
            "account_name":  data.get("accountName"),
            "account_number":data.get("accountNumber"),
            "raw":           data,
        }


@router.get("/transactions/{account_id}")
async def get_account_transactions(
    account_id:   str,
    country_code: str = "KE",
    from_date:    str = "2025-01-01",
    to_date:      str = "2025-12-31",
    limit:        int = 100,
):
    """Get transaction history via Equity JENGA API."""
    if not JENGA_API_KEY:
        return {"error": "Equity JENGA API not configured", "transactions": []}

    token = await get_jenga_token()
    if not token:
        return {"error": "JENGA authentication failed", "transactions": []}

    async with httpx.AsyncClient(timeout=15) as client:
        resp = await client.get(
            f"{JENGA_BASE_URL}/account/v2/accounts/transactions/{country_code}/{account_id}/{from_date}/{to_date}",
            headers={"Authorization": f"Bearer {token}", "Content-Type": "application/json"},
            params={"limit": limit},
        )
        data = resp.json()
        raw_txns = data.get("transactions", [])
        normalized = [{
            "date":        t.get("date"),
            "description": t.get("description", ""),
            "amount":      float(t.get("amount", 0)),
            "type":        "credit" if t.get("type", "").lower() == "credit" else "debit",
            "balance":     float(t.get("runningBalance", 0)),
            "reference":   t.get("reference"),
            "channel":     "bank",
            "source":      "jenga_equity",
        } for t in raw_txns]
        return {
            "account_id":   account_id,
            "source":       "jenga_equity",
            "transactions": normalized,
            "count":        len(normalized),
        }
