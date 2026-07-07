# senti_ml/business/payment_links_engine.py

import uuid, logging
from datetime import datetime, timezone, date
from typing import Optional
try:
    from platform.chronos import Chronos
except (ImportError, ModuleNotFoundError):
    try:
        from senti_ml.platform.chronos import Chronos
    except (ImportError, ModuleNotFoundError):
        from models.senti_ml.platform.chronos import Chronos
import asyncpg

logger = logging.getLogger("business.payment_links")


class PaymentLinksEngine:
    """
    Payment links management engine.
    Handles: payment link CRUD, transaction lifecycle, collection tracking,
    and automatic double-entry GL posting on payment completion.
    """

    def __init__(self, db: asyncpg.Pool):
        self.db = db

    async def create_payment_link(self, tenant_id: str, data: dict, created_by: Optional[str] = None) -> dict:
        link_id = str(uuid.uuid4())
        link_code = data.get("link_code") or f"pay_{uuid.uuid4().hex[:12]}"
        
        async with self.db.acquire() as conn:
            row = await conn.fetchrow(
                """INSERT INTO payment_links
                   (link_id, tenant_id, link_code, title, description, amount_type, amount,
                    minimum_amount, currency, allow_mpesa, allow_card, allow_bank,
                    expires_at, max_uses, gl_account_id, collect_name, collect_email,
                    collect_phone, collect_notes, success_url, created_by)
                   VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, $16, $17, $18, $19, $20, $21)
                   RETURNING link_id, link_code, title""",
                uuid.UUID(link_id), tenant_id, link_code,
                data.get("title", ""), data.get("description"),
                data.get("amount_type", "fixed"),
                float(data["amount"]) if data.get("amount") is not None else None,
                float(data["minimum_amount"]) if data.get("minimum_amount") is not None else None,
                data.get("currency", "KES"),
                data.get("allow_mpesa", True),
                data.get("allow_card", False),
                data.get("allow_bank", False),
                data.get("expires_at"),
                data.get("max_uses"),
                uuid.UUID(data["gl_account_id"]) if data.get("gl_account_id") else None,
                data.get("collect_name", True),
                data.get("collect_email", False),
                data.get("collect_phone", True),
                data.get("collect_notes", False),
                data.get("success_url"),
                uuid.UUID(created_by) if created_by else None,
            )
        return {
            "link_id": str(row["link_id"]),
            "link_code": row["link_code"],
            "title": row["title"],
        }

    async def get_payment_link_by_code(self, code: str) -> Optional[dict]:
        row = await self.db.fetchrow(
            "SELECT * FROM payment_links WHERE link_code = $1 AND is_active = TRUE",
            code,
        )
        return dict(row) if row else None

    async def list_payment_links(self, tenant_id: str) -> list[dict]:
        rows = await self.db.fetch(
            "SELECT * FROM payment_links WHERE tenant_id = $1 ORDER BY created_at DESC",
            tenant_id,
        )
        return [dict(r) for r in rows]

    async def deactivate_payment_link(self, tenant_id: str, link_id: str) -> dict:
        async with self.db.acquire() as conn:
            await conn.execute(
                "UPDATE payment_links SET is_active = FALSE WHERE link_id = $1 AND tenant_id = $2",
                uuid.UUID(link_id), tenant_id,
            )
        return {"link_id": link_id, "is_active": False}

    async def create_transaction(self, tenant_id: str, link_id: str, data: dict) -> dict:
        txn_id = str(uuid.uuid4())
        amount = float(data["amount"])
        
        async with self.db.acquire() as conn:
            # Check link exists and active
            link = await conn.fetchrow(
                "SELECT * FROM payment_links WHERE link_id = $1 AND tenant_id = $2 AND is_active = TRUE",
                uuid.UUID(link_id), tenant_id,
            )
            if not link:
                raise ValueError("Payment link not found or inactive")
            
            # Validate expiration and use limits
            if link["expires_at"] and link["expires_at"] < Chronos.utc_now():
                raise ValueError("Payment link has expired")
            if link["max_uses"] and link["current_uses"] >= link["max_uses"]:
                raise ValueError("Payment link usage limit reached")
            
            # Validate amount if fixed/minimum
            if link["amount_type"] == "fixed" and amount != float(link["amount"]):
                raise ValueError(f"Incorrect amount: expected {link['amount']}, got {amount}")
            if link["amount_type"] == "minimum" and link["minimum_amount"] and amount < float(link["minimum_amount"]):
                raise ValueError(f"Amount {amount} is below minimum {link['minimum_amount']}")

            row = await conn.fetchrow(
                """INSERT INTO payment_link_transactions
                   (txn_id, link_id, tenant_id, amount, currency, payer_name, payer_email,
                    payer_phone, notes, payment_method, status)
                   VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, 'pending')
                   RETURNING txn_id, status""",
                uuid.UUID(txn_id), uuid.UUID(link_id), tenant_id, amount,
                data.get("currency", "KES"), data.get("payer_name"), data.get("payer_email"),
                data.get("payer_phone"), data.get("notes"), data.get("payment_method", "mpesa"),
            )
        return {"txn_id": str(row["txn_id"]), "status": row["status"]}

    async def complete_transaction(self, tenant_id: str, txn_id: str, payment_method: str, ref_code: str) -> dict:
        async with self.db.acquire() as conn:
            async with conn.transaction():
                # Get transaction
                txn = await conn.fetchrow(
                    "SELECT * FROM payment_link_transactions WHERE txn_id = $1 AND tenant_id = $2",
                    uuid.UUID(txn_id), tenant_id,
                )
                if not txn:
                    raise ValueError("Transaction not found")
                if txn["status"] != "pending":
                    raise ValueError(f"Transaction already in status: {txn['status']}")

                # Get link
                link = await conn.fetchrow(
                    "SELECT * FROM payment_links WHERE link_id = $1",
                    txn["link_id"],
                )
                if not link:
                    raise ValueError("Associated payment link not found")

                # Update transaction
                await conn.execute(
                    """UPDATE payment_link_transactions
                       SET status = 'completed', completed_at = NOW(), mpesa_code = $1, payment_method = $2
                       WHERE txn_id = $3""",
                    ref_code, payment_method, uuid.UUID(txn_id),
                )

                # Update link totals & uses
                await conn.execute(
                    """UPDATE payment_links
                       SET current_uses = current_uses + 1,
                           total_collected = total_collected + $1
                       WHERE link_id = $2""",
                    txn["amount"], link["link_id"],
                )

                # GL Posting (if gl_account_id is configured)
                gl_journal_id = None
                if link["gl_account_id"]:
                    gl_journal_id = await self._post_payment_to_gl(conn, txn, link, ref_code)
                    if gl_journal_id:
                        await conn.execute(
                            "UPDATE payment_link_transactions SET gl_journal_id = $1 WHERE txn_id = $2",
                            uuid.UUID(gl_journal_id), uuid.UUID(txn_id),
                        )

        return {
            "txn_id": txn_id,
            "status": "completed",
            "gl_journal_id": gl_journal_id,
        }

    async def _post_payment_to_gl(self, conn, txn, link, ref_code: str) -> Optional[str]:
        try:
            journal_id = str(uuid.uuid4())
            tenant_id = txn["tenant_id"]
            amount = float(txn["amount"])

            # Find default cash/bank account (e.g. code '1000' or any cash/bank asset)
            bank_acct = await conn.fetchrow(
                "SELECT account_id FROM gl_accounts WHERE tenant_id = $1 AND code = '1000' LIMIT 1",
                tenant_id,
            )
            if not bank_acct:
                # fallback to any standard bank/cash asset account
                bank_acct = await conn.fetchrow(
                    "SELECT account_id FROM gl_accounts WHERE tenant_id = $1 AND account_type = 'asset' AND code LIKE '10%' LIMIT 1",
                    tenant_id,
                )
            if not bank_acct:
                logger.error(f"No asset bank/cash account found for tenant {tenant_id}")
                return None

            count = await conn.fetchval(
                "SELECT COUNT(*) FROM gl_journal_entries WHERE tenant_id = $1",
                tenant_id,
            )
            entry_number = f"PAY-{(count or 0) + 1:06d}"
            date_val = date.today()
            period = date_val.strftime("%Y-%m")

            # Insert journal entry
            await conn.execute(
                """INSERT INTO gl_journal_entries
                   (journal_id, tenant_id, entry_number, date, period, narration, reference, source, source_id, total_debit, total_credit, status, created_by)
                   VALUES ($1, $2, $3, $4, $5, $6, $7, 'payment_link', $8, $9, $9, 'posted', 'system')""",
                uuid.UUID(journal_id), tenant_id, entry_number, date_val, period,
                f"Payment via link: {link['title']} - Payer: {txn['payer_name'] or 'Anonymous'}",
                ref_code, str(txn["txn_id"]), amount,
            )

            # Debit Bank/Cash
            await conn.execute(
                """INSERT INTO gl_journal_lines
                   (line_id, journal_id, account_id, debit, credit, description, line_order)
                   VALUES ($1, $2, $3, $4, 0, $5, 1)""",
                uuid.uuid4(), uuid.UUID(journal_id), bank_acct["account_id"],
                amount, f"Received payment - {ref_code}",
            )
            await conn.execute(
                """INSERT INTO gl_account_balances (tenant_id, account_id, period, total_debit, total_credit, closing_balance)
                   VALUES ($1, $2, $3, $4, 0, $5)
                   ON CONFLICT (account_id, period) DO UPDATE SET
                       total_debit     = gl_account_balances.total_debit + EXCLUDED.total_debit,
                       closing_balance = gl_account_balances.closing_balance + EXCLUDED.total_debit,
                       updated_at      = NOW()""",
                tenant_id, bank_acct["account_id"], period, amount, amount,
            )

            # Credit GL Account defined on the Link
            await conn.execute(
                """INSERT INTO gl_journal_lines
                   (line_id, journal_id, account_id, debit, credit, description, line_order)
                   VALUES ($1, $2, $3, 0, $4, $5, 2)""",
                uuid.uuid4(), uuid.UUID(journal_id), link["gl_account_id"],
                amount, f"Revenue/Collection - {ref_code}",
            )
            await conn.execute(
                """INSERT INTO gl_account_balances (tenant_id, account_id, period, total_debit, total_credit, closing_balance)
                   VALUES ($1, $2, $3, 0, $4, $5)
                   ON CONFLICT (account_id, period) DO UPDATE SET
                       total_credit    = gl_account_balances.total_credit + EXCLUDED.total_credit,
                       closing_balance = gl_account_balances.closing_balance - EXCLUDED.total_credit,
                       updated_at      = NOW()""",
                tenant_id, link["gl_account_id"], period, amount, -amount,
            )

            return journal_id
        except Exception as e:
            logger.error(f"Payment Link GL posting failed: {e}")
            return None
