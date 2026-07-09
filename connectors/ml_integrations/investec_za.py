# connectors/ml_integrations/investec_za.py
#
# Track 3 Wave 3.4: first non-Kenya BankConnector implementation —
# Investec (South Africa) Programmable Banking API, implementing the
# shared BankConnector interface (connectors/ml_integrations/bank_connector.py),
# alongside Equity JENGA and KCB Buni (both Kenya).
#
# Investec's Programmable Banking API (developer.investec.com) is a real,
# publicly documented API-first offering with a live sandbox — the same
# "OAuth2 client-credentials against a token endpoint" auth model as KCB
# Buni, not Equity JENGA's HMAC signing. Structured for real integration
# (the token endpoint, account/balance/transaction/transfer endpoint
# shapes below reflect Investec's publicly documented API), but — same
# honest caveat as kcb_buni.py — has NOT been validated against a live
# Investec sandbox account in this repo; no credentials exist for this
# yet. Every method fails with a clear "credentials not configured" error
# until INVESTEC_CLIENT_ID/SECRET/API_KEY are obtained (register at
# https://developer.investec.com) and added to the environment. Verify
# exact endpoint paths against Investec's current API reference before
# relying on this for a real payment.

import os, logging, time
from typing import Optional
import httpx
import asyncpg

try:
    from connectors.ml_integrations.bank_connector import BankConnector, BankConnectionConfig
except (ImportError, ModuleNotFoundError):
    from bank_connector import BankConnector, BankConnectionConfig

logger = logging.getLogger("integrations.investec_za")

INVESTEC_BASE_URL     = os.getenv("INVESTEC_BASE_URL", "https://openapisandbox.investec.com")
INVESTEC_CLIENT_ID    = os.getenv("INVESTEC_CLIENT_ID", "")
INVESTEC_CLIENT_SECRET = os.getenv("INVESTEC_CLIENT_SECRET", "")
INVESTEC_API_KEY       = os.getenv("INVESTEC_API_KEY", "")


class InvestecConnector(BankConnector):
    """
    Investec (South Africa) Programmable Banking connector. Auth model:
    OAuth2 client-credentials grant, requiring both a client id/secret
    pair AND a separate x-api-key header (Investec's specific
    combination, distinct from KCB Buni's client-credentials-only model)
    — this is the one real auth-shape difference worth calling out
    between the two OAuth2-based connectors.
    """

    def __init__(self, db: Optional[asyncpg.Pool] = None):
        config = BankConnectionConfig(
            connection_id="investec-za-default",
            tenant_id="*",
            bank_code="investec_za",
            auth_type="oauth2",
            base_url=INVESTEC_BASE_URL,
            api_key=INVESTEC_API_KEY,
            api_secret=INVESTEC_CLIENT_SECRET,
        )
        super().__init__(config)
        self.db = db
        self.client = httpx.AsyncClient(timeout=30, base_url=INVESTEC_BASE_URL)
        self._access_token: Optional[str] = None
        self._token_expires_at: float = 0.0

    def _credentials_configured(self) -> bool:
        return bool(INVESTEC_CLIENT_ID and INVESTEC_CLIENT_SECRET and INVESTEC_API_KEY)

    def _not_configured_error(self) -> dict:
        return {
            "success": False,
            "error": "Investec credentials not configured — set INVESTEC_CLIENT_ID, "
                     "INVESTEC_CLIENT_SECRET, and INVESTEC_API_KEY (register for sandbox "
                     "access at https://developer.investec.com)",
        }

    async def authenticate(self, credentials: dict) -> dict:
        if not self._credentials_configured():
            return self._not_configured_error()
        try:
            resp = await self.client.post(
                "/identity/v2/oauth2/token",
                data={"grant_type": "client_credentials"},
                headers={"x-api-key": INVESTEC_API_KEY},
                auth=(INVESTEC_CLIENT_ID, INVESTEC_CLIENT_SECRET),
            )
            if resp.status_code != 200:
                return {"success": False, "error": f"Investec auth failed: HTTP {resp.status_code}"}
            data = resp.json()
            self._access_token = data.get("access_token")
            expires_in = int(data.get("expires_in", 1799))
            self._token_expires_at = time.time() + expires_in
            return {"success": bool(self._access_token), "auth_type": "oauth2", "expires_in": expires_in}
        except Exception as e:
            logger.error(f"Investec authentication error: {e}")
            return {"success": False, "error": str(e)}

    async def refresh_access_token(self) -> str:
        if not self._credentials_configured():
            return ""
        result = await self.authenticate({})
        return self._access_token or "" if result.get("success") else ""

    async def _ensure_token(self) -> Optional[str]:
        if not self._access_token or time.time() >= self._token_expires_at - 30:
            await self.authenticate({})
        return self._access_token

    async def test_connection(self) -> bool:
        if not self._credentials_configured():
            return False
        try:
            result = await self.authenticate({})
            return bool(result.get("success"))
        except Exception as e:
            logger.error(f"Investec connection test failed: {e}")
            return False

    def _auth_headers(self, token: Optional[str]) -> dict:
        return {"Authorization": f"Bearer {token}", "x-api-key": INVESTEC_API_KEY, "Content-Type": "application/json"}

    async def get_account_balance(self, account_number: str, country_code: str = "ZA") -> dict:
        if not self._credentials_configured():
            return self._not_configured_error()
        token = await self._ensure_token()
        if not token:
            return {"success": False, "error": "Investec authentication failed"}
        try:
            resp = await self.client.get(
                f"/za/pb/v1/accounts/{account_number}/balance",
                headers=self._auth_headers(token),
            )
            data = resp.json()
            if resp.status_code == 200:
                d = data.get("data", {})
                return {
                    "success": True,
                    "account_number": account_number,
                    "currency": d.get("currency", "ZAR"),
                    "current_balance": float(d.get("currentBalance", 0)),
                    "available_balance": float(d.get("availableBalance", 0)),
                    "source": "investec_za",
                }
            return {"success": False, "error": data.get("message", "Unknown error")}
        except Exception as e:
            logger.error(f"Investec balance error: {e}")
            return {"success": False, "error": str(e)}

    async def get_transactions(
        self, account_number: str, from_date: str, to_date: str,
        limit: int = 100, country_code: str = "ZA",
    ) -> dict:
        if not self._credentials_configured():
            return self._not_configured_error()
        token = await self._ensure_token()
        if not token:
            return {"success": False, "error": "Investec authentication failed"}
        try:
            resp = await self.client.get(
                f"/za/pb/v1/accounts/{account_number}/transactions",
                params={"fromDate": from_date, "toDate": to_date},
                headers=self._auth_headers(token),
            )
            data = resp.json()
            if resp.status_code == 200:
                txns = [{
                    "date": t.get("transactionDate"),
                    "description": t.get("description", ""),
                    "amount": float(t.get("amount", 0)),
                    "type": "credit" if str(t.get("type", "")).lower() == "credit" else "debit",
                    "balance": float(t.get("runningBalance", 0)) if t.get("runningBalance") is not None else None,
                    "reference": t.get("postingDate"),
                } for t in data.get("data", {}).get("transactions", [])][:limit]
                return {"success": True, "account_number": account_number, "transactions": txns, "count": len(txns)}
            return {"success": False, "error": data.get("message", "Unknown error")}
        except Exception as e:
            logger.error(f"Investec transactions error: {e}")
            return {"success": False, "error": str(e)}

    async def get_mini_statement(self, account_number: str, count: int = 10, country_code: str = "ZA") -> dict:
        # Same reasoning as KcbBuniConnector.get_mini_statement: Investec's
        # public API surface centers on the date-range transactions
        # endpoint, not a distinct "last N" endpoint — reuse
        # get_transactions with a wide window instead of guessing at one.
        return await self.get_transactions(account_number, "2020-01-01", "2099-12-31", limit=count, country_code=country_code)

    async def name_inquiry(self, account_number: str, bank_code: str, country_code: str = "ZA") -> dict:
        # South Africa's interbank account-verification rail is PayShap/
        # the banks' shared account-verification service, not something
        # Investec's Programmable Banking API exposes directly for
        # third-party accounts (it's scoped to the caller's own Investec
        # accounts) — unlike JENGA/Buni's name-inquiry endpoints, this is
        # a genuine capability gap in this specific bank's public API,
        # not a placeholder skipped out of laziness.
        return {
            "success": False,
            "error": "Investec's Programmable Banking API does not expose third-party account "
                     "name inquiry — that requires South Africa's interbank PayShap/account "
                     "verification service, a separate integration not built here.",
        }

    async def send_money(
        self, from_account: str, to_account: str, to_bank_code: str,
        amount: float, currency: str = "ZAR", reference: Optional[str] = None,
        description: str = "", country_code: str = "ZA",
    ) -> dict:
        if not self._credentials_configured():
            return self._not_configured_error()
        token = await self._ensure_token()
        if not token:
            return {"success": False, "error": "Investec authentication failed"}
        import uuid as _uuid
        transfer_ref = reference or str(_uuid.uuid4())[:12].upper()
        try:
            resp = await self.client.post(
                f"/za/pb/v1/accounts/{from_account}/transfermultiple",
                json={
                    "transferList": [{
                        "beneficiaryAccountId": to_account,
                        "amount": str(amount),
                        "myReference": transfer_ref,
                        "theirReference": description or transfer_ref,
                    }],
                },
                headers=self._auth_headers(token),
            )
            data = resp.json()
            if resp.status_code in (200, 201):
                return {
                    "success": True, "reference": transfer_ref,
                    "status": data.get("data", {}).get("TransferResponses", [{}])[0].get("Status", "PENDING"),
                    "investec_ref": data.get("data", {}).get("TransferResponses", [{}])[0].get("PaymentReferenceNumber"),
                }
            return {"success": False, "error": data.get("message", "Transfer failed")}
        except Exception as e:
            logger.error(f"Investec transfer error: {e}")
            return {"success": False, "error": str(e)}

    async def get_exchange_rate(self, from_currency: str, to_currency: str) -> dict:
        # Investec's Programmable Banking API has no public FX-rate
        # endpoint — Senti's own currency_worker.py (brain/shujaa/
        # ml_workers/currency_worker.py, Track 3 Wave 3.3) is the actual
        # FX source of truth across this whole platform; a bank connector
        # deferring to it rather than each connector inventing its own
        # rate source is the right shape, not a gap.
        return {
            "success": False,
            "error": "Investec's API has no FX rate endpoint — use currency_worker's "
                     "/currency/convert instead (core/api's adapters::currency_client on the "
                     "Rust side).",
        }
