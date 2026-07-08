# connectors/ml_integrations/kcb_buni.py
# KCB Bank "Buni" Open Banking API connector — second bank connector
# alongside Equity JENGA (see equity_jenga.py), implementing the shared
# BankConnector interface (connectors/ml_integrations/bank_connector.py).
#
# KCB Buni (buni.kcbgroup.com, sandbox at sandbox.buni.kcbgroup.com) is a
# self-service WSO2 API Manager developer portal with a live sandbox —
# closest in maturity to Equity JENGA of the Kenyan bank APIs available.
# This connector is structured for real integration (OAuth2 client-credentials
# against KCB's WSO2 token endpoint, the request/response shapes WSO2-fronted
# banking APIs conventionally use) but has NOT been validated against a real
# KCB Buni sandbox account — no credentials exist for this yet. Every method
# fails with a clear, specific "credentials not configured" error rather than
# a confusing generic one until KCB_BUNI_CONSUMER_KEY/SECRET are actually
# obtained (register at https://buni.kcbgroup.com) and added to the
# environment. Endpoint paths below are a reasonable structural placeholder
# based on common WSO2-fronted banking API conventions — they should be
# verified/corrected against KCB's actual API documentation once sandbox
# access is granted, not assumed correct as committed here.

import os, logging, time
from typing import Optional
import httpx
import asyncpg

try:
    from connectors.ml_integrations.bank_connector import BankConnector, BankConnectionConfig
except (ImportError, ModuleNotFoundError):
    from bank_connector import BankConnector, BankConnectionConfig

logger = logging.getLogger("integrations.kcb_buni")

KCB_BUNI_BASE_URL      = os.getenv("KCB_BUNI_BASE_URL", "https://sandbox.buni.kcbgroup.com")
KCB_BUNI_CONSUMER_KEY  = os.getenv("KCB_BUNI_CONSUMER_KEY", "")
KCB_BUNI_CONSUMER_SECRET = os.getenv("KCB_BUNI_CONSUMER_SECRET", "")


class KcbBuniConnector(BankConnector):
    """
    KCB Buni connector. Auth model: OAuth2 client-credentials grant against
    KCB's WSO2 token endpoint (typical for WSO2 API Manager-fronted APIs),
    unlike Equity JENGA's per-request HMAC signing — the two connectors
    have genuinely different auth models, which is exactly why
    `BankConnector.refresh_access_token()` is allowed to be a no-op for
    HMAC-style connectors but does real work here.
    """

    def __init__(self, db: Optional[asyncpg.Pool] = None):
        config = BankConnectionConfig(
            connection_id="kcb-buni-default",
            tenant_id="*",
            bank_code="kcb_buni",
            auth_type="oauth2",
            base_url=KCB_BUNI_BASE_URL,
            api_key=KCB_BUNI_CONSUMER_KEY,
            api_secret=KCB_BUNI_CONSUMER_SECRET,
        )
        super().__init__(config)
        self.db = db
        self.client = httpx.AsyncClient(timeout=30, base_url=KCB_BUNI_BASE_URL)
        self._access_token: Optional[str] = None
        self._token_expires_at: float = 0.0

    def _credentials_configured(self) -> bool:
        return bool(KCB_BUNI_CONSUMER_KEY and KCB_BUNI_CONSUMER_SECRET)

    def _not_configured_error(self) -> dict:
        return {
            "success": False,
            "error": "KCB Buni credentials not configured — set KCB_BUNI_CONSUMER_KEY and "
                     "KCB_BUNI_CONSUMER_SECRET (register for sandbox access at https://buni.kcbgroup.com)",
        }

    async def authenticate(self, credentials: dict) -> dict:
        if not self._credentials_configured():
            return self._not_configured_error()
        try:
            # WSO2 API Manager convention: OAuth2 client-credentials grant.
            # Exact token endpoint path to be confirmed against KCB's actual
            # API docs — this is the conventional WSO2 default.
            resp = await self.client.post(
                "/token",
                data={"grant_type": "client_credentials"},
                auth=(KCB_BUNI_CONSUMER_KEY, KCB_BUNI_CONSUMER_SECRET),
            )
            if resp.status_code != 200:
                return {"success": False, "error": f"KCB Buni auth failed: HTTP {resp.status_code}"}
            data = resp.json()
            self._access_token = data.get("access_token")
            expires_in = int(data.get("expires_in", 3600))
            self._token_expires_at = time.time() + expires_in
            return {"success": bool(self._access_token), "auth_type": "oauth2", "expires_in": expires_in}
        except Exception as e:
            logger.error(f"KCB Buni authentication error: {e}")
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
            logger.error(f"KCB Buni connection test failed: {e}")
            return False

    def _auth_headers(self, token: Optional[str]) -> dict:
        return {"Authorization": f"Bearer {token}", "Content-Type": "application/json"}

    async def get_account_balance(self, account_number: str, country_code: str = "KE") -> dict:
        if not self._credentials_configured():
            return self._not_configured_error()
        token = await self._ensure_token()
        if not token:
            return {"success": False, "error": "KCB Buni authentication failed"}
        try:
            resp = await self.client.get(
                f"/account/v1/accounts/balance/{account_number}",
                headers=self._auth_headers(token),
            )
            data = resp.json()
            if resp.status_code == 200:
                return {
                    "success": True,
                    "account_number": account_number,
                    "currency": data.get("currency", "KES"),
                    "current_balance": float(data.get("currentBalance", 0)),
                    "available_balance": float(data.get("availableBalance", 0)),
                    "source": "kcb_buni",
                }
            return {"success": False, "error": data.get("message", "Unknown error")}
        except Exception as e:
            logger.error(f"KCB Buni balance error: {e}")
            return {"success": False, "error": str(e)}

    async def get_transactions(
        self, account_number: str, from_date: str, to_date: str,
        limit: int = 100, country_code: str = "KE",
    ) -> dict:
        if not self._credentials_configured():
            return self._not_configured_error()
        token = await self._ensure_token()
        if not token:
            return {"success": False, "error": "KCB Buni authentication failed"}
        try:
            resp = await self.client.get(
                f"/account/v1/accounts/transactions/{account_number}",
                params={"fromDate": from_date, "toDate": to_date, "limit": limit},
                headers=self._auth_headers(token),
            )
            data = resp.json()
            if resp.status_code == 200:
                txns = [{
                    "date": t.get("date"),
                    "description": t.get("description", ""),
                    "amount": float(t.get("amount", 0)),
                    "type": "credit" if str(t.get("type", "")).lower() == "credit" else "debit",
                    "balance": float(t.get("runningBalance", 0)),
                    "reference": t.get("reference"),
                } for t in data.get("transactions", [])]
                return {"success": True, "account_number": account_number, "transactions": txns, "count": len(txns)}
            return {"success": False, "error": data.get("message", "Unknown error")}
        except Exception as e:
            logger.error(f"KCB Buni transactions error: {e}")
            return {"success": False, "error": str(e)}

    async def get_mini_statement(self, account_number: str, count: int = 10, country_code: str = "KE") -> dict:
        # KCB Buni's API surface (per publicly available docs) centers on the
        # date-range transactions endpoint rather than a separate "last N"
        # endpoint the way JENGA has one — reuse get_transactions with a wide
        # date window rather than guessing at a distinct endpoint that may
        # not exist. Adjust once real API docs confirm whether one does.
        return await self.get_transactions(account_number, "2020-01-01", "2099-12-31", limit=count, country_code=country_code)

    async def name_inquiry(self, account_number: str, bank_code: str, country_code: str = "KE") -> dict:
        if not self._credentials_configured():
            return self._not_configured_error()
        token = await self._ensure_token()
        if not token:
            return {"success": False, "error": "KCB Buni authentication failed"}
        try:
            resp = await self.client.post(
                "/account/v1/accounts/name-inquiry",
                json={"accountNumber": account_number, "bankCode": bank_code, "countryCode": country_code},
                headers=self._auth_headers(token),
            )
            data = resp.json()
            if resp.status_code == 200:
                return {
                    "success": True, "account_number": account_number,
                    "account_name": data.get("accountName", ""), "bank": "KCB Bank",
                }
            return {"success": False, "error": data.get("message", "Name inquiry failed")}
        except Exception as e:
            logger.error(f"KCB Buni name inquiry error: {e}")
            return {"success": False, "error": str(e)}

    async def send_money(
        self, from_account: str, to_account: str, to_bank_code: str,
        amount: float, currency: str = "KES", reference: Optional[str] = None,
        description: str = "", country_code: str = "KE",
    ) -> dict:
        if not self._credentials_configured():
            return self._not_configured_error()
        token = await self._ensure_token()
        if not token:
            return {"success": False, "error": "KCB Buni authentication failed"}
        import uuid as _uuid
        transfer_ref = reference or str(_uuid.uuid4())[:12].upper()
        try:
            resp = await self.client.post(
                "/transaction/v1/transfer",
                json={
                    "sourceAccount": from_account,
                    "destinationAccount": to_account,
                    "destinationBankCode": to_bank_code,
                    "amount": str(amount),
                    "currency": currency,
                    "reference": transfer_ref,
                    "description": description,
                    "countryCode": country_code,
                },
                headers=self._auth_headers(token),
            )
            data = resp.json()
            if resp.status_code in (200, 201):
                return {
                    "success": True, "reference": transfer_ref,
                    "status": data.get("status", "PENDING"), "kcb_ref": data.get("transactionId"),
                }
            return {"success": False, "error": data.get("message", "Transfer failed")}
        except Exception as e:
            logger.error(f"KCB Buni transfer error: {e}")
            return {"success": False, "error": str(e)}

    async def get_exchange_rate(self, from_currency: str, to_currency: str) -> dict:
        if not self._credentials_configured():
            return self._not_configured_error()
        token = await self._ensure_token()
        if not token:
            return {"success": False, "error": "KCB Buni authentication failed"}
        try:
            resp = await self.client.get(
                "/treasury/v1/exchange-rate",
                params={"from": from_currency, "to": to_currency},
                headers=self._auth_headers(token),
            )
            data = resp.json()
            if resp.status_code == 200:
                return {
                    "success": True, "from": from_currency, "to": to_currency,
                    "rate": float(data.get("rate", 0)), "source": "kcb_buni",
                }
            return {"success": False, "error": data.get("message", "Rate lookup failed")}
        except Exception as e:
            logger.error(f"KCB Buni exchange rate error: {e}")
            return {"success": False, "error": str(e)}
