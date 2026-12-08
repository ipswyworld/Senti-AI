# senti_ml/business/pos/engine.py
# POS engine - vertical-aware, not vertical-limited

import uuid, logging
from datetime import date, datetime, timezone
from decimal import Decimal, ROUND_HALF_UP
from typing import Optional
import asyncpg

from ..gl.engine import GLEngine, d

logger = logging.getLogger("pos_engine")

KENYA_VAT = Decimal("0.16")


class POSEngine:
    """
    Universal POS engine.
    Vertical-aware: retail | fnb | services | sacco | generic
    Every completed transaction posts a balanced GL entry automatically.
    M-Pesa receipts are detected and cross-referenced.
    """

    def __init__(self, db: asyncpg.Pool, gl: GLEngine):
        self.db = db
        self.gl = gl

    # -- SESSION MANAGEMENT ----------------------------------------

    async def open_session(
        self,
        terminal_id:   str,
        tenant_id:     str,
        cashier_id:    str,
        opening_float: Decimal = Decimal("0.00"),
    ) -> str:
        session_id = str(uuid.uuid4())
        await self.db.execute(
            """INSERT INTO pos_sessions
               (session_id, terminal_id, tenant_id, cashier_id, opening_float, status)
               VALUES ($1, $2, $3, $4, $5, 'open')""",
            uuid.UUID(session_id), uuid.UUID(terminal_id),
            tenant_id, cashier_id, float(opening_float),
        )
        logger.info(f"POS session opened: {session_id} cashier={cashier_id}")
        return session_id

    async def close_session(
        self,
        session_id:    str,
        closing_float: Decimal,
        notes:         str = None,
    ) -> dict:
        session = await self.db.fetchrow(
            "SELECT * FROM pos_sessions WHERE session_id = $1 AND status = 'open'",
            uuid.UUID(session_id),
        )
        if not session:
            raise ValueError(f"Session {session_id} not found or already closed")

        expected = d(session["opening_float"]) + d(session["total_cash"]) - d(session["total_refunds"])
        variance = closing_float - expected

        await self.db.execute(
            """UPDATE pos_sessions SET
               status = 'closed', closed_at = NOW(),
               closing_float = $1, expected_float = $2, variance = $3, notes = $4
               WHERE session_id = $5""",
            float(closing_float), float(expected), float(variance), notes,
            uuid.UUID(session_id),
        )
        return {
            "session_id":    session_id,
            "closing_float": float(closing_float),
            "expected_float":float(expected),
            "variance":      float(variance),
            "status":        "closed",
        }

    # -- TRANSACTION PROCESSING ------------------------------------

    async def process_sale(
        self,
        tenant_id:      str,
        session_id:     str,
        terminal_id:    str,
        items:          list[dict],   # [{product_id, name, qty, unit_price, unit_cost, tax_rate}]
        payment_method: str,          # cash|mpesa|card|credit|split
        payment_splits: list[dict] = None,
        mpesa_receipt:  str = None,
        card_ref:       str = None,
        customer_id:    str = None,
        customer_name:  str = None,
        discount_amount:Decimal = Decimal("0.00"),
        vertical:       str = "retail",
        vertical_data:  dict = None,
        notes:          str = None,
    ) -> dict:
        """
        Process a POS sale.
        Automatically:
        - Calculates VAT (16% Kenya default per item tax_rate)
        - Posts double-entry GL entry
        - Updates inventory quantities
        - Detects M-Pesa receipts
        - Updates session totals
        Returns receipt dict.
        """
        subtotal   = sum(d(i["qty"]) * d(i["unit_price"]) for i in items)
        subtotal  -= d(discount_amount)
        tax_amount = sum(
            d(i["qty"]) * d(i["unit_price"]) * d(i.get("tax_rate", 16.0) / 100)
            for i in items
        )
        total = subtotal + tax_amount

        # Validate split payments sum to total
        if payment_method == "split" and payment_splits:
            split_total = sum(d(s["amount"]) for s in payment_splits)
            if abs(split_total - total) > Decimal("0.01"):
                raise ValueError(f"Split payment total {split_total} does not match sale total {total}")

        # Detect M-Pesa from reference
        if mpesa_receipt and self._is_mpesa_receipt(mpesa_receipt):
            payment_method = "mpesa" if payment_method == "cash" else payment_method

        receipt_number = await self._next_receipt_number(tenant_id)
        transaction_id = str(uuid.uuid4())

        # Calculate change for cash transactions
        amount_tendered = d(payment_splits[0]["amount"] if payment_splits else total)
        change_given    = max(Decimal("0.00"), amount_tendered - total) if payment_method == "cash" else Decimal("0.00")

        async with self.db.acquire() as conn:
            async with conn.transaction():
                await conn.execute(
                    """INSERT INTO pos_transactions
                       (transaction_id, tenant_id, session_id, terminal_id, receipt_number,
                        transaction_type, vertical, customer_id, customer_name,
                        items, subtotal, discount_amount, tax_amount, total,
                        amount_tendered, change_given, payment_method, payment_splits,
                        mpesa_receipt, card_ref, status, notes, vertical_data)
                       VALUES ($1,$2,$3,$4,$5,'sale',$6,$7,$8,$9,$10,$11,$12,$13,$14,$15,$16,$17::jsonb,$18,$19,'completed',$20,$21::jsonb)""",
                    uuid.UUID(transaction_id), tenant_id, uuid.UUID(session_id),
                    uuid.UUID(terminal_id), receipt_number, vertical,
                    uuid.UUID(customer_id) if customer_id else None,
                    customer_name,
                    str(items).replace("'", '"'),
                    float(subtotal), float(discount_amount), float(tax_amount), float(total),
                    float(amount_tendered), float(change_given),
                    payment_method,
                    str(payment_splits or []).replace("'", '"'),
                    mpesa_receipt, card_ref, notes,
                    str(vertical_data or {}).replace("'", '"'),
                )

                # Update inventory
                for item in items:
                    if item.get("product_id") and item.get("track_inventory", True):
                        await self._deduct_inventory(
                            conn, tenant_id,
                            item["product_id"],
                            d(item["qty"]),
                            d(item.get("unit_cost", 0)),
                            transaction_id,
                        )

                # Update session totals
                mpesa_amt = total if payment_method == "mpesa" else sum(
                    d(s["amount"]) for s in (payment_splits or []) if s.get("method") == "mpesa"
                )
                cash_amt  = total if payment_method == "cash" else sum(
                    d(s["amount"]) for s in (payment_splits or []) if s.get("method") == "cash"
                )
                card_amt  = total if payment_method == "card" else sum(
                    d(s["amount"]) for s in (payment_splits or []) if s.get("method") == "card"
                )

                await conn.execute(
                    """UPDATE pos_sessions SET
                       total_sales       = total_sales + $1,
                       total_mpesa       = total_mpesa + $2,
                       total_cash        = total_cash  + $3,
                       total_card        = total_card  + $4,
                       transaction_count = transaction_count + 1
                       WHERE session_id = $5""",
                    float(total), float(mpesa_amt), float(cash_amt), float(card_amt),
                    uuid.UUID(session_id),
                )

        # Post GL entry outside transaction (GL has its own transaction)
        journal_id = await self._post_sale_gl(
            tenant_id, transaction_id, total, tax_amount,
            subtotal - tax_amount, payment_method, date.today(),
            f"POS Sale {receipt_number}",
        )

        await self.db.execute(
            "UPDATE pos_transactions SET journal_id = $1 WHERE transaction_id = $2",
            uuid.UUID(journal_id), uuid.UUID(transaction_id),
        )

        return {
            "transaction_id": transaction_id,
            "receipt_number": receipt_number,
            "subtotal":       float(subtotal),
            "discount":       float(discount_amount),
            "tax_amount":     float(tax_amount),
            "total":          float(total),
            "change_given":   float(change_given),
            "payment_method": payment_method,
            "mpesa_receipt":  mpesa_receipt,
            "journal_id":     journal_id,
            "status":         "completed",
        }

    async def process_refund(
        self,
        original_transaction_id: str,
        refund_items:  list[dict],
        reason:        str,
        tenant_id:     str,
        session_id:    str,
        terminal_id:   str,
    ) -> dict:
        """Full or partial refund. Reverses the original GL entry."""
        original = await self.db.fetchrow(
            "SELECT * FROM pos_transactions WHERE transaction_id = $1 AND tenant_id = $2",
            uuid.UUID(original_transaction_id), tenant_id,
        )
        if not original:
            raise ValueError(f"Original transaction {original_transaction_id} not found")

        refund_subtotal = sum(d(i["qty"]) * d(i["unit_price"]) for i in refund_items)
        refund_tax      = sum(
            d(i["qty"]) * d(i["unit_price"]) * d(i.get("tax_rate", 16.0) / 100)
            for i in refund_items
        )
        refund_total    = refund_subtotal + refund_tax
        receipt_number  = await self._next_receipt_number(tenant_id)
        refund_id       = str(uuid.uuid4())

        await self.db.execute(
            """INSERT INTO pos_transactions
               (transaction_id, tenant_id, session_id, terminal_id, receipt_number,
                transaction_type, vertical, items, subtotal, tax_amount, total,
                payment_method, status, notes)
               VALUES ($1,$2,$3,$4,$5,'refund',$6,$7::jsonb,$8,$9,$10,$11,'completed',$12)""",
            uuid.UUID(refund_id), tenant_id, uuid.UUID(session_id),
            uuid.UUID(terminal_id), receipt_number,
            original["vertical"],
            str(refund_items).replace("'", '"'),
            float(refund_subtotal), float(refund_tax), float(refund_total),
            original["payment_method"], reason,
        )

        # Reverse original GL entry (partial amount)
        await self._post_refund_gl(
            tenant_id, refund_id, refund_total, refund_tax,
            original["payment_method"], date.today(),
            f"Refund {receipt_number} - {reason}",
        )

        await self.db.execute(
            "UPDATE pos_sessions SET total_refunds = total_refunds + $1 WHERE session_id = $2",
            float(refund_total), uuid.UUID(session_id),
        )

        return {
            "refund_id":      refund_id,
            "receipt_number": receipt_number,
            "refund_total":   float(refund_total),
            "status":         "completed",
        }

    # -- VERTICAL: F&B ---------------------------------------------

    async def fnb_open_table(
        self,
        tenant_id:   str,
        terminal_id: str,
        table_id:    str,
        waiter_id:   str,
        session_id:  str,
        covers:      int = 1,
    ) -> str:
        """Open an F&B table order."""
        order_number = await self._next_order_number(tenant_id)
        order_id     = str(uuid.uuid4())
        await self.db.execute(
            """INSERT INTO fnb_orders
               (order_id, tenant_id, table_id, session_id, order_number, waiter_id, covers, status)
               VALUES ($1, $2, $3, $4, $5, $6, $7, 'open')""",
            uuid.UUID(order_id), tenant_id, uuid.UUID(table_id),
            uuid.UUID(session_id), order_number, waiter_id, covers,
        )
        await self.db.execute(
            "UPDATE fnb_tables SET status = 'occupied', current_order_id = $1 WHERE table_id = $2",
            uuid.UUID(order_id), uuid.UUID(table_id),
        )
        return order_id

    async def fnb_add_items(self, order_id: str, items: list[dict]) -> dict:
        """Add items to an open F&B order."""
        order = await self.db.fetchrow(
            "SELECT * FROM fnb_orders WHERE order_id = $1", uuid.UUID(order_id)
        )
        if not order:
            raise ValueError(f"Order {order_id} not found")

        import json
        existing = json.loads(order["items"]) if isinstance(order["items"], str) else list(order["items"])
        existing.extend(items)

        subtotal   = sum(d(i["qty"]) * d(i["unit_price"]) for i in existing)
        tax_amount = sum(d(i["qty"]) * d(i["unit_price"]) * d(i.get("tax_rate", 16.0) / 100) for i in existing)
        total      = subtotal + tax_amount

        await self.db.execute(
            "UPDATE fnb_orders SET items = $1::jsonb, subtotal = $2, tax_amount = $3, total = $4 WHERE order_id = $5",
            str(existing).replace("'", '"'),
            float(subtotal), float(tax_amount), float(total), uuid.UUID(order_id),
        )
        return {"order_id": order_id, "items": existing, "total": float(total)}

    async def fnb_settle_order(
        self,
        order_id:       str,
        tenant_id:      str,
        session_id:     str,
        terminal_id:    str,
        payment_method: str,
        mpesa_receipt:  str = None,
    ) -> dict:
        """Settle an F&B order - converts to POS transaction."""
        order = await self.db.fetchrow(
            "SELECT * FROM fnb_orders WHERE order_id = $1", uuid.UUID(order_id)
        )
        if not order:
            raise ValueError(f"Order {order_id} not found")

        import json
        items = json.loads(order["items"]) if isinstance(order["items"], str) else list(order["items"])

        result = await self.process_sale(
            tenant_id      = tenant_id,
            session_id     = session_id,
            terminal_id    = terminal_id,
            items          = items,
            payment_method = payment_method,
            mpesa_receipt  = mpesa_receipt,
            vertical       = "fnb",
            vertical_data  = {"order_id": order_id, "table_id": str(order["table_id"])},
        )

        await self.db.execute(
            "UPDATE fnb_orders SET status = 'settled', transaction_id = $1, settled_at = NOW() WHERE order_id = $2",
            uuid.UUID(result["transaction_id"]), uuid.UUID(order_id),
        )
        await self.db.execute(
            "UPDATE fnb_tables SET status = 'dirty', current_order_id = NULL WHERE table_id = $1",
            order["table_id"],
        )
        return result

    # -- VERTICAL: SERVICES ----------------------------------------

    async def services_book_appointment(
        self,
        tenant_id:    str,
        customer_id:  str,
        staff_id:     str,
        service_type: str,
        scheduled_at: datetime,
        duration_mins:int = 60,
        notes:        str = None,
    ) -> str:
        appt_id = str(uuid.uuid4())
        await self.db.execute(
            """INSERT INTO service_appointments
               (appointment_id, tenant_id, customer_id, staff_id, service_type,
                scheduled_at, duration_mins, status, notes)
               VALUES ($1, $2, $3, $4, $5, $6, $7, 'scheduled', $8)""",
            uuid.UUID(appt_id), tenant_id,
            uuid.UUID(customer_id) if customer_id else None,
            staff_id, service_type, scheduled_at, duration_mins, notes,
        )
        return appt_id

    async def services_checkout(
        self,
        appointment_id: str,
        tenant_id:      str,
        session_id:     str,
        terminal_id:    str,
        items:          list[dict],
        payment_method: str,
        mpesa_receipt:  str = None,
    ) -> dict:
        result = await self.process_sale(
            tenant_id      = tenant_id,
            session_id     = session_id,
            terminal_id    = terminal_id,
            items          = items,
            payment_method = payment_method,
            mpesa_receipt  = mpesa_receipt,
            vertical       = "services",
            vertical_data  = {"appointment_id": appointment_id},
        )
        await self.db.execute(
            "UPDATE service_appointments SET status = 'completed', transaction_id = $1 WHERE appointment_id = $2",
            uuid.UUID(result["transaction_id"]), uuid.UUID(appointment_id),
        )
        return result

    # -- VERTICAL: SACCO -------------------------------------------

    async def sacco_receive_deposit(
        self,
        tenant_id:     str,
        member_id:     str,
        amount:        Decimal,
        deposit_type:  str,  # shares|savings
        session_id:    str,
        terminal_id:   str,
        payment_method:str = "mpesa",
        mpesa_receipt: str = None,
    ) -> dict:
        items = [{
            "name":       f"SACCO {deposit_type.title()} Deposit",
            "qty":        1,
            "unit_price": float(amount),
            "unit_cost":  0,
            "tax_rate":   0,  # SACCO transactions not VAT-able
        }]
        result = await self.process_sale(
            tenant_id      = tenant_id,
            session_id     = session_id,
            terminal_id    = terminal_id,
            items          = items,
            payment_method = payment_method,
            mpesa_receipt  = mpesa_receipt,
            vertical       = "sacco",
            vertical_data  = {"member_id": member_id, "deposit_type": deposit_type},
        )

        field = "share_capital" if deposit_type == "shares" else "savings_balance"
        await self.db.execute(
            f"UPDATE sacco_members SET {field} = {field} + $1 WHERE member_id = $2",
            float(amount), uuid.UUID(member_id),
        )
        return result

    async def sacco_receive_loan_repayment(
        self,
        tenant_id:     str,
        member_id:     str,
        loan_id:       str,
        amount:        Decimal,
        session_id:    str,
        terminal_id:   str,
        payment_method:str = "mpesa",
        mpesa_receipt: str = None,
    ) -> dict:
        loan = await self.db.fetchrow(
            "SELECT * FROM sacco_loans WHERE loan_id = $1 AND member_id = $2",
            uuid.UUID(loan_id), uuid.UUID(member_id),
        )
        if not loan:
            raise ValueError(f"Loan {loan_id} not found for member {member_id}")

        items = [{
            "name":       f"Loan Repayment - {loan['loan_number']}",
            "qty":        1,
            "unit_price": float(amount),
            "unit_cost":  0,
            "tax_rate":   0,
        }]
        result = await self.process_sale(
            tenant_id      = tenant_id,
            session_id     = session_id,
            terminal_id    = terminal_id,
            items          = items,
            payment_method = payment_method,
            mpesa_receipt  = mpesa_receipt,
            vertical       = "sacco",
            vertical_data  = {"member_id": member_id, "loan_id": loan_id, "type": "repayment"},
        )

        await self._apply_loan_repayment(tenant_id, loan_id, amount)
        return result

    async def _apply_loan_repayment(self, tenant_id: str, loan_id: str, amount: Decimal) -> Optional[dict]:
        """P0-8: reduce the loan balance in one atomic statement. It used to write back a balance computed from a
        value read before the sale was processed, so two simultaneous repayments left the balance reduced only
        once. The CASE reads the balance before this update."""
        row = await self.db.fetchrow(
            """UPDATE sacco_loans
                  SET balance = GREATEST(balance - $1, 0),
                      status  = CASE WHEN balance - $1 <= 0 THEN 'settled' ELSE 'active' END
                WHERE loan_id = $2 AND tenant_id = $3
            RETURNING balance, status""",
            amount, uuid.UUID(loan_id), tenant_id,
        )
        return dict(row) if row else None

    # -- GL POSTING HELPERS ----------------------------------------

    async def _post_sale_gl(
        self,
        tenant_id:      str,
        source_id:      str,
        total:          Decimal,
        vat_amount:     Decimal,
        net_amount:     Decimal,
        payment_method: str,
        date_val:       date,
        narration:      str,
    ) -> str:
        """
        Standard POS sale GL entry:
        DR  Cash/M-Pesa/Bank/Receivable   (total)
        CR  Sales Revenue                  (net before VAT)
        CR  Output VAT Payable             (VAT portion)
        """
        debit_account = {
            "cash":   "1010",
            "mpesa":  "1020",
            "card":   "1030",
            "credit": "1040",
        }.get(payment_method, "1010")

        lines = [
            {"account_code": debit_account, "debit": float(total),      "credit": 0,              "description": narration},
            {"account_code": "4010",        "debit": 0,                  "credit": float(net_amount), "description": "Sales revenue"},
        ]
        if vat_amount > Decimal("0.00"):
            lines.append(
                {"account_code": "2020", "debit": 0, "credit": float(vat_amount), "description": "Output VAT 16%"}
            )

        return await self.gl.post_journal_entry(
            tenant_id  = tenant_id,
            date_val   = date_val,
            narration  = narration,
            lines      = lines,
            source     = "pos",
            source_id  = source_id,
        )

    async def _post_refund_gl(
        self,
        tenant_id:      str,
        source_id:      str,
        refund_total:   Decimal,
        refund_tax:     Decimal,
        payment_method: str,
        date_val:       date,
        narration:      str,
    ) -> str:
        """Reverse of sale GL entry for refunds."""
        credit_account = {
            "cash":  "1010",
            "mpesa": "1020",
            "card":  "1030",
        }.get(payment_method, "1010")

        net = refund_total - refund_tax
        lines = [
            {"account_code": "4010",          "debit": float(net),          "credit": 0,                  "description": narration},
            {"account_code": credit_account,  "debit": 0,                   "credit": float(refund_total),"description": narration},
        ]
        if refund_tax > Decimal("0.00"):
            lines.append(
                {"account_code": "2020", "debit": float(refund_tax), "credit": 0, "description": "VAT reversal"}
            )
        return await self.gl.post_journal_entry(
            tenant_id  = tenant_id,
            date_val   = date_val,
            narration  = narration,
            lines      = lines,
            source     = "pos_refund",
            source_id  = source_id,
        )

    # -- INVENTORY HELPERS -----------------------------------------

    async def _deduct_inventory(
        self,
        conn,
        tenant_id:  str,
        product_id: str,
        qty:        Decimal,
        unit_cost:  Decimal,
        source_id:  str,
    ):
        # P0-8: one atomic statement. This used to SELECT the quantity, subtract in Python and write the result
        # back, so two simultaneous sales of the same product both started from the same quantity and one
        # deduction was lost. It also matched the product in ANY tenant's stock; now only the caller's.
        row = await conn.fetchrow(
            """UPDATE inventory_stock SET quantity = GREATEST(quantity - $1, 0), updated_at = NOW()
               WHERE product_id = $2 AND tenant_id = $3 AND location = 'main'
               RETURNING quantity""",
            qty, uuid.UUID(product_id), tenant_id,
        )
        if not row:
            return
        new_qty = d(row["quantity"])
        await conn.execute(
            """INSERT INTO inventory_movements
               (tenant_id, product_id, location, movement_type, quantity, unit_cost, total_cost, reference_type, reference_id, balance_after)
               VALUES ($1, $2, 'main', 'sale', $3, $4, $5, 'pos_transaction', $6, $7)""",
            tenant_id, uuid.UUID(product_id),
            float(-qty), float(unit_cost), float(qty * unit_cost),
            source_id, float(new_qty),
        )

    # -- HELPERS ---------------------------------------------------

    def _is_mpesa_receipt(self, ref: str) -> bool:
        import re
        return bool(re.match(r'^[A-Z0-9]{10,12}$', str(ref or "").strip()))

    async def _next_receipt_number(self, tenant_id: str) -> str:
        count = await self.db.fetchval(
            "SELECT COUNT(*) FROM pos_transactions WHERE tenant_id = $1", tenant_id
        )
        return f"RCT-{(count or 0) + 1:08d}"

    async def _next_order_number(self, tenant_id: str) -> str:
        count = await self.db.fetchval(
            "SELECT COUNT(*) FROM fnb_orders WHERE tenant_id = $1", tenant_id
        )
        return f"ORD-{(count or 0) + 1:06d}"
