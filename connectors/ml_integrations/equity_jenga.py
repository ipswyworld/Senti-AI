# senti_ml/integrations/equity_jenga.py
# Equity Bank JENGA Open Banking API connector

import os, logging, hashlib, hmac, time, uuid
from datetime import datetime, timezone
from typing import Optional
try:
    from platform.chronos import Chronos
except (ImportError, ModuleNotFoundError):
    try:
        from senti_ml.platform.chronos import Chronos
    except (ImportError, ModuleNotFoundError):
        from models.senti_ml.platform.chronos import Chronos
import httpx
import asyncpg

try:
    from connectors.ml_integrations.bank_connector import BankConnector, BankConnectionConfig
except (ImportError, ModuleNotFoundError):
    from bank_connector import BankConnector, BankConnectionConfig

logger = logging.getLogger("integrations.jenga")

JENGA_BASE_URL    = os.getenv("JENGA_BASE_URL", "https://uat.jengahq.io")
JENGA_MERCHANT_ID = os.getenv("JENGA_MERCHANT_CODE", "")
JENGA_API_KEY     = os.getenv("JENGA_API_KEY", "")
JENGA_PRIVATE_KEY = os.getenv("JENGA_PRIVATE_KEY", "")


class EquityJengaConnector(BankConnector):
    """
    Equity Bank JENGA Open Banking API connector.
    Capabilities:
    - Account balance inquiry
    - Mini statement (last N transactions)
    - Account opening (sandbox)
    - Money transfer (Equity → Equity, Equity → MPESA)
    - Airtime purchase
    - Bill payment
    - KYC lookup (name inquiry)
    - Exchange rates

    Implements the BankConnector interface (connectors/ml_integrations/bank_connector.py).
    Constructor signature is unchanged from before BankConnector existed — every
    existing call site (`EquityJengaConnector(db)`, `EquityJengaConnector()`)
    keeps working exactly as-is; the BankConnectionConfig the ABC requires is
    built internally from the same env vars this connector already read.
    """

    def __init__(self, db: Optional[asyncpg.Pool] = None):
        config = BankConnectionConfig(
            connection_id="equity-jenga-default",
            tenant_id="*",
            bank_code="equity_jenga",
            auth_type="hmac",
            base_url=JENGA_BASE_URL,
            api_key=JENGA_API_KEY,
            api_secret=JENGA_PRIVATE_KEY,
            merchant_code=JENGA_MERCHANT_ID,
        )
        super().__init__(config)
        self.db     = db
        self.client = httpx.AsyncClient(timeout=30, base_url=JENGA_BASE_URL)

    def _signature(self, data: str) -> str:
        """Generate HMAC-SHA256 signature for JENGA API requests."""
        if not JENGA_PRIVATE_KEY:
            return "test-signature"
        sig = hmac.new(
            JENGA_PRIVATE_KEY.encode(), data.encode(), hashlib.sha256
        ).hexdigest()
        return sig

    def _headers(self, body: str = "") -> dict:
        timestamp = str(int(time.time() * 1000))
        return {
            "Api-Key":          JENGA_API_KEY,
            "Authorization":    f"Bearer {JENGA_API_KEY}",
            "Content-Type":     "application/json",
            "Request-Id":       str(uuid.uuid4()),
            "Timestamp":        timestamp,
            "Signature":        self._signature(f"{JENGA_MERCHANT_ID}{timestamp}"),
        }

    async def authenticate(self, credentials: dict) -> dict:
        """
        JENGA's auth here is per-request HMAC signing (see `_signature`),
        not a session-token exchange — there is nothing to "log in" to.
        This validates that the signing key is actually configured and
        does a live connectivity check, so callers get a clear answer
        about whether this connector is actually usable right now.
        """
        if not JENGA_API_KEY or not JENGA_PRIVATE_KEY:
            return {"success": False, "error": "JENGA_API_KEY / JENGA_PRIVATE_KEY not configured"}
        ok = await self.test_connection()
        return {"success": ok, "auth_type": "hmac"}

    async def refresh_access_token(self) -> str:
        """HMAC signing is computed fresh per request — there is no session
        token to refresh. Returns "" so a caller checking "did the token
        change" sees nothing changed, rather than raising for a connector
        that never needed a refreshable token in the first place."""
        return ""

    async def test_connection(self) -> bool:
        """Lightweight live check: an exchange-rate lookup that doesn't
        touch any specific customer account, so it's safe to call just to
        verify credentials/connectivity."""
        try:
            result = await self.get_exchange_rate("USD", "KES")
            return bool(result.get("success"))
        except Exception as e:
            logger.error(f"JENGA connection test failed: {e}")
            return False

    async def get_transactions(
        self, account_number: str, from_date: str, to_date: str,
        limit: int = 100, country_code: str = "KE",
    ) -> dict:
        """
        Full statement query over a date range. JENGA's mini-statement
        endpoint (`get_mini_statement`) only supports "last N transactions",
        not a date-range query — this is a thin wrapper documenting that
        limitation rather than a real range query, until/unless JENGA
        exposes a proper ranged-statement endpoint we can call instead.
        """
        result = await self.get_mini_statement(account_number, count=limit, country_code=country_code)
        if result.get("success"):
            result["from_date"] = from_date
            result["to_date"] = to_date
            result["note"] = "JENGA mini-statement only supports 'last N transactions', not true date-range filtering"
        return result

    async def get_account_balance(
        self, account_number: str, country_code: str = "KE"
    ) -> dict:
        """
        Query account balance for a given Equity Bank account.
        JENGA endpoint: GET /account/v1/accounts/balances
        """
        params = {
            "accountNumber": account_number,
            "countryCode":   country_code,
        }
        try:
            resp = await self.client.get(
                "/account/v1/accounts/balances",
                params=params,
                headers=self._headers(),
            )
            data = resp.json()
            if resp.status_code == 200:
                return {
                    "success":         True,
                    "account_number":  account_number,
                    "currency":        data.get("currency","KES"),
                    "current_balance": float(data.get("currentBalance", 0)),
                    "available_balance":float(data.get("availableBalance", 0)),
                    "blocked_amount":  float(data.get("blockedAmount", 0)),
                    "source":          "equity_jenga",
                }
            return {"success": False, "error": data.get("message","Unknown error")}
        except Exception as e:
            logger.error(f"JENGA balance error: {e}")
            return {"success": False, "error": str(e)}

    async def get_mini_statement(
        self,
        account_number: str,
        count:          int = 10,
        country_code:   str = "KE",
    ) -> dict:
        """
        Retrieve last N transactions for an Equity Bank account.
        JENGA endpoint: GET /account/v1/accounts/mini-statement
        """
        params = {
            "accountNumber": account_number,
            "countryCode":   country_code,
            "count":         count,
        }
        try:
            resp = await self.client.get(
                "/account/v1/accounts/mini-statement",
                params=params,
                headers=self._headers(),
            )
            data = resp.json()
            if resp.status_code == 200:
                txns = []
                for txn in data.get("transactions", []):
                    txns.append({
                        "date":        txn.get("date"),
                        "description": txn.get("description"),
                        "amount":      float(txn.get("amount", 0)),
                        "type":        txn.get("type",""),  # D=debit, C=credit
                        "balance":     float(txn.get("runningBalance", 0)),
                        "reference":   txn.get("reference"),
                    })
                return {
                    "success":        True,
                    "account_number": account_number,
                    "transactions":   txns,
                    "count":          len(txns),
                }
            return {"success": False, "error": data.get("message","Unknown error")}
        except Exception as e:
            logger.error(f"JENGA mini-statement error: {e}")
            return {"success": False, "error": str(e)}

    async def name_inquiry(
        self,
        account_number: str,
        bank_code:      str = "54",   # Equity Bank CBK code
        country_code:   str = "KE",
    ) -> dict:
        """
        KYC: Get account holder name for a bank account.
        JENGA endpoint: POST /transaction/v1/remittance/send/name-inquiry
        """
        payload = {
            "account": {
                "countryCode":   country_code,
                "name":          "",
                "bankCode":      bank_code,
                "accountNumber": account_number,
            },
        }
        try:
            resp = await self.client.post(
                "/transaction/v1/remittance/send/name-inquiry",
                json=payload,
                headers=self._headers(str(payload)),
            )
            data = resp.json()
            if resp.status_code == 200:
                return {
                    "success":        True,
                    "account_number": account_number,
                    "account_name":   data.get("content", {}).get("accountName",""),
                    "bank":           data.get("content", {}).get("bankName","Equity Bank"),
                }
            return {"success": False, "error": data.get("message","Name inquiry failed")}
        except Exception as e:
            logger.error(f"JENGA name inquiry error: {e}")
            return {"success": False, "error": str(e)}

    async def send_money(
        self,
        from_account:   str,
        to_account:     str,
        to_bank_code:   str,
        amount:         float,
        currency:       str = "KES",
        reference:      str = None,
        description:    str = "",
        country_code:   str = "KE",
    ) -> dict:
        """
        Send money from Equity account to another bank or M-Pesa.
        JENGA endpoint: POST /transaction/v1/remittance/send/intra-bank
        """
        transfer_ref = reference or str(uuid.uuid4())[:12].upper()

        payload = {
            "source": {
                "countryCode":   country_code,
                "name":          "Senti Business",
                "accountNumber": from_account,
            },
            "destination": {
                "type":          "bank",
                "countryCode":   country_code,
                "name":          "",
                "bankCode":      to_bank_code,
                "accountNumber": to_account,
            },
            "transfer": {
                "type":       "EFT",
                "amount":     str(amount),
                "currencyCode":currency,
                "reference":  transfer_ref,
                "date":       Chronos.utc_now().strftime("%Y-%m-%d"),
                "description":description,
            },
        }
        try:
            resp = await self.client.post(
                "/transaction/v1/remittance/send/intra-bank",
                json=payload,
                headers=self._headers(),
            )
            data = resp.json()
            if resp.status_code in (200, 201):
                return {
                    "success":   True,
                    "reference": transfer_ref,
                    "status":    data.get("content", {}).get("transactionStatus","PENDING"),
                    "jenga_ref": data.get("content", {}).get("transactionId"),
                }
            return {"success": False, "error": data.get("message","Transfer failed")}
        except Exception as e:
            logger.error(f"JENGA transfer error: {e}")
            return {"success": False, "error": str(e)}

    async def get_exchange_rate(
        self, from_currency: str, to_currency: str
    ) -> dict:
        """Get Equity Bank's exchange rate."""
        try:
            resp = await self.client.get(
                f"/transaction/v1/cross-border/query/exchange-rate",
                params={"fromCurrencyCode": from_currency, "toCurrencyCode": to_currency},
                headers=self._headers(),
            )
            data = resp.json()
            if resp.status_code == 200:
                content = data.get("content", {})
                return {
                    "success":      True,
                    "from":         from_currency,
                    "to":           to_currency,
                    "rate":         float(content.get("fxRateValue", 0)),
                    "source":       "equity_jenga",
                    "timestamp":    Chronos.utc_now().isoformat(),
                }
            return {"success": False, "error": data.get("message","Rate lookup failed")}
        except Exception as e:
            logger.error(f"JENGA exchange rate error: {e}")
            return {"success": False, "error": str(e)}

    async def sync_to_bank_import(
        self,
        tenant_id:      str,
        account_number: str,
        count:          int = 50,
    ) -> dict:
        """
        Pull recent transactions via JENGA and queue them for bank import worker processing.
        This bridges JENGA real-time data into the existing bank import pipeline.
        """
        stmt = await self.get_mini_statement(account_number, count)
        if not stmt["success"]:
            return stmt

        if not self.db:
            return {**stmt, "imported_to_pipeline": False}

        # Convert to bank import format and queue
        records_queued = 0
        async with self.db.acquire() as conn:
            for txn in stmt["transactions"]:
                try:
                    await conn.execute(
                        """INSERT INTO bank_transactions
                           (txn_id, tenant_id, source, account_number, date,
                            description, amount, transaction_type, balance, reference, status)
                           VALUES ($1,$2,'equity_jenga',$3,$4,$5,$6,$7,$8,$9,'pending_review')
                           ON CONFLICT DO NOTHING""",
                        str(uuid.uuid4()), tenant_id, account_number,
                        txn["date"], txn["description"],
                        txn["amount"],
                        "debit" if txn["type"] == "D" else "credit",
                        txn.get("balance"),
                        txn.get("reference"),
                    )
                    records_queued += 1
                except Exception as e:
                    logger.debug(f"Bank import insert skipped (likely duplicate): {e}")

        return {
            "success":             True,
            "transactions_fetched":len(stmt["transactions"]),
            "records_queued":      records_queued,
            "account_number":      account_number,
            "source":              "equity_jenga",
        }
