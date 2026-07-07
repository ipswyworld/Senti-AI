# NOTE: Naive time call here. Refactor to use Senti centralized platform clock when migrating to Rust.
# senti_ml/platform/sandbox.py
# Sandbox environment management — fully isolated from production

import uuid, secrets, logging
from datetime import datetime, timezone, timedelta
from typing import Optional
try:
    from platform.chronos import Chronos
except (ImportError, ModuleNotFoundError):
    try:
        from senti_ml.platform.chronos import Chronos
    except (ImportError, ModuleNotFoundError):
        from models.senti_ml.platform.chronos import Chronos
import asyncpg

logger = logging.getLogger("platform.sandbox")

SANDBOX_TEST_CARDS = [
    {"number":"4111111111111111","expiry":"12/26","cvv":"123","type":"visa","result":"success"},
    {"number":"4000000000000002","expiry":"12/26","cvv":"123","type":"visa","result":"decline"},
]

SANDBOX_MPESA_NUMBERS = {
    "254708374149":"success",
    "254711111111":"timeout",
    "254722222222":"insufficient_funds",
}


class SandboxEngine:
    """
    Sandbox environment management.
    Creates isolated test environments per tenant.
    Provides test credentials, simulated M-Pesa responses,
    automatic data reset, and sandboxed API keys.
    """

    def __init__(self, db: asyncpg.Pool):
        self.db = db

    async def provision_sandbox(
        self,
        parent_tenant_id: str,
        requested_by:     str,
    ) -> dict:
        sandbox_tenant_id = f"sandbox_{parent_tenant_id}"
        sandbox_id        = str(uuid.uuid4())
        test_api_key      = f"senti_test_{secrets.token_urlsafe(32)}"

        async with self.db.acquire() as conn:
            # Check if sandbox already exists
            existing = await conn.fetchrow(
                "SELECT * FROM sandbox_environments WHERE parent_tenant_id = $1",
                parent_tenant_id,
            )
            if existing:
                return {
                    "sandbox_id":       str(existing["sandbox_id"]),
                    "sandbox_tenant_id":existing["tenant_id"],
                    "test_api_key":     existing["test_api_key"],
                    "status":           existing["status"],
                    "message":          "Sandbox already exists",
                }

            # Create sandbox tenant
            await conn.execute(
                """INSERT INTO tenants (tenant_id, name, tier, status, country)
                   VALUES ($1, $2, (SELECT tier FROM tenants WHERE tenant_id = $3), 'active', 'KE')
                   ON CONFLICT DO NOTHING""",
                sandbox_tenant_id, f"[SANDBOX] {parent_tenant_id}", parent_tenant_id,
            )

            # Create sandbox environment record
            next_reset = Chronos.utc_now() + timedelta(days=30)
            await conn.execute(
                """INSERT INTO sandbox_environments
                   (sandbox_id, tenant_id, parent_tenant_id, test_api_key, next_reset_at)
                   VALUES ($1, $2, $3, $4, $5)""",
                sandbox_id, sandbox_tenant_id, parent_tenant_id, test_api_key, next_reset,
            )

        return {
            "sandbox_id":       sandbox_id,
            "sandbox_tenant_id":sandbox_tenant_id,
            "test_api_key":     test_api_key,
            "status":           "active",
            "mpesa_shortcode":  "174379",
            "test_cards":       SANDBOX_TEST_CARDS,
            "test_mpesa_numbers":SANDBOX_MPESA_NUMBERS,
            "notes": [
                "All transactions are simulated — no real money moves",
                "M-Pesa callbacks use Safaricom sandbox environment",
                "Sandbox data auto-resets every 30 days",
                "Use test API key in Authorization header: Bearer senti_test_...",
            ],
        }

    async def simulate_mpesa_callback(
        self,
        sandbox_tenant_id:str,
        phone:            str,
        amount:           float,
        reference:        str,
    ) -> dict:
        """Simulate an M-Pesa callback for testing."""
        result_code = SANDBOX_MPESA_NUMBERS.get(phone.lstrip("+").lstrip("0"), "success")

        if result_code == "success":
            receipt = f"TEST{secrets.token_hex(5).upper()}"
            return {
                "MerchantRequestID":  str(uuid.uuid4()),
                "CheckoutRequestID":  str(uuid.uuid4()),
                "ResultCode":         0,
                "ResultDesc":         "The service request is processed successfully.",
                "CallbackMetadata": {
                    "Item": [
                        {"Name":"Amount",              "Value":amount},
                        {"Name":"MpesaReceiptNumber",  "Value":receipt},
                        {"Name":"TransactionDate",     "Value":Chronos.user_now("Africa/Nairobi").strftime("%Y%m%d%H%M%S")},
                        {"Name":"PhoneNumber",         "Value":phone},
                    ],
                },
            }
        elif result_code == "timeout":
            return {"ResultCode":1037,"ResultDesc":"DS timeout user cannot be reached"}
        else:
            return {"ResultCode":1032,"ResultDesc":"Request cancelled by user"}

    async def reset_sandbox(self, parent_tenant_id: str) -> dict:
        """Reset all sandbox data while preserving the environment config."""
        sandbox_tenant_id = f"sandbox_{parent_tenant_id}"

        async with self.db.acquire() as conn:
            # Clear transaction data only — preserve config
            tables_to_clear = [
                "payment_link_transactions","mpesa_transactions",
                "gl_journal_lines","gl_journal_entries","gl_account_balances",
                "expense_claims","expense_line_items",
                "supplier_invoices","supplier_payments",
                "pos_transactions","pos_sessions",
                "user_sessions",
            ]
            for table in tables_to_clear:
                await conn.execute(
                    f"DELETE FROM {table} WHERE tenant_id = $1",
                    sandbox_tenant_id,
                )

            await conn.execute(
                """UPDATE sandbox_environments
                   SET last_reset_at = NOW(), next_reset_at = NOW() + INTERVAL '30 days'
                   WHERE parent_tenant_id = $1""",
                parent_tenant_id,
            )

        return {
            "reset": True,
            "sandbox_tenant_id":  sandbox_tenant_id,
            "next_reset_at": (Chronos.utc_now() + timedelta(days=30)).isoformat(),
        }

    async def get_sandbox_status(self, parent_tenant_id: str) -> dict:
        async with self.db.acquire() as conn:
            sb = await conn.fetchrow(
                "SELECT * FROM sandbox_environments WHERE parent_tenant_id = $1",
                parent_tenant_id,
            )
            if not sb:
                return {"exists": False}

            days_until_reset = (sb["next_reset_at"] - Chronos.utc_now()).days

        return {
            "exists":            True,
            "sandbox_id":        str(sb["sandbox_id"]),
            "status":            sb["status"],
            "test_api_key":      sb["test_api_key"],
            "days_until_reset":  max(0, days_until_reset),
            "mpesa_shortcode":   sb["mpesa_shortcode"],
        }
