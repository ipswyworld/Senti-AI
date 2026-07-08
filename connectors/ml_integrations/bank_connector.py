# connectors/ml_integrations/bank_connector.py
# Abstract connector - every bank/open-banking integration implements this
# interface, mirroring connectors/ml_integrations/erp/base_connector.py's
# ERPConnector pattern: the rest of the platform calls these methods
# uniformly regardless of which bank is actually behind them.

from abc import ABC, abstractmethod
from dataclasses import dataclass
from typing import Optional
import logging

logger = logging.getLogger("bank_connector")


@dataclass
class BankConnectionConfig:
    connection_id: str
    tenant_id:     str
    bank_code:     str   # e.g. "equity_jenga", "kcb_buni"
    auth_type:     str   # "hmac", "oauth2", "api_key"
    base_url:      str
    api_key:       Optional[str] = None
    api_secret:    Optional[str] = None
    merchant_code: Optional[str] = None
    access_token:  Optional[str] = None


class BankConnector(ABC):
    """
    Abstract base for all bank / open-banking connectors. Every connector
    must implement all abstract methods below so the rest of the platform
    (the `banking.open_banking_balance`/`banking.open_banking_transactions`
    tools in core::tools::registry, reconciliation workers, etc.) can call
    any connected bank the same way, regardless of that bank's own API
    shape or auth scheme.
    """

    def __init__(self, config: BankConnectionConfig):
        self.config = config
        self.logger = logging.getLogger(f"bank.{config.bank_code}")

    # ── AUTH ─────────────────────────────────────────────────────

    @abstractmethod
    async def authenticate(self, credentials: dict) -> dict:
        """
        Establish whatever auth state this bank's API needs (a bearer
        token exchange, HMAC key registration, etc). Returns a dict
        describing the resulting auth state — shape is bank-specific,
        but must always include at minimum {"success": bool}.
        """
        pass

    @abstractmethod
    async def refresh_access_token(self) -> str:
        """
        Refresh an expired access token, for banks with a token-refresh
        auth model. Banks whose auth is per-request (e.g. HMAC signing,
        no session token to expire) should return an empty string and
        document that in their docstring, rather than raising — a caller
        checking "did the token change" should see nothing changed, not
        get an exception for a bank that never needed this.
        """
        pass

    @abstractmethod
    async def test_connection(self) -> bool:
        """Verify the connection is live and credentials are valid."""
        pass

    # ── READ OPERATIONS ────────────────────────────────────────────

    @abstractmethod
    async def get_account_balance(self, account_number: str, country_code: str = "KE") -> dict:
        pass

    @abstractmethod
    async def get_transactions(
        self, account_number: str, from_date: str, to_date: str,
        limit: int = 100, country_code: str = "KE",
    ) -> dict:
        """Full statement query over a date range."""
        pass

    @abstractmethod
    async def get_mini_statement(self, account_number: str, count: int = 10, country_code: str = "KE") -> dict:
        """Last N transactions — cheaper/faster than a full-range statement query for most banks."""
        pass

    @abstractmethod
    async def name_inquiry(self, account_number: str, bank_code: str, country_code: str = "KE") -> dict:
        """KYC-adjacent: resolve an account number to the account holder's registered name."""
        pass

    # ── WRITE OPERATIONS ───────────────────────────────────────────

    @abstractmethod
    async def send_money(
        self, from_account: str, to_account: str, to_bank_code: str,
        amount: float, currency: str = "KES", reference: Optional[str] = None,
        description: str = "", country_code: str = "KE",
    ) -> dict:
        pass

    @abstractmethod
    async def get_exchange_rate(self, from_currency: str, to_currency: str) -> dict:
        pass

    # ── HELPER — Kenya-specific context, shared across connectors ──

    def normalize_phone_ke(self, phone: str) -> str:
        """Normalize Kenya phone number to +254 format."""
        p = str(phone or "").replace(" ", "").replace("-", "")
        if p.startswith("0"):    return "+254" + p[1:]
        if p.startswith("254"):  return "+" + p
        if p.startswith("+254"): return p
        return p
