# senti_ml/integrations/erp/base_connector.py
# Abstract connector - every ERP implements this interface

from abc import ABC, abstractmethod
from dataclasses import dataclass
from typing import Optional
import logging


logger = logging.getLogger("erp_connector")


@dataclass
class ConnectionConfig:
    connection_id:   str
    tenant_id:       str
    erp_type:        str
    auth_type:       str
    access_token:    Optional[str]
    refresh_token:   Optional[str]
    api_key:         Optional[str]
    erp_org_id:      Optional[str]
    sync_modules:    list
    conflict_strategy: str  = "manual_review"
    source_of_truth:   str  = "erp"


class ERPConnector(ABC):
    """
    Abstract base for all ERP connectors.
    Every connector must implement all abstract methods.
    The engine calls these uniformly regardless of ERP type.
    """

    def __init__(self, config: ConnectionConfig):
        self.config = config
        self.logger = logging.getLogger(f"erp.{config.erp_type}")

    # ── AUTH ─────────────────────────────────────────────────────

    @abstractmethod
    async def authenticate(self, credentials: dict) -> dict:
        """Exchange credentials for access tokens. Returns token dict."""
        pass

    @abstractmethod
    async def refresh_access_token(self) -> str:
        """Refresh expired access token. Returns new access token."""
        pass

    @abstractmethod
    async def test_connection(self) -> bool:
        """Verify the connection is live and credentials are valid."""
        pass

    # ── DISCOVERY ────────────────────────────────────────────────

    @abstractmethod
    async def discover_schema(self) -> dict:
        """
        Introspect the ERP's data structure.
        Returns field names, types, and relationships for the mapping engine.
        """
        pass

    @abstractmethod
    async def get_org_info(self) -> dict:
        """Get organization name, currency, timezone, registration info."""
        pass

    # ── READ OPERATIONS ───────────────────────────────────────────

    @abstractmethod
    async def fetch_customers(self, modified_since: str = None, page: int = 1) -> list[dict]:
        pass

    @abstractmethod
    async def fetch_invoices(self, modified_since: str = None, page: int = 1) -> list[dict]:
        pass

    @abstractmethod
    async def fetch_payments(self, modified_since: str = None, page: int = 1) -> list[dict]:
        pass

    @abstractmethod
    async def fetch_accounts(self) -> list[dict]:
        pass

    @abstractmethod
    async def fetch_products(self) -> list[dict]:
        pass

    # ── WRITE OPERATIONS ──────────────────────────────────────────

    @abstractmethod
    async def push_customer(self, customer: dict) -> dict:
        """Create or update a customer in the ERP. Returns ERP-assigned ID."""
        pass

    @abstractmethod
    async def push_invoice(self, invoice: dict) -> dict:
        """Create or update an invoice in the ERP."""
        pass

    @abstractmethod
    async def push_payment(self, payment: dict) -> dict:
        """Record a payment in the ERP."""
        pass

    @abstractmethod
    async def push_journal_entry(self, entry: dict) -> dict:
        """Post a journal entry to the ERP."""
        pass

    # ── WEBHOOK HANDLING ──────────────────────────────────────────

    @abstractmethod
    async def validate_webhook(self, payload: bytes, signature: str) -> bool:
        """Verify the webhook came from the ERP (HMAC or token check)."""
        pass

    @abstractmethod
    async def parse_webhook(self, payload: dict) -> list[dict]:
        """
        Parse an ERP webhook payload into a list of normalized events.
        Each event: {event_type, entity_type, entity_id, data}
        """
        pass

    # ── HELPER - Kenya-specific context ──────────────────────────

    def detect_mpesa_reference(self, text: str) -> bool:
        """Detect if a payment reference is an M-Pesa receipt."""
        import re
        return bool(re.match(r'^[A-Z0-9]{10,12}$', str(text or "").strip()))

    def normalize_phone_ke(self, phone: str) -> str:
        """Normalize Kenya phone number to +254 format."""
        p = str(phone or "").replace(" ", "").replace("-", "")
        if p.startswith("0"):    return "+254" + p[1:]
        if p.startswith("254"):  return "+" + p
        if p.startswith("+254"): return p
        return p
