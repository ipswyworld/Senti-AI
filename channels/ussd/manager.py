"""
USSD channel manager for Senti V2.
Handles incoming *123# interactive USSD menus, session state parsing,
account status inquiries, fee calculations, and M-Pesa payments.
"""

import logging
import uuid
import re
from typing import Any, Dict, List, Optional
import asyncpg

logger = logging.getLogger("senti.channels.ussd")


class USSDManager:
    """
    Manages USSD sessions and interactive menus.
    Translates input text strings (e.g. '1*2*100') into CON or END responses.
    """

    def __init__(self, db_pool: Optional[asyncpg.Pool] = None):
        self.db_pool = db_pool

    async def handle_request(
        self, session_id: str, service_code: str, phone_number: str, text: str
    ) -> str:
        """
        Process the incoming USSD request and return a CON or END formatted response.
        """
        try:
            # Clean and split the user's input path
            raw_parts = text.split("*") if text else []
            parts = [p.strip() for p in raw_parts if p.strip()]

            # Determine response based on the input path
            if not parts:
                return self._show_welcome_menu()

            main_option = parts[0]

            if main_option == "1":
                return await self._handle_account_status(phone_number, parts)
            elif main_option == "2":
                return self._handle_fee_calculations(parts)
            elif main_option == "3":
                return await self._handle_mpesa_payments(phone_number, parts)
            else:
                return "CON Invalid choice. Please try again:\n" + self._show_welcome_menu().replace("CON ", "")

        except Exception as e:
            logger.error(f"Error handling USSD request: {e}", exc_info=True)
            return "END A system error occurred. Please try again later."

    def _show_welcome_menu(self) -> str:
        return (
            "CON Welcome to Senti V2 Portal\n"
            "Select an option:\n"
            "1. Account Status\n"
            "2. Fee Calculations\n"
            "3. M-Pesa Payments"
        )

    # ── Option 1: Account Status ────────────────────────────────────
    async def _handle_account_status(self, phone_number: str, parts: List[str]) -> str:
        # Show status directly as it's a leaf node
        cust_info = await self._lookup_customer_by_phone(phone_number)
        
        if not cust_info:
            return (
                "END Senti Account Status:\n"
                f"Phone: {phone_number}\n"
                "Status: Unregistered\n"
                "Tier: Guest\n"
                "Balance: KES 0.00"
            )

        name = cust_info.get("name", "Valued Customer")
        balance = cust_info.get("balance", 0.0)
        credit_limit = cust_info.get("credit_limit")
        tier = cust_info.get("tier", "personal")

        limit_str = f"Limit: KES {credit_limit:,.2f}" if credit_limit is not None else "Limit: N/A"

        # Check Sacco info if available
        sacco_info = ""
        sacco_member = await self._lookup_sacco_member(cust_info.get("canonical_id"))
        if sacco_member:
            sacco_info = (
                f"\nSACCO Savings: KES {sacco_member.get('savings_balance', 0.0):,.2f}\n"
                f"SACCO Loan: KES {sacco_member.get('loan_balance', 0.0):,.2f}"
            )

        return (
            "END Senti Account Status:\n"
            f"Name: {name}\n"
            f"Tier: {tier.upper()}\n"
            f"Balance: KES {balance:,.2f}\n"
            f"{limit_str}"
            f"{sacco_info}"
        )

    # ── Option 2: Fee Calculations ─────────────────────────────────
    def _handle_fee_calculations(self, parts: List[str]) -> str:
        if len(parts) == 1:
            return (
                "CON Select calculation:\n"
                "1. PAYE Tax (Kenya)\n"
                "2. Loan EMI Calculator\n"
                "3. M-Pesa B2C Fee"
            )

        sub_option = parts[1]

        # 2.1 PAYE Tax
        if sub_option == "1":
            if len(parts) == 2:
                return "CON Enter Gross Salary (KES):"
            
            try:
                gross = float(parts[2])
                paye = self._calculate_paye_ke(gross)
                net = gross - paye
                return (
                    "END PAYE Tax Results:\n"
                    f"Gross: KES {gross:,.2f}\n"
                    f"Net PAYE: KES {paye:,.2f}\n"
                    f"Net Salary: KES {net:,.2f}"
                )
            except ValueError:
                return "CON Invalid amount. Enter Gross Salary (KES):"

        # 2.2 Loan EMI
        elif sub_option == "2":
            if len(parts) == 2:
                return "CON Enter Loan Principal Amount (KES):"
            if len(parts) == 3:
                return "CON Enter Annual Interest Rate (%):"
            if len(parts) == 4:
                return "CON Enter Loan Duration (months):"

            try:
                principal = float(parts[2])
                rate = float(parts[3])
                months = int(parts[4])
                
                emi = self._calculate_emi(principal, rate, months)
                total_repay = emi * months
                return (
                    "END Loan EMI Results:\n"
                    f"Principal: KES {principal:,.2f}\n"
                    f"Rate: {rate}% p.a.\n"
                    f"Duration: {months} months\n"
                    f"Monthly EMI: KES {emi:,.2f}\n"
                    f"Total Repay: KES {total_repay:,.2f}"
                )
            except (ValueError, ZeroDivisionError):
                return "END Invalid input parameters. Please start over."

        # 2.3 M-Pesa B2C Fee
        elif sub_option == "3":
            if len(parts) == 2:
                return "CON Enter Payout Amount (KES):"
            
            try:
                amount = float(parts[2])
                fee = self._calculate_mpesa_b2c_fee(amount)
                return (
                    "END M-Pesa B2C Fee:\n"
                    f"Payout: KES {amount:,.2f}\n"
                    f"Fee: KES {fee:,.2f}\n"
                    f"Total Cost: KES {amount + fee:,.2f}"
                )
            except ValueError:
                return "CON Invalid amount. Enter Payout Amount (KES):"

        return "END Invalid option selected."

    # ── Option 3: M-Pesa Payments ─────────────────────────────────
    async def _handle_mpesa_payments(self, phone_number: str, parts: List[str]) -> str:
        if len(parts) == 1:
            return (
                "CON Select Payment Type:\n"
                "1. Pay Outstanding Invoice\n"
                "2. Deposit to Sacco Savings\n"
                "3. Utility/Merchant Payment"
            )

        sub_option = parts[1]

        # 3.1 Outstanding Invoices
        if sub_option == "1":
            cust_info = await self._lookup_customer_by_phone(phone_number)
            if not cust_info:
                return "END Phone number is not registered for payments."

            invoices = await self._fetch_pending_invoices(cust_info.get("canonical_id"))
            if not invoices:
                return "END You have no outstanding invoices to pay."

            if len(parts) == 2:
                menu = "CON Select Invoice to Pay:\n"
                for idx, inv in enumerate(invoices, 1):
                    menu += f"{idx}. {inv['invoice_number']} (KES {inv['balance_due']:,.2f})\n"
                return menu.strip()

            try:
                inv_idx = int(parts[2]) - 1
                if inv_idx < 0 or inv_idx >= len(invoices):
                    return "END Invalid invoice selection."
                
                selected_inv = invoices[inv_idx]
                amount = selected_inv["balance_due"]
            except ValueError:
                return "END Invalid input."

            if len(parts) == 3:
                return (
                    f"CON Pay KES {amount:,.2f} for {selected_inv['invoice_number']}?\n"
                    "1. Confirm M-Pesa STK Push\n"
                    "2. Cancel"
                )

            if parts[3] == "1":
                checkout_id = f"ws_CO_{uuid.uuid4().hex[:12]}"
                # Record pending payment
                await self._create_pending_payment(
                    tenant_id=cust_info.get("tenant_id"),
                    customer_id=cust_info.get("canonical_id"),
                    invoice_id=selected_inv.get("canonical_id"),
                    amount=amount,
                    reference=checkout_id,
                    notes=f"USSD Pay Invoice {selected_inv['invoice_number']}"
                )
                # Simulate triggering Daraja STK Push
                return (
                    f"END STK Push of KES {amount:,.2f} sent to {phone_number}.\n"
                    "Please check your handset for the M-Pesa PIN prompt."
                )
            else:
                return "END Invoice payment cancelled."

        # 3.2 Sacco Savings Deposit
        elif sub_option == "2":
            cust_info = await self._lookup_customer_by_phone(phone_number)
            if not cust_info:
                return "END Phone number is not registered."

            sacco_member = await self._lookup_sacco_member(cust_info.get("canonical_id"))
            if not sacco_member:
                return "END You are not registered as a Sacco member."

            if len(parts) == 2:
                return "CON Enter Deposit Amount (KES):"

            try:
                amount = float(parts[2])
                if amount <= 0:
                    raise ValueError()
            except ValueError:
                return "CON Invalid amount. Enter Deposit Amount (KES):"

            if len(parts) == 3:
                return (
                    f"CON Deposit KES {amount:,.2f} to Sacco Savings?\n"
                    "1. Confirm M-Pesa STK Push\n"
                    "2. Cancel"
                )

            if parts[3] == "1":
                checkout_id = f"ws_CO_{uuid.uuid4().hex[:12]}"
                
                # Perform the deposit insertion and update
                await self._create_pending_payment(
                    tenant_id=cust_info.get("tenant_id"),
                    customer_id=cust_info.get("canonical_id"),
                    amount=amount,
                    reference=checkout_id,
                    notes="USSD SACCO Savings Deposit"
                )
                
                # Update sacco balance
                await self._update_sacco_savings(sacco_member.get("member_id"), amount)
                
                return (
                    f"END Deposit of KES {amount:,.2f} initiated.\n"
                    "Please enter your M-Pesa PIN on your phone."
                )
            else:
                return "END Deposit cancelled."

        # 3.3 Utility/Merchant Payment
        elif sub_option == "3":
            if len(parts) == 2:
                return "CON Enter Merchant Paybill/Buy Goods Till:"
            if len(parts) == 3:
                return "CON Enter Amount (KES):"

            merchant = parts[2]
            try:
                amount = float(parts[3])
                if amount <= 0:
                    raise ValueError()
            except ValueError:
                return "END Invalid amount parameter."

            if len(parts) == 4:
                return (
                    f"CON Pay KES {amount:,.2f} to {merchant}?\n"
                    "1. Confirm M-Pesa STK Push\n"
                    "2. Cancel"
                )

            if parts[4] == "1":
                checkout_id = f"ws_CO_{uuid.uuid4().hex[:12]}"
                cust_info = await self._lookup_customer_by_phone(phone_number)
                tenant_id = cust_info.get("tenant_id") if cust_info else None
                cust_id = cust_info.get("canonical_id") if cust_info else None
                
                await self._create_pending_payment(
                    tenant_id=tenant_id,
                    customer_id=cust_id,
                    amount=amount,
                    reference=checkout_id,
                    notes=f"USSD Merchant Pay: {merchant}"
                )
                return (
                    f"END Merchant payment of KES {amount:,.2f} initiated.\n"
                    "Please enter your M-Pesa PIN on your phone."
                )
            else:
                return "END Payment cancelled."

        return "END Invalid option."

    # ── Database Helpers ──────────────────────────────────────────
    async def _lookup_customer_by_phone(self, phone: str) -> Optional[Dict[str, Any]]:
        """Find customer using channel_identities or directly in canonical_customers."""
        if not self.db_pool:
            return None

        # Clean phone
        clean_phone = re.sub(r"\D", "", phone)
        suffix = clean_phone[-9:] if len(clean_phone) >= 9 else clean_phone

        async with self.db_pool.acquire() as conn:
            # 1. Try channel identities first
            row = await conn.fetchrow(
                """SELECT u.user_hash, u.tier, c.canonical_id, c.tenant_id, c.name, c.balance, c.credit_limit
                   FROM channel_identities ci
                   JOIN users u ON ci.user_hash = u.user_hash
                   LEFT JOIN canonical_customers c ON u.user_hash = c.user_hash
                   WHERE ci.channel_id = $1 OR ci.channel_id LIKE $2 OR ci.channel_id = $3
                   LIMIT 1""",
                phone, f"%{suffix}", clean_phone
            )
            if row:
                return dict(row)

            # 2. Try matching phone in canonical_customers directly
            row = await conn.fetchrow(
                """SELECT user_hash, tenant_id, canonical_id, name, balance, credit_limit
                   FROM canonical_customers
                   WHERE phone = $1 OR phone LIKE $2 OR phone = $3
                   LIMIT 1""",
                phone, f"%{suffix}", clean_phone
            )
            if row:
                cust = dict(row)
                cust["tier"] = "personal"
                return cust

        return None

    async def _lookup_sacco_member(self, customer_id: Optional[uuid.UUID]) -> Optional[Dict[str, Any]]:
        if not self.db_pool or not customer_id:
            return None
        async with self.db_pool.acquire() as conn:
            row = await conn.fetchrow(
                "SELECT member_id, savings_balance, loan_balance FROM sacco_members WHERE customer_id = $1 LIMIT 1",
                customer_id
            )
            return dict(row) if row else None

    async def _fetch_pending_invoices(self, customer_id: Optional[uuid.UUID]) -> List[Dict[str, Any]]:
        if not self.db_pool or not customer_id:
            return []
        async with self.db_pool.acquire() as conn:
            rows = await conn.fetch(
                """SELECT canonical_id, invoice_number, total_amount, balance_due 
                   FROM canonical_invoices 
                   WHERE customer_id = $1 AND status IN ('pending', 'partially_paid') 
                   ORDER BY created_at ASC LIMIT 3""",
                customer_id
            )
            return [dict(r) for r in rows]

    async def _create_pending_payment(
        self,
        tenant_id: Optional[str],
        customer_id: Optional[uuid.UUID],
        invoice_id: Optional[uuid.UUID] = None,
        amount: float = 0.0,
        reference: str = "",
        notes: str = ""
    ) -> None:
        if not self.db_pool:
            return
        async with self.db_pool.acquire() as conn:
            await conn.execute(
                """INSERT INTO canonical_payments 
                   (tenant_id, customer_id, invoice_id, amount, currency, date, method, reference, status, notes)
                   VALUES ($1, $2, $3, $4, 'KES', CURRENT_DATE, 'mpesa', $5, 'pending', $6)""",
                tenant_id, customer_id, invoice_id, amount, reference, notes
            )

    async def _update_sacco_savings(self, member_id: uuid.UUID, amount: float) -> None:
        if not self.db_pool:
            return
        async with self.db_pool.acquire() as conn:
            await conn.execute(
                "UPDATE sacco_members SET savings_balance = savings_balance + $1 WHERE member_id = $2",
                amount, member_id
            )

    # ── Calculation Formula Implementations ────────────────────────
    def _calculate_paye_ke(self, gross_salary: float) -> float:
        # Standard KRA PAYE bands for 2024
        # Personal relief: KES 2,400 per month
        taxable = gross_salary - 1080.0  # deduct NSSF Tier 1 (approx)
        if taxable <= 0:
            return 0.0
        
        tax = 0.0
        if taxable <= 24000:
            tax = taxable * 0.1
        elif taxable <= 32333:
            tax = (24000 * 0.1) + (taxable - 24000) * 0.25
        elif taxable <= 500000:
            tax = (24000 * 0.1) + (8333 * 0.25) + (taxable - 32333) * 0.30
        elif taxable <= 800000:
            tax = (24000 * 0.1) + (8333 * 0.25) + (467667 * 0.30) + (taxable - 500000) * 0.325
        else:
            tax = (24000 * 0.1) + (8333 * 0.25) + (467667 * 0.30) + (300000 * 0.325) + (taxable - 800000) * 0.35
        
        net_paye = max(0.0, tax - 2400.0)  # apply personal relief
        return round(net_paye, 2)

    def _calculate_emi(self, principal: float, annual_rate_pct: float, months: int) -> float:
        r = annual_rate_pct / 12 / 100
        n = months
        if r == 0:
            return principal / n
        emi = (principal * r * (1 + r) ** n) / ((1 + r) ** n - 1)
        return round(emi, 2)

    def _calculate_mpesa_b2c_fee(self, amount: float) -> float:
        if amount <= 100.0:
            return 0.0
        elif amount <= 500.0:
            return 15.20
        elif amount <= 1000.0:
            return 15.20
        elif amount <= 5000.0:
            return 22.40
        elif amount <= 10000.0:
            return 22.40
        elif amount <= 20000.0:
            return 22.40
        else:
            return 22.40  # flat cap for standard B2C
