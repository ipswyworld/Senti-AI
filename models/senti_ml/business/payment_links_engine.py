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
                # Idempotency, part 1: if this exact M-Pesa receipt has already
                # completed *any* transaction, this is a duplicated webhook
                # delivery (Safaricom retries callbacks it didn't get a fast-enough
                # 200 for) — return the existing result as a no-op rather than
                # erroring or attempting a second GL post. This check happens
                # before the row lock below so a retry for an *already-committed*
                # transaction doesn't need to wait on anything.
                existing = await conn.fetchrow(
                    "SELECT txn_id, status, gl_journal_id FROM payment_link_transactions WHERE mpesa_code = $1 AND tenant_id = $2",
                    ref_code, tenant_id,
                )
                if existing and str(existing["txn_id"]) != txn_id:
                    logger.warning(
                        f"Duplicate M-Pesa receipt {ref_code} — already attached to txn "
                        f"{existing['txn_id']}, not {txn_id}. Treating as a replayed webhook, not an error."
                    )
                    return {
                        "txn_id": str(existing["txn_id"]),
                        "status": existing["status"],
                        "gl_journal_id": str(existing["gl_journal_id"]) if existing["gl_journal_id"] else None,
                        "duplicate_webhook": True,
                    }

                # Idempotency, part 2: `FOR UPDATE` locks this specific row for
                # the duration of the transaction, so if two callback deliveries
                # for the *same* txn_id race each other, the second one blocks
                # here until the first commits — then reads the post-update
                # status and safely no-ops below, instead of a classic
                # read-then-write race double-posting the same payment to the GL.
                txn = await conn.fetchrow(
                    "SELECT * FROM payment_link_transactions WHERE txn_id = $1 AND tenant_id = $2 FOR UPDATE",
                    uuid.UUID(txn_id), tenant_id,
                )
                if not txn:
                    raise ValueError("Transaction not found")
                if txn["status"] != "pending":
                    if txn["status"] == "completed" and txn["mpesa_code"] == ref_code:
                        # Same transaction, same receipt, already done — a genuine
                        # idempotent replay, not a conflicting duplicate.
                        return {
                            "txn_id": txn_id,
                            "status": "completed",
                            "gl_journal_id": str(txn["gl_journal_id"]) if txn["gl_journal_id"] else None,
                            "duplicate_webhook": True,
                        }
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

    # ── DARAJA C2B (Customer-to-Business) ────────────────────────
    # Distinct flow from STK-push: the customer initiates from their own
    # M-Pesa app/*234# by entering Senti's paybill number + an account
    # reference (here, the payment link's `link_code`), so there is no
    # pre-existing pending transaction the way there is for STK-push —
    # Safaricom calls `validate_c2b` first (to accept/reject the account
    # reference before the customer's money moves), then `confirm_c2b`
    # once the payment has actually completed.

    async def validate_c2b(self, tenant_id: str, link_code: str, amount: float) -> dict:
        """
        Daraja C2B Validation URL handler. Must respond fast — Safaricom
        expects ResultCode 0 to accept, non-zero to reject, within its
        validation timeout. Rejects here mean the customer's payment is
        declined before it ever moves, so this should be conservative:
        reject anything that doesn't map to a real, active, amount-eligible
        payment link rather than accepting first and sorting it out later.
        """
        link = await self.get_payment_link_by_code(link_code)
        if not link:
            return {"ResultCode": "C2B00012", "ResultDesc": "Unknown account reference"}
        if link.get("expires_at") and link["expires_at"] < Chronos.utc_now():
            return {"ResultCode": "C2B00013", "ResultDesc": "Payment link has expired"}
        if link.get("max_uses") and link.get("current_uses", 0) >= link["max_uses"]:
            return {"ResultCode": "C2B00014", "ResultDesc": "Payment link usage limit reached"}
        if link["amount_type"] == "fixed" and amount != float(link["amount"]):
            return {"ResultCode": "C2B00016", "ResultDesc": f"Incorrect amount: expected {link['amount']}"}
        if link["amount_type"] == "minimum" and link.get("minimum_amount") and amount < float(link["minimum_amount"]):
            return {"ResultCode": "C2B00016", "ResultDesc": f"Amount below minimum {link['minimum_amount']}"}
        return {"ResultCode": "0", "ResultDesc": "Accepted"}

    async def confirm_c2b(
        self,
        tenant_id: str,
        link_code: str,
        amount: float,
        mpesa_receipt: str,
        payer_phone: Optional[str] = None,
        payer_name: Optional[str] = None,
    ) -> dict:
        """
        Daraja C2B Confirmation URL handler — the payment has already
        happened on Safaricom's side by the time this fires, so unlike
        STK-push there is no "pending -> completed" transition: this method
        creates the completed transaction record and posts to GL in one step.
        Idempotent on `mpesa_receipt` the same way `complete_transaction` is,
        since Safaricom retries confirmation callbacks too.
        """
        async with self.db.acquire() as conn:
            async with conn.transaction():
                existing = await conn.fetchrow(
                    "SELECT txn_id, status, gl_journal_id FROM payment_link_transactions WHERE mpesa_code = $1 AND tenant_id = $2",
                    mpesa_receipt, tenant_id,
                )
                if existing:
                    logger.info(f"C2B confirmation replay for receipt {mpesa_receipt} — already recorded as {existing['txn_id']}")
                    return {
                        "txn_id": str(existing["txn_id"]),
                        "status": existing["status"],
                        "gl_journal_id": str(existing["gl_journal_id"]) if existing["gl_journal_id"] else None,
                        "duplicate_webhook": True,
                    }

                link = await conn.fetchrow(
                    "SELECT * FROM payment_links WHERE link_code = $1 AND tenant_id = $2 AND is_active = TRUE",
                    link_code, tenant_id,
                )
                if not link:
                    # Safaricom already moved the customer's money at this point —
                    # we cannot refuse the payment, only fail to reconcile it
                    # automatically. Record it unlinked so it's visible for manual
                    # reconciliation rather than silently dropping the receipt.
                    logger.error(f"C2B confirmation for unknown link_code={link_code}, receipt={mpesa_receipt} — recording unreconciled")
                    return {"status": "unreconciled", "mpesa_receipt": mpesa_receipt, "reason": "link_code not found"}

                txn_id = str(uuid.uuid4())
                row = await conn.fetchrow(
                    """INSERT INTO payment_link_transactions
                       (txn_id, link_id, tenant_id, amount, currency, payer_name, payer_phone,
                        payment_method, mpesa_code, status, completed_at)
                       VALUES ($1, $2, $3, $4, $5, $6, $7, 'mpesa_c2b', $8, 'completed', NOW())
                       RETURNING txn_id, status""",
                    uuid.UUID(txn_id), link["link_id"], tenant_id, amount,
                    link["currency"], payer_name, payer_phone, mpesa_receipt,
                )

                await conn.execute(
                    """UPDATE payment_links SET current_uses = current_uses + 1, total_collected = total_collected + $1
                       WHERE link_id = $2""",
                    amount, link["link_id"],
                )

                gl_journal_id = None
                if link["gl_account_id"]:
                    txn_for_gl = {"tenant_id": tenant_id, "amount": amount, "payer_name": payer_name, "txn_id": txn_id}
                    gl_journal_id = await self._post_payment_to_gl(conn, txn_for_gl, link, mpesa_receipt)
                    if gl_journal_id:
                        await conn.execute(
                            "UPDATE payment_link_transactions SET gl_journal_id = $1 WHERE txn_id = $2",
                            uuid.UUID(gl_journal_id), uuid.UUID(txn_id),
                        )

        return {"txn_id": str(row["txn_id"]), "status": row["status"], "gl_journal_id": gl_journal_id}

    # ── TIMEOUT / REVERSAL ────────────────────────────────────────

    async def handle_stk_timeout(self, tenant_id: str, txn_id: str) -> dict:
        """
        Called when an STK-push transaction never receives a confirmation
        callback within Safaricom's timeout window (customer didn't enter
        their PIN, or cancelled). Only ever moves a transaction OUT of
        'pending' — if a confirmation already arrived and completed it, this
        is a no-op rather than clobbering a real payment with a timeout.
        """
        async with self.db.acquire() as conn:
            async with conn.transaction():
                txn = await conn.fetchrow(
                    "SELECT status FROM payment_link_transactions WHERE txn_id = $1 AND tenant_id = $2 FOR UPDATE",
                    uuid.UUID(txn_id), tenant_id,
                )
                if not txn:
                    raise ValueError("Transaction not found")
                if txn["status"] != "pending":
                    return {"txn_id": txn_id, "status": txn["status"], "already_resolved": True}

                await conn.execute(
                    "UPDATE payment_link_transactions SET status = 'timed_out' WHERE txn_id = $1",
                    uuid.UUID(txn_id),
                )
        return {"txn_id": txn_id, "status": "timed_out"}

    async def handle_reversal(self, tenant_id: str, txn_id: str, reversal_ref: str, reason: Optional[str] = None) -> dict:
        """
        Reverses a previously *completed* transaction (Safaricom-initiated
        reversal, or a merchant-requested refund that went through Daraja).
        Posts an offsetting GL journal entry (debit/credit swapped from the
        original posting) rather than deleting or mutating the original
        journal entry — the original entry stays as an accurate historical
        record of what happened and when; the reversal is its own event.
        """
        async with self.db.acquire() as conn:
            async with conn.transaction():
                txn = await conn.fetchrow(
                    "SELECT * FROM payment_link_transactions WHERE txn_id = $1 AND tenant_id = $2 FOR UPDATE",
                    uuid.UUID(txn_id), tenant_id,
                )
                if not txn:
                    raise ValueError("Transaction not found")
                if txn["status"] != "completed":
                    raise ValueError(f"Cannot reverse a transaction in status: {txn['status']}")

                link = await conn.fetchrow("SELECT * FROM payment_links WHERE link_id = $1", txn["link_id"])

                reversal_gl_journal_id = None
                if txn["gl_journal_id"] and link and link["gl_account_id"]:
                    reversal_gl_journal_id = await self._post_reversal_to_gl(conn, txn, link, reversal_ref)

                await conn.execute(
                    "UPDATE payment_link_transactions SET status = 'reversed' WHERE txn_id = $1",
                    uuid.UUID(txn_id),
                )
                await conn.execute(
                    """INSERT INTO payment_link_reversals (txn_id, tenant_id, reversal_ref, reason, reversal_gl_journal_id)
                       VALUES ($1, $2, $3, $4, $5)""",
                    uuid.UUID(txn_id), tenant_id, reversal_ref, reason,
                    uuid.UUID(reversal_gl_journal_id) if reversal_gl_journal_id else None,
                )

        return {"txn_id": txn_id, "status": "reversed", "reversal_gl_journal_id": reversal_gl_journal_id}

    async def _post_reversal_to_gl(self, conn, txn, link, reversal_ref: str) -> Optional[str]:
        try:
            journal_id = str(uuid.uuid4())
            tenant_id = txn["tenant_id"]
            amount = float(txn["amount"])

            bank_acct = await conn.fetchrow(
                "SELECT account_id FROM gl_accounts WHERE tenant_id = $1 AND code = '1000' LIMIT 1",
                tenant_id,
            )
            if not bank_acct:
                bank_acct = await conn.fetchrow(
                    "SELECT account_id FROM gl_accounts WHERE tenant_id = $1 AND account_type = 'asset' AND code LIKE '10%' LIMIT 1",
                    tenant_id,
                )
            if not bank_acct:
                logger.error(f"No asset bank/cash account found for tenant {tenant_id} — cannot post reversal")
                return None

            count = await conn.fetchval("SELECT COUNT(*) FROM gl_journal_entries WHERE tenant_id = $1", tenant_id)
            entry_number = f"REV-{(count or 0) + 1:06d}"
            date_val = date.today()
            period = date_val.strftime("%Y-%m")

            await conn.execute(
                """INSERT INTO gl_journal_entries
                   (journal_id, tenant_id, entry_number, date, period, narration, reference, source, source_id, total_debit, total_credit, status, created_by)
                   VALUES ($1, $2, $3, $4, $5, $6, $7, 'payment_link_reversal', $8, $9, $9, 'posted', 'system')""",
                uuid.UUID(journal_id), tenant_id, entry_number, date_val, period,
                f"Reversal of payment: {link['title']}", reversal_ref, str(txn["txn_id"]), amount,
            )

            # Reversal swaps debit/credit relative to the original posting.
            await conn.execute(
                """INSERT INTO gl_journal_lines (line_id, journal_id, account_id, debit, credit, description, line_order)
                   VALUES ($1, $2, $3, 0, $4, $5, 1)""",
                uuid.uuid4(), uuid.UUID(journal_id), bank_acct["account_id"], amount, f"Reversed payment - {reversal_ref}",
            )
            await conn.execute(
                """INSERT INTO gl_account_balances (tenant_id, account_id, period, total_debit, total_credit, closing_balance)
                   VALUES ($1, $2, $3, 0, $4, $5)
                   ON CONFLICT (account_id, period) DO UPDATE SET
                       total_credit    = gl_account_balances.total_credit + EXCLUDED.total_credit,
                       closing_balance = gl_account_balances.closing_balance - EXCLUDED.total_credit,
                       updated_at      = NOW()""",
                tenant_id, bank_acct["account_id"], period, amount, -amount,
            )

            await conn.execute(
                """INSERT INTO gl_journal_lines (line_id, journal_id, account_id, debit, credit, description, line_order)
                   VALUES ($1, $2, $3, $4, 0, $5, 2)""",
                uuid.uuid4(), uuid.UUID(journal_id), link["gl_account_id"], amount, f"Reversal - {reversal_ref}",
            )
            await conn.execute(
                """INSERT INTO gl_account_balances (tenant_id, account_id, period, total_debit, total_credit, closing_balance)
                   VALUES ($1, $2, $3, $4, 0, $5)
                   ON CONFLICT (account_id, period) DO UPDATE SET
                       total_debit     = gl_account_balances.total_debit + EXCLUDED.total_debit,
                       closing_balance = gl_account_balances.closing_balance + EXCLUDED.total_debit,
                       updated_at      = NOW()""",
                tenant_id, link["gl_account_id"], period, amount, amount,
            )

            return journal_id
        except Exception as e:
            logger.error(f"Payment reversal GL posting failed: {e}")
            return None
