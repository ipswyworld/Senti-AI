# senti_ml/integrations/erp/connectors/zoho_books.py
# Zoho Books connector - Priority #1 for Kenya market

import os, hashlib, hmac, json, logging
from typing import Optional
import httpx
from ..base_connector import ERPConnector, ConnectionConfig

logger = logging.getLogger("erp.zoho")

ZOHO_ACCOUNTS_URL = "https://accounts.zoho.com"
ZOHO_BOOKS_URL    = "https://www.zohoapis.com/books/v3"


class ZohoBooksConnector(ERPConnector):
    """
    Zoho Books connector - optimized for Kenya.
    Auto-detects: KES currency, 16% VAT, M-Pesa payment references,
    KRA PIN fields, Kenya-specific chart of accounts.
    """

    CLIENT_ID     = os.getenv("ZOHO_CLIENT_ID", "")
    CLIENT_SECRET = os.getenv("ZOHO_CLIENT_SECRET", "")

    def _org_id(self) -> str:
        return self.config.erp_org_id or ""

    def _headers(self) -> dict:
        return {
            "Authorization": f"Zoho-oauthtoken {self.config.access_token}",
            "Content-Type":  "application/json",
        }

    @staticmethod
    def get_auth_url(redirect_uri: str, state: str) -> str:
        params = (
            f"response_type=code"
            f"&client_id={ZohoBooksConnector.CLIENT_ID}"
            f"&scope=ZohoBooks.fullaccess.all"
            f"&redirect_uri={redirect_uri}"
            f"&access_type=offline"
            f"&state={state}"
        )
        return f"{ZOHO_ACCOUNTS_URL}/oauth/v2/auth?{params}"

    async def authenticate(self, credentials: dict) -> dict:
        code         = credentials.get("code", "")
        redirect_uri = credentials.get("redirect_uri", "")
        async with httpx.AsyncClient(timeout=30) as client:
            resp = await client.post(
                f"{ZOHO_ACCOUNTS_URL}/oauth/v2/token",
                data={
                    "grant_type":    "authorization_code",
                    "client_id":     self.CLIENT_ID,
                    "client_secret": self.CLIENT_SECRET,
                    "redirect_uri":  redirect_uri,
                    "code":          code,
                },
            )
            return resp.json()

    async def refresh_access_token(self) -> str:
        async with httpx.AsyncClient(timeout=30) as client:
            resp = await client.post(
                f"{ZOHO_ACCOUNTS_URL}/oauth/v2/token",
                data={
                    "grant_type":    "refresh_token",
                    "client_id":     self.CLIENT_ID,
                    "client_secret": self.CLIENT_SECRET,
                    "refresh_token": self.config.refresh_token or "",
                },
            )
            data = resp.json()
            return data.get("access_token", "")

    async def test_connection(self) -> bool:
        async with httpx.AsyncClient(timeout=10) as client:
            resp = await client.get(
                f"{ZOHO_BOOKS_URL}/organizations",
                headers=self._headers(),
            )
            return resp.status_code == 200

    async def get_org_info(self) -> dict:
        async with httpx.AsyncClient(timeout=10) as client:
            resp = await client.get(
                f"{ZOHO_BOOKS_URL}/organizations",
                headers=self._headers(),
            )
            orgs = resp.json().get("organizations", [])
            if not orgs: return {}
            org = orgs[0]
            # Set the org ID if not already set
            if not self.config.erp_org_id:
                self.config.erp_org_id = str(org.get("organization_id", ""))
            return {
                "org_id":   org.get("organization_id"),
                "name":     org.get("name"),
                "currency": org.get("currency_code", "KES"),
                "timezone": org.get("time_zone", "Africa/Nairobi"),
                "country":  org.get("country_code", "KE"),
            }

    async def discover_schema(self) -> dict:
        """Return Zoho Books field structure for the mapping engine."""
        return {
            "customer": {
                "contact_name":  {"type": "string",  "label": "Contact Name",   "required": True},
                "contact_id":    {"type": "string",  "label": "Contact ID",     "required": False},
                "email":         {"type": "string",  "label": "Email",          "required": False},
                "phone":         {"type": "string",  "label": "Phone",          "required": False},
                "tax_id":        {"type": "string",  "label": "KRA PIN / Tax ID","required": False},
                "currency_id":   {"type": "string",  "label": "Currency",       "required": False},
                "outstanding_receivable_amount": {"type": "float", "label": "Balance", "required": False},
            },
            "invoice": {
                "invoice_number":{"type": "string",  "label": "Invoice Number", "required": True},
                "date":          {"type": "date",    "label": "Invoice Date",   "required": True},
                "due_date":      {"type": "date",    "label": "Due Date",       "required": False},
                "customer_name": {"type": "string",  "label": "Customer",       "required": True},
                "total":         {"type": "float",   "label": "Total",          "required": True},
                "balance":       {"type": "float",   "label": "Balance Due",    "required": False},
                "status":        {"type": "enum",    "label": "Status",         "values": ["draft","sent","paid","overdue","void"]},
                "currency_code": {"type": "string",  "label": "Currency",       "required": False},
            },
            "payment": {
                "payment_number": {"type": "string", "label": "Payment #",      "required": True},
                "date":           {"type": "date",   "label": "Payment Date",   "required": True},
                "amount":         {"type": "float",  "label": "Amount",         "required": True},
                "payment_mode":   {"type": "string", "label": "Payment Mode",   "required": True},
                "reference_number":{"type":"string", "label": "Reference",      "required": False},
                "description":    {"type": "string", "label": "Description",    "required": False},
            },
            "account": {
                "account_name":  {"type": "string",  "label": "Account Name",   "required": True},
                "account_type":  {"type": "string",  "label": "Account Type",   "required": True},
                "account_code":  {"type": "string",  "label": "Account Code",   "required": False},
                "currency_id":   {"type": "string",  "label": "Currency",       "required": False},
                "current_balance":{"type":"float",   "label": "Balance",        "required": False},
            },
        }

    async def fetch_customers(self, modified_since: str = None, page: int = 1) -> list[dict]:
        params = {"organization_id": self._org_id(), "page": page, "per_page": 200}
        if modified_since:
            params["last_modified_time"] = modified_since

        async with httpx.AsyncClient(timeout=30) as client:
            resp = await client.get(
                f"{ZOHO_BOOKS_URL}/contacts",
                headers=self._headers(),
                params=params,
            )
            contacts = resp.json().get("contacts", [])
            return [self._normalize_customer(c) for c in contacts]

    def _normalize_customer(self, c: dict) -> dict:
        return {
            "erp_id":        str(c.get("contact_id", "")),
            "name":          c.get("contact_name", ""),
            "email":         c.get("email"),
            "phone":         c.get("phone"),
            "tax_number":    c.get("tax_id"),    # KRA PIN
            "currency":      c.get("currency_code", "KES"),
            "balance":       float(c.get("outstanding_receivable_amount", 0)),
            "is_active":     c.get("status") == "active",
            "_raw":          c,
        }

    async def fetch_invoices(self, modified_since: str = None, page: int = 1) -> list[dict]:
        params = {"organization_id": self._org_id(), "page": page, "per_page": 200}
        if modified_since:
            params["last_modified_time"] = modified_since

        async with httpx.AsyncClient(timeout=30) as client:
            resp = await client.get(
                f"{ZOHO_BOOKS_URL}/invoices",
                headers=self._headers(),
                params=params,
            )
            invoices = resp.json().get("invoices", [])
            return [self._normalize_invoice(i) for i in invoices]

    def _normalize_invoice(self, i: dict) -> dict:
        return {
            "erp_id":         str(i.get("invoice_id", "")),
            "invoice_number": i.get("invoice_number"),
            "date":           i.get("date"),
            "due_date":       i.get("due_date"),
            "customer_name":  i.get("customer_name"),
            "customer_erp_id":str(i.get("customer_id", "")),
            "subtotal":       float(i.get("sub_total", 0)),
            "tax_amount":     float(i.get("tax_total", 0)),
            "total":          float(i.get("total", 0)),
            "balance":        float(i.get("balance", 0)),
            "amount_paid":    float(i.get("total", 0)) - float(i.get("balance", 0)),
            "currency":       i.get("currency_code", "KES"),
            "status":         i.get("status", "draft"),
            "line_items":     i.get("line_items", []),
            "_raw":           i,
        }

    async def fetch_payments(self, modified_since: str = None, page: int = 1) -> list[dict]:
        params = {"organization_id": self._org_id(), "page": page, "per_page": 200}
        if modified_since:
            params["last_modified_time"] = modified_since

        async with httpx.AsyncClient(timeout=30) as client:
            resp = await client.get(
                f"{ZOHO_BOOKS_URL}/customerpayments",
                headers=self._headers(),
                params=params,
            )
            payments = resp.json().get("customerpayments", [])
            return [self._normalize_payment(p) for p in payments]

    def _normalize_payment(self, p: dict) -> dict:
        ref  = p.get("reference_number", "")
        method = "mpesa" if self.detect_mpesa_reference(ref) else p.get("payment_mode", "bank").lower()
        return {
            "erp_id":         str(p.get("payment_id", "")),
            "amount":         float(p.get("amount", 0)),
            "date":           p.get("date"),
            "method":         method,
            "reference":      ref,
            "mpesa_receipt":  ref if method == "mpesa" else None,
            "currency":       p.get("currency_code", "KES"),
            "status":         "settled",
            "customer_erp_id":str(p.get("customer_id", "")),
            "_raw":           p,
        }

    async def fetch_accounts(self) -> list[dict]:
        async with httpx.AsyncClient(timeout=30) as client:
            resp = await client.get(
                f"{ZOHO_BOOKS_URL}/chartofaccounts",
                headers=self._headers(),
                params={"organization_id": self._org_id()},
            )
            accounts = resp.json().get("chartofaccounts", [])
            return [self._normalize_account(a) for a in accounts]

    def _normalize_account(self, a: dict) -> dict:
        return {
            "erp_id":       str(a.get("account_id", "")),
            "code":         a.get("account_code"),
            "name":         a.get("account_name"),
            "account_type": a.get("account_type", "").lower().replace(" ", "_"),
            "currency":     a.get("currency_code", "KES"),
            "balance":      float(a.get("balance", 0)),
            "is_active":    not a.get("is_system_account", False),
            "_raw":         a,
        }

    async def fetch_products(self) -> list[dict]:
        async with httpx.AsyncClient(timeout=30) as client:
            resp = await client.get(
                f"{ZOHO_BOOKS_URL}/items",
                headers=self._headers(),
                params={"organization_id": self._org_id()},
            )
            items = resp.json().get("items", [])
            return [{
                "erp_id":       str(i.get("item_id", "")),
                "sku":          i.get("sku"),
                "name":         i.get("name"),
                "description":  i.get("description"),
                "unit_price":   float(i.get("rate", 0)),
                "currency":     i.get("unit", "KES"),
                "tax_rate":     16.0,   # Kenya default
                "is_active":    i.get("status") == "active",
                "_raw":         i,
            } for i in items]

    # -- WRITE OPERATIONS ------------------------------------------

    async def push_customer(self, customer: dict) -> dict:
        payload = {
            "organization_id": self._org_id(),
            "contact_name":    customer.get("name"),
            "email":           customer.get("email"),
            "phone":           customer.get("phone"),
            "tax_id":          customer.get("tax_number"),
            "currency_id":     customer.get("currency", "KES"),
        }
        erp_id = customer.get("external_ids", {}).get("zoho")

        async with httpx.AsyncClient(timeout=30) as client:
            if erp_id:
                resp = await client.put(
                    f"{ZOHO_BOOKS_URL}/contacts/{erp_id}",
                    headers=self._headers(),
                    json=payload,
                )
            else:
                resp = await client.post(
                    f"{ZOHO_BOOKS_URL}/contacts",
                    headers=self._headers(),
                    json=payload,
                )
            data = resp.json()
            return {"erp_id": str(data.get("contact", {}).get("contact_id", "")), "raw": data}

    async def push_invoice(self, invoice: dict) -> dict:
        payload = {
            "organization_id": self._org_id(),
            "invoice_number":  invoice.get("invoice_number"),
            "date":            invoice.get("date"),
            "due_date":        invoice.get("due_date"),
            "customer_id":     invoice.get("external_ids", {}).get("zoho_customer"),
            "line_items":      invoice.get("line_items", []),
        }
        async with httpx.AsyncClient(timeout=30) as client:
            resp = await client.post(
                f"{ZOHO_BOOKS_URL}/invoices",
                headers=self._headers(),
                json=payload,
            )
            data = resp.json()
            return {"erp_id": str(data.get("invoice", {}).get("invoice_id", "")), "raw": data}

    async def push_payment(self, payment: dict) -> dict:
        payload = {
            "organization_id": self._org_id(),
            "customer_id":     payment.get("external_ids", {}).get("zoho_customer"),
            "payment_mode":    "cash" if payment.get("method") == "mpesa" else payment.get("method", "bank"),
            "amount":          payment.get("amount"),
            "date":            payment.get("date"),
            "reference_number":payment.get("mpesa_receipt") or payment.get("reference"),
            "description":     f"M-Pesa: {payment.get('mpesa_receipt')}" if payment.get("mpesa_receipt") else payment.get("notes", ""),
        }
        async with httpx.AsyncClient(timeout=30) as client:
            resp = await client.post(
                f"{ZOHO_BOOKS_URL}/customerpayments",
                headers=self._headers(),
                json=payload,
            )
            data = resp.json()
            return {"erp_id": str(data.get("payment", {}).get("payment_id", "")), "raw": data}

    async def push_journal_entry(self, entry: dict) -> dict:
        payload = {
            "organization_id": self._org_id(),
            "date":            entry.get("date"),
            "journal_date":    entry.get("date"),
            "notes":           entry.get("narration"),
            "line_items":      [
                {
                    "account_id": line.get("erp_account_id"),
                    "debit_or_credit": "debit" if line.get("debit", 0) > 0 else "credit",
                    "amount":     line.get("debit") or line.get("credit"),
                    "description":line.get("description"),
                }
                for line in entry.get("lines", [])
            ]
        }
        async with httpx.AsyncClient(timeout=30) as client:
            resp = await client.post(
                f"{ZOHO_BOOKS_URL}/journals",
                headers=self._headers(),
                json=payload,
            )
            data = resp.json()
            return {"erp_id": str(data.get("journal", {}).get("journal_id", "")), "raw": data}

    async def validate_webhook(self, payload: bytes, signature: str) -> bool:
        secret = self.config.__dict__.get("webhook_secret") or ""
        if not secret: return True   # No secret configured - trust all
        expected = hmac.new(secret.encode(), payload, hashlib.sha256).hexdigest()
        return hmac.compare_digest(expected, signature)

    async def parse_webhook(self, payload: dict) -> list[dict]:
        """Normalize Zoho Books webhook to internal events."""
        events = []
        event_type = payload.get("event_type", "")
        data       = payload.get("data", {})

        if "invoice" in event_type:
            invoice = data.get("invoice", {})
            events.append({
                "event_type":  "invoice.updated" if "updated" in event_type else "invoice.created",
                "entity_type": "invoice",
                "entity_id":   str(invoice.get("invoice_id", "")),
                "data":        self._normalize_invoice(invoice),
            })

        elif "payment" in event_type:
            payment = data.get("payment", {})
            events.append({
                "event_type":  "payment.received",
                "entity_type": "payment",
                "entity_id":   str(payment.get("payment_id", "")),
                "data":        self._normalize_payment(payment),
            })

        elif "contact" in event_type:
            contact = data.get("contact", {})
            events.append({
                "event_type":  "customer.updated",
                "entity_type": "customer",
                "entity_id":   str(contact.get("contact_id", "")),
                "data":        self._normalize_customer(contact),
            })

        return events
