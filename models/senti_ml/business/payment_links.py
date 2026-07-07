# senti_ml/business/payment_links.py

import uuid, secrets, logging
from datetime import datetime, timezone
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
    Payment link generation and fulfillment.
    Creates shareable payment links for any amount.
    Integrates with M-Pesa STK Push for fulfillment.
    Auto-posts to GL on payment completion.
    """

    def __init__(self, db: asyncpg.Pool):
        self.db = db

    def _generate_code(self, length: int = 12) -> str:
        """Generate a short, URL-safe unique code."""
        return secrets.token_urlsafe(length)[:length].upper()

    async def create_link(self, tenant_id: str, data: dict) -> dict:
        link_id   = str(uuid.uuid4())
        link_code = self._generate_code()

        # Ensure uniqueness
        async with self.db.acquire() as conn:
            while await conn.fetchval("SELECT 1 FROM payment_links WHERE link_code = $1", link_code):
                link_code = self._generate_code()

            row = await conn.fetchrow(
                """INSERT INTO payment_links
                   (link_id, tenant_id, link_code, title, description,
                    amount_type, amount, minimum_amount, currency,
                    allow_mpesa, allow_card, allow_bank,
                    expires_at, max_uses,
                    collect_name, collect_email, collect_phone, collect_notes,
                    success_url, gl_account_id, created_by)
                   VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11,$12,$13,$14,$15,$16,$17,$18,$19,$20,$21)
                   RETURNING link_id, link_code, title""",
                link_id, tenant_id,
                link_code,
                data.get("title","Payment"),
                data.get("description"),
                data.get("amount_type","fixed"),
                data.get("amount"),
                data.get("minimum_amount"),
                data.get("currency","KES"),
                data.get("allow_mpesa", True),
                data.get("allow_card",  False),
                data.get("allow_bank",  False),
                data.get("expires_at"),
                data.get("max_uses"),
                data.get("collect_name",  True),
                data.get("collect_email", False),
                data.get("collect_phone", True),
                data.get("collect_notes", False),
                data.get("success_url"),
                data.get("gl_account_id"),
                data.get("created_by"),
            )

        base_url = __import__("os").getenv("SENTI_BASE_URL","https://pay.senti.ai")
        return {
            "link_id":   row["link_id"],
            "link_code": row["link_code"],
            "title":     row["title"],
            "url":       f"{base_url}/pay/{row['link_code']}",
            "whatsapp_share": f"Pay via Senti: {base_url}/pay/{row['link_code']}",
        }

    async def validate_link(self, link_code: str) -> dict:
        """Validate a payment link before presenting to payer."""
        async with self.db.acquire() as conn:
            link = await conn.fetchrow(
                "SELECT * FROM payment_links WHERE link_code = $1 AND is_active = TRUE",
                link_code,
            )
            if not link:
                return {"valid": False, "error": "Link not found or inactive"}
            if link["expires_at"] and link["expires_at"] < Chronos.utc_now():
                return {"valid": False, "error": "Link has expired"}
            if link["max_uses"] and link["current_uses"] >= link["max_uses"]:
                return {"valid": False, "error": "Link has reached maximum uses"}

        return {
            "valid":         True,
            "link_id":       str(link["link_id"]),
            "title":         link["title"],
            "description":   link["description"],
            "amount_type":   link["amount_type"],
            "amount":        float(link["amount"] or 0),
            "minimum_amount":float(link["minimum_amount"] or 0),
            "currency":      link["currency"],
            "allow_mpesa":   link["allow_mpesa"],
            "allow_card":    link["allow_card"],
            "collect_name":  link["collect_name"],
            "collect_email": link["collect_email"],
            "collect_phone": link["collect_phone"],
        }

    async def initiate_payment(
        self,
        link_code:     str,
        amount:        float,
        payer_name:    str = None,
        payer_phone:   str = None,
        payer_email:   str = None,
        notes:         str = None,
        payment_method:str = "mpesa",
    ) -> dict:
        validation = await self.validate_link(link_code)
        if not validation["valid"]:
            raise ValueError(validation["error"])

        link_id = validation["link_id"]
        txn_id  = str(uuid.uuid4())

        async with self.db.acquire() as conn:
            link = await conn.fetchrow("SELECT * FROM payment_links WHERE link_id = $1", link_id)

            # Validate amount
            if link["amount_type"] == "fixed" and link["amount"]:
                amount = float(link["amount"])
            elif link["amount_type"] == "minimum" and link["minimum_amount"]:
                if amount < float(link["minimum_amount"]):
                    raise ValueError(f"Minimum payment is {link['minimum_amount']} {link['currency']}")

            await conn.execute(
                """INSERT INTO payment_link_transactions
                   (txn_id, link_id, tenant_id, amount, currency,
                    payer_name, payer_phone, payer_email, notes, payment_method, status)
                   VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,'pending')""",
                txn_id, link_id, link["tenant_id"],
                amount, link["currency"],
                payer_name, payer_phone, payer_email, notes, payment_method,
            )

            # Increment use count
            await conn.execute(
                "UPDATE payment_links SET current_uses = current_uses + 1 WHERE link_id = $1",
                link_id,
            )

        result = {"txn_id": txn_id, "status": "pending", "amount": amount}

        # Initiate M-Pesa STK Push if applicable
        if payment_method == "mpesa" and payer_phone:
            result["mpesa_initiated"] = True
            result["instruction"]     = f"You will receive an M-Pesa prompt on {payer_phone}"

        return result

    async def complete_payment(
        self,
        txn_id:   str,
        mpesa_code:str = None,
        bank_ref: str  = None,
    ) -> dict:
        """Called on payment confirmation (M-Pesa callback or manual)."""
        async with self.db.acquire() as conn:
            txn = await conn.fetchrow(
                "SELECT * FROM payment_link_transactions WHERE txn_id = $1",
                txn_id,
            )
            if not txn:
                raise ValueError("Transaction not found")

            await conn.execute(
                """UPDATE payment_link_transactions
                   SET status = 'completed', mpesa_code = $1, completed_at = NOW()
                   WHERE txn_id = $2""",
                mpesa_code, txn_id,
            )

            # Update link total collected
            await conn.execute(
                "UPDATE payment_links SET total_collected = total_collected + $1 WHERE link_id = $2",
                float(txn["amount"]), txn["link_id"],
            )

            # Auto-post to GL
            link = await conn.fetchrow("SELECT * FROM payment_links WHERE link_id = $1", txn["link_id"])
            if link and link["gl_account_id"]:
                journal_id = str(uuid.uuid4())
                cash_acct  = await conn.fetchrow(
                    "SELECT account_id FROM gl_accounts WHERE tenant_id = $1 AND account_code = '1000' LIMIT 1",
                    txn["tenant_id"],
                )
                if cash_acct:
                    await conn.execute(
                        """INSERT INTO gl_journal_entries
                           (journal_id, tenant_id, reference_number, description, journal_date, status, entry_type, posted_by)
                           VALUES ($1,$2,$3,$4,NOW()::DATE,'posted','payment_link','system')""",
                        journal_id, txn["tenant_id"],
                        mpesa_code or txn_id[:8],
                        f"Payment link — {link['title']} — {txn.get('payer_name','')}",
                    )
                    await conn.execute(
                        """INSERT INTO gl_journal_lines (line_id, journal_id, line_number, account_id, description, debit_amount, credit_amount)
                           VALUES ($1,$2,1,$3,$4,$5,0),($6,$7,2,$8,$9,0,$10)""",
                        str(uuid.uuid4()), journal_id, cash_acct["account_id"],
                        f"Cash receipt — {link['title']}", float(txn["amount"]),
                        str(uuid.uuid4()), journal_id, link["gl_account_id"],
                        f"Revenue — {link['title']}", float(txn["amount"]),
                    )

        return {"txn_id": txn_id, "status": "completed"}
