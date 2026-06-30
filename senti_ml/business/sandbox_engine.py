# senti_ml/business/sandbox_engine.py

import uuid, logging
from datetime import datetime, timezone
from typing import Optional
import asyncpg

logger = logging.getLogger("business.sandbox")


class SandboxEngine:
    """
    Sandbox environment isolation engine.
    Handles: sandbox creation, test API key generation, custom chart-of-accounts seeding,
    and safe reset of sandbox transactional data with strict validation guards.
    """

    def __init__(self, db: asyncpg.Pool):
        self.db = db

    async def create_sandbox(
        self,
        parent_tenant_id: str,
        name: str = "Sandbox",
        data_mode: str = "isolated",
    ) -> dict:
        sandbox_tenant_id = f"sb_{parent_tenant_id}"
        test_api_key = f"sk_test_{uuid.uuid4().hex}"
        
        async with self.db.acquire() as conn:
            async with conn.transaction():
                # Check if sandbox already exists
                existing = await conn.fetchrow(
                    "SELECT * FROM sandbox_environments WHERE tenant_id = $1",
                    sandbox_tenant_id,
                )
                if existing:
                    return {
                        "sandbox_id": str(existing["sandbox_id"]),
                        "tenant_id": existing["tenant_id"],
                        "test_api_key": existing["test_api_key"],
                        "status": existing["status"],
                    }

                sandbox_id = str(uuid.uuid4())
                await conn.execute(
                    """INSERT INTO sandbox_environments
                       (sandbox_id, tenant_id, parent_tenant_id, name, status, data_mode, test_api_key)
                       VALUES ($1, $2, $3, $4, 'active', $5, $6)""",
                    uuid.UUID(sandbox_id), sandbox_tenant_id, parent_tenant_id,
                    name, data_mode, test_api_key,
                )

                # Clone parent tenant's GL accounts if they exist, otherwise insert default ones
                has_parent_accts = await conn.fetchval(
                    "SELECT COUNT(*) FROM gl_accounts WHERE tenant_id = $1",
                    parent_tenant_id,
                )
                if has_parent_accts and has_parent_accts > 0:
                    await conn.execute(
                        """INSERT INTO gl_accounts
                           (account_id, tenant_id, code, name, account_type, account_subtype, normal_balance, is_system, currency)
                           SELECT gen_random_uuid(), $1, code, name, account_type, account_subtype, normal_balance, is_system, currency
                           FROM gl_accounts WHERE tenant_id = $2
                           ON CONFLICT DO NOTHING""",
                        sandbox_tenant_id, parent_tenant_id,
                    )
                else:
                    # Seed default system accounts
                    defaults = [
                        ("1000", "Cash and Bank", "asset", "debit"),
                        ("1600", "Input VAT", "asset", "debit"),
                        ("2100", "Accrued Payables", "liability", "credit"),
                        ("5000", "Purchases / Cost of Sales", "expense", "debit"),
                        ("6000", "Default Operating Expense", "expense", "debit"),
                    ]
                    for code, acct_name, acct_type, balance in defaults:
                        await conn.execute(
                            """INSERT INTO gl_accounts
                               (account_id, tenant_id, code, name, account_type, normal_balance, is_system, currency)
                               VALUES (gen_random_uuid(), $1, $2, $3, $4, $5, TRUE, 'KES')
                               ON CONFLICT DO NOTHING""",
                            sandbox_tenant_id, code, acct_name, acct_type, balance,
                        )

        return {
            "sandbox_id": sandbox_id,
            "tenant_id": sandbox_tenant_id,
            "test_api_key": test_api_key,
            "status": "active",
        }

    async def get_sandbox(self, tenant_id: str) -> Optional[dict]:
        row = await self.db.fetchrow(
            "SELECT * FROM sandbox_environments WHERE tenant_id = $1",
            tenant_id,
        )
        return dict(row) if row else None

    async def reset_sandbox(self, tenant_id: str) -> dict:
        # Strict validation guard: sandbox tenants must be prefixed with 'sb_' and registered
        if not tenant_id.startswith("sb_"):
            raise ValueError("Access Denied: Reset operation is restricted to sandbox environments.")

        async with self.db.acquire() as conn:
            # Confirm sandbox registration
            sandbox = await conn.fetchrow(
                "SELECT sandbox_id FROM sandbox_environments WHERE tenant_id = $1",
                tenant_id,
            )
            if not sandbox:
                raise ValueError("Sandbox environment not found.")

            async with conn.transaction():
                # Delete transactional ledger entries
                await conn.execute(
                    """DELETE FROM gl_journal_lines
                       WHERE journal_id IN (SELECT journal_id FROM gl_journal_entries WHERE tenant_id = $1)""",
                    tenant_id,
                )
                await conn.execute("DELETE FROM gl_journal_entries WHERE tenant_id = $1", tenant_id)
                await conn.execute("DELETE FROM gl_account_balances WHERE tenant_id = $1", tenant_id)

                # Delete business engine records
                await conn.execute("DELETE FROM budget_lines WHERE budget_id IN (SELECT budget_id FROM budgets WHERE tenant_id = $1)", tenant_id)
                await conn.execute("DELETE FROM budgets WHERE tenant_id = $1", tenant_id)
                await conn.execute("DELETE FROM supplier_payments WHERE tenant_id = $1", tenant_id)
                await conn.execute("DELETE FROM supplier_invoices WHERE tenant_id = $1", tenant_id)
                await conn.execute("DELETE FROM suppliers WHERE tenant_id = $1", tenant_id)
                await conn.execute("DELETE FROM payment_link_transactions WHERE tenant_id = $1", tenant_id)
                await conn.execute("DELETE FROM payment_links WHERE tenant_id = $1", tenant_id)
                await conn.execute("DELETE FROM ocr_documents WHERE tenant_id = $1", tenant_id)
                await conn.execute("DELETE FROM expense_line_items WHERE claim_id IN (SELECT claim_id FROM expense_claims WHERE tenant_id = $1)", tenant_id)
                await conn.execute("DELETE FROM expense_claims WHERE tenant_id = $1", tenant_id)
                await conn.execute("DELETE FROM webhook_simulator_events WHERE tenant_id = $1", tenant_id)

                # Update sandbox metadata
                await conn.execute(
                    """UPDATE sandbox_environments
                       SET last_reset_at = NOW(), next_reset_at = NOW() + INTERVAL '30 days'
                       WHERE tenant_id = $1""",
                    tenant_id,
                )

        return {"tenant_id": tenant_id, "reset": True}
