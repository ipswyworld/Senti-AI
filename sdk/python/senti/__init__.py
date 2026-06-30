from __future__ import annotations
import hashlib
import hmac
import time
from dataclasses import dataclass
from typing import Optional
import httpx

BASE_URL = "https://api.senti.ai/v2"


class SentiError(Exception):
    def __init__(self, status_code: int, code: str, message: str):
        super().__init__(message)
        self.status_code = status_code
        self.code = code


@dataclass
class PAYEResult:
    gross_salary: float
    taxable_income: float
    paye_tax: float
    nssf: float
    sha: float
    housing_levy: float
    net_salary: float
    effective_rate: float
    tax_band: str


@dataclass
class EMIResult:
    principal: float
    monthly_rate: float
    emi: float
    total_payment: float
    total_interest: float
    schedule: list[dict] = None


@dataclass
class CurrencyResult:
    from_ccy: str
    to_ccy: str
    amount: float
    converted: float
    rate: float
    source: str


class SentiClient:
    def __init__(self, api_key: str, base_url: str = BASE_URL, timeout: int = 30):
        if not api_key:
            raise ValueError("api_key is required")
        self._key     = api_key
        self._base    = base_url
        self._timeout = timeout

    def _headers(self) -> dict:
        return {
            "Authorization": f"Bearer {self._key}",
            "Content-Type":  "application/json",
            "X-Senti-SDK":   "python/2.0.0",
        }

    def _post(self, path: str, body: dict) -> dict:
        with httpx.Client(timeout=self._timeout) as c:
            r = c.post(f"{self._base}{path}", json=body, headers=self._headers())
        if r.is_error:
            err = r.json()
            raise SentiError(r.status_code, err.get("code", "API_ERROR"), err.get("message", ""))
        return r.json()["data"]

    def _get(self, path: str) -> dict:
        with httpx.Client(timeout=self._timeout) as c:
            r = c.get(f"{self._base}{path}", headers=self._headers())
        if r.is_error:
            err = r.json()
            raise SentiError(r.status_code, err.get("code", "API_ERROR"), err.get("message", ""))
        return r.json()["data"]

    # ── Finance ──────────────────────────────────────
    def paye(self, gross_salary: float, period: str = "monthly") -> PAYEResult:
        d = self._post("/financial/paye", {"gross_salary": gross_salary, "period": period})
        return PAYEResult(**{k: d[k] for k in PAYEResult.__dataclass_fields__})

    def emi(self, principal: float, annual_rate: float, months: int,
            include_schedule: bool = False) -> EMIResult:
        d = self._post("/financial/emi", {
            "principal": principal,
            "annual_rate": annual_rate,
            "months": months,
            "include_schedule": include_schedule,
        })
        return EMIResult(
            principal=d["principal"],
            monthly_rate=d["monthly_rate"],
            emi=d["emi"],
            total_payment=d["total_payment"],
            total_interest=d["total_interest"],
            schedule=d.get("schedule"),
        )

    def par(self, overdue: float, portfolio: float) -> dict:
        return self._post("/financial/par", {"overdue_amount": overdue, "total_portfolio": portfolio})

    def vat(self, amount: float, inclusive: bool = False) -> dict:
        return self._post("/financial/vat", {"amount": amount, "inclusive": inclusive})

    def tot(self, annual_revenue: float) -> dict:
        return self._post("/financial/tot", {"annual_revenue": annual_revenue})

    # ── Currency ─────────────────────────────────────
    def convert(self, amount: float, from_ccy: str, to_ccy: str) -> CurrencyResult:
        d = self._post("/currency/convert", {"amount": amount, "from_ccy": from_ccy, "to_ccy": to_ccy})
        return CurrencyResult(
            from_ccy=d["from"],
            to_ccy=d["to"],
            amount=d["amount"],
            converted=d["converted"],
            rate=d["rate"],
            source=d["source"],
        )

    def rates(self, base: str = "KES") -> dict:
        return self._get(f"/currency/rates?base={base}")

    # ── AI ────────────────────────────────────────────
    def query(self, message: str, conversation_id: Optional[str] = None) -> dict:
        return self._post("/personal/process", {"query": message, "conversation_id": conversation_id})

    # ── Payments ─────────────────────────────────────
    def stk_push(self, phone: str, amount: int, account_ref: str, description: str = "") -> dict:
        return self._post("/payments/stk_push", {
            "phone_number": phone,
            "amount": amount,
            "account_ref": account_ref,
            "description": description,
        })

    # ── Webhooks ─────────────────────────────────────
    @staticmethod
    def verify_webhook(payload: str, signature: str, secret: str) -> bool:
        parts = dict(p.split("=", 1) for p in signature.split(",") if "=" in p)
        ts, expected = parts.get("t"), parts.get("v1")
        if not ts or not expected:
            return False
        if abs(int(time.time()) - int(ts)) > 300:
            return False
        computed = hmac.new(secret.encode(), f"{ts}.{payload}".encode(), hashlib.sha256).hexdigest()
        return hmac.compare_digest(computed, expected)


def create_client(api_key: str, **kwargs) -> SentiClient:
    return SentiClient(api_key, **kwargs)
