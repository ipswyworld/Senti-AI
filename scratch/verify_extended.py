# C:\Users\LENOVO\Desktop\senti_v2\scratch\verify_extended.py

import asyncio
import logging
import uuid
import sys
import json
from datetime import date, datetime, timezone
import asyncpg

# Set up path so we can import senti_ml
sys.path.append(r"C:\Users\LENOVO\Desktop\senti_v2")

from senti_ml.business.expense_engine import ExpenseEngine
from senti_ml.business.ocr_engine import OCREngine
from senti_ml.business.budget_engine import BudgetEngine
from senti_ml.business.supplier_engine import SupplierEngine
from senti_ml.business.payment_links_engine import PaymentLinksEngine
from senti_ml.business.sandbox_engine import SandboxEngine
from senti_ml.business.webhook_simulator_engine import WebhookSimulatorEngine
from senti_ml.business.session_audit_engine import SessionAuditEngine
from senti_ml.business.data_lineage_engine import DataLineageEngine

logging.basicConfig(level=logging.INFO)
logger = logging.getLogger("verify_extended")


async def run_tests():
    conn_str = "postgres://senti:senti_dev_password@127.0.0.1:54321/senti_db"
    db = await asyncpg.create_pool(conn_str)

    tenant_id = "test_tenant_extended"
    employee_id = str(uuid.uuid4())
    session_id = str(uuid.uuid4())

    logger.info("Initializing test databases/seed data...")
    async with db.acquire() as conn:
        # Clean up old test data if exists
        await conn.execute("DELETE FROM data_lineage WHERE tenant_id = $1", tenant_id)
        await conn.execute("DELETE FROM session_audit_trail WHERE tenant_id = $1", tenant_id)
        await conn.execute("DELETE FROM user_sessions WHERE user_id = $1", employee_id)
        await conn.execute("DELETE FROM webhook_simulator_events WHERE tenant_id = $1", tenant_id)
        await conn.execute("DELETE FROM sandbox_environments WHERE parent_tenant_id = $1", tenant_id)
        await conn.execute("DELETE FROM payment_link_transactions WHERE tenant_id = $1", tenant_id)
        await conn.execute("DELETE FROM payment_links WHERE tenant_id = $1", tenant_id)
        await conn.execute("DELETE FROM budget_lines WHERE budget_id IN (SELECT budget_id FROM budgets WHERE tenant_id = $1)", tenant_id)
        await conn.execute("DELETE FROM budgets WHERE tenant_id = $1", tenant_id)
        await conn.execute("DELETE FROM supplier_payments WHERE tenant_id = $1", tenant_id)
        await conn.execute("DELETE FROM supplier_invoices WHERE tenant_id = $1", tenant_id)
        await conn.execute("DELETE FROM suppliers WHERE tenant_id = $1", tenant_id)
        await conn.execute("DELETE FROM ocr_documents WHERE tenant_id = $1", tenant_id)
        await conn.execute("DELETE FROM ocr_mapping_rules WHERE tenant_id = $1", tenant_id)
        await conn.execute("DELETE FROM expense_line_items WHERE claim_id IN (SELECT claim_id FROM expense_claims WHERE tenant_id = $1)", tenant_id)
        await conn.execute("DELETE FROM expense_claims WHERE tenant_id = $1", tenant_id)
        await conn.execute("DELETE FROM expense_categories WHERE tenant_id = $1", tenant_id)
        await conn.execute("DELETE FROM gl_journal_lines WHERE journal_id IN (SELECT journal_id FROM gl_journal_entries WHERE tenant_id = $1)", tenant_id)
        await conn.execute("DELETE FROM gl_journal_entries WHERE tenant_id = $1", tenant_id)
        await conn.execute("DELETE FROM gl_account_balances WHERE tenant_id = $1", tenant_id)
        await conn.execute("DELETE FROM gl_accounts WHERE tenant_id = $1", tenant_id)
        await conn.execute("DELETE FROM employees WHERE tenant_id = $1", tenant_id)
        await conn.execute("DELETE FROM users WHERE user_hash = $1", employee_id)
        await conn.execute("DELETE FROM tenants WHERE tenant_id = $1", tenant_id)

        # Insert test tenant
        await conn.execute(
            "INSERT INTO tenants (tenant_id, name, tier) VALUES ($1, $2, 'institutional')",
            tenant_id, "Test Tenant Extended"
        )
        # Insert test user & employee
        await conn.execute(
            "INSERT INTO users (user_hash, tier, name_display) VALUES ($1, 'business', 'Test Employee')",
            employee_id
        )
        await conn.execute(
            """INSERT INTO employees (employee_id, tenant_id, employee_number, first_name, last_name, email, basic_salary, status)
               VALUES ($1, $2, 'EMP002', 'Test', 'Employee', 'test_extended@employee.com', 50000.0, 'active')""",
            uuid.UUID(employee_id), tenant_id
        )

        # Provision standard GL accounts
        # Codes: 1000 (bank/cash), 2100 (payable), 5000 (purchases), 6000 (expense), 1600 (VAT)
        accounts = [
            ("1000", "Cash and Bank Account", "asset", "debit"),
            ("2100", "Accrued Payables", "liability", "credit"),
            ("5000", "Purchases / Cost of Sales", "expense", "debit"),
            ("6000", "Default Operating Expense", "expense", "debit"),
            ("1600", "Input VAT", "asset", "debit"),
        ]
        acct_ids = {}
        for code, name, acct_type, balance in accounts:
            acct_id = uuid.uuid4()
            await conn.execute(
                """INSERT INTO gl_accounts (account_id, tenant_id, code, name, account_type, normal_balance, is_system, currency)
                   VALUES ($1, $2, $3, $4, $5, $6, TRUE, 'KES')""",
                acct_id, tenant_id, code, name, acct_type, balance
            )
            acct_ids[code] = acct_id

        # Insert some test category for expenses
        category_id = uuid.uuid4()
        await conn.execute(
            """INSERT INTO expense_categories (category_id, tenant_id, name, gl_account_id, requires_receipt, max_amount_kes)
               VALUES ($1, $2, $3, $4, TRUE, 50000)""",
            category_id, tenant_id, "Office Equipment", acct_ids["6000"]
        )

    logger.info("Test environment initialized successfully.")

    # ==========================================
    # TEST 1: ExpenseEngine
    # ==========================================
    logger.info("----------------------------------------")
    logger.info("TEST 1: Testing ExpenseEngine...")
    logger.info("----------------------------------------")
    ee = ExpenseEngine(db)
    claim_res = await ee.create_claim(
        tenant_id=tenant_id,
        employee_id=employee_id,
        title="Replacement Laptop Charger",
        description="Bought new charger for work laptop",
        line_items=[{
            "category_id": str(category_id),
            "description": "Lenovo 65W USB-C Charger",
            "amount": 4500.0,
            "expense_date": date.today(),
            "vendor": "Text Book Centre",
            "receipt_url": "http://storage.senti.internal/receipts/charger.pdf"
        }]
    )
    logger.info(f"Claim Created: {claim_res}")
    claim_id = claim_res["claim_id"]
    await ee.submit_claim(claim_id, tenant_id)
    await ee.approve_claim(claim_id, tenant_id, employee_id, True, "Approved by manager")
    
    # Verify GL entry in DB
    async with db.acquire() as conn:
        journal_row = await conn.fetchrow(
            "SELECT * FROM gl_journal_entries WHERE tenant_id = $1 AND source = 'expense_claim'",
            tenant_id
        )
        assert journal_row is not None, "GL journal entry not created for expense claim"
        logger.info(f"Verified Journal Entry: {dict(journal_row)}")

    # ==========================================
    # TEST 2: OCREngine
    # ==========================================
    logger.info("----------------------------------------")
    logger.info("TEST 2: Testing OCREngine...")
    logger.info("----------------------------------------")
    oe = OCREngine(db)
    # Set up mapping rule first
    async with db.acquire() as conn:
        rule_id = uuid.uuid4()
        await conn.execute(
            """INSERT INTO ocr_mapping_rules (rule_id, tenant_id, document_type, vendor_pattern, debit_account, credit_account, tax_account, vat_rate)
               VALUES ($1, $2, 'invoice', 'Saf*', $3, $4, $5, 0.16)""",
            rule_id, tenant_id, acct_ids["6000"], acct_ids["2100"], acct_ids["1600"]
        )
    ocr_res = await oe.process_document(
        tenant_id=tenant_id,
        document_type="invoice",
        file_content=b"Safaricom PLC\nTOTAL AMOUNT KES 23200\nVAT KES 3200\nINVOICE #SAF-123456\nDATE 2026-06-25\n",
        filename="safaricom_invoice.pdf",
        mime_type="application/pdf"
    )
    logger.info(f"OCR Document Processed: {ocr_res}")
    assert ocr_res["auto_booked"] == True, "Expected document to be auto-booked!"

    # ==========================================
    # TEST 3: BudgetEngine
    # ==========================================
    logger.info("----------------------------------------")
    logger.info("TEST 3: Testing BudgetEngine...")
    logger.info("----------------------------------------")
    be = BudgetEngine(db)
    budget_res = await be.create_budget(
        tenant_id=tenant_id,
        name="FY2026 Operations",
        fiscal_year=2026,
        period_type="annual",
        lines=[{
            "gl_account_id": str(acct_ids["6000"]),
            "account_name": "Operating Expenses",
            "jan_amount": 10000,
            "feb_amount": 10000,
            "mar_amount": 10000,
            "apr_amount": 10000,
            "may_amount": 10000,
            "jun_amount": 25000,
            "jul_amount": 10000,
            "aug_amount": 10000,
            "sep_amount": 10000,
            "oct_amount": 10000,
            "nov_amount": 10000,
            "dec_amount": 10000
        }],
        created_by=employee_id
    )
    logger.info(f"Budget Created: {budget_res}")
    await be.activate_budget(budget_res["budget_id"], tenant_id, employee_id)
    budget_vs_act = await be.get_budget_vs_actual(tenant_id, budget_res["budget_id"], 1, 12)
    logger.info(f"Budget vs Actual Analysis Summary: {budget_vs_act['summary']}")

    # ==========================================
    # TEST 4: SupplierEngine
    # ==========================================
    logger.info("----------------------------------------")
    logger.info("TEST 4: Testing SupplierEngine...")
    logger.info("----------------------------------------")
    se = SupplierEngine(db)
    sup_res = await se.create_supplier(
        tenant_id=tenant_id,
        data={
            "name": "Kengen Limited",
            "display_name": "Kengen Power",
            "category": "utility",
            "kra_pin": "P00112233M",
            "mpesa_number": "254700000000"
        }
    )
    supplier_id = sup_res["supplier_id"]
    inv_res = await se.create_supplier_invoice(
        tenant_id=tenant_id,
        data={
            "supplier_id": supplier_id,
            "invoice_number": "KENGEN-99238",
            "invoice_date": date.today(),
            "due_date": date.today(),
            "subtotal": 100000,
            "vat_amount": 16000,
            "total_amount": 116000,
            "description": "Electricity bill for June"
        }
    )
    await se.approve_invoice(inv_res["invoice_id"], tenant_id, employee_id)
    ap_aging = await se.get_ap_aging(tenant_id)
    logger.info(f"AP Aging: {ap_aging['totals']}")

    # ==========================================
    # TEST 5: PaymentLinksEngine
    # ==========================================
    logger.info("----------------------------------------")
    logger.info("TEST 5: Testing PaymentLinksEngine...")
    logger.info("----------------------------------------")
    ple = PaymentLinksEngine(db)
    link_res = await ple.create_payment_link(
        tenant_id=tenant_id,
        data={
            "title": "Donation Link",
            "description": "Public fundraising campaign",
            "amount_type": "fixed",
            "amount": 2500.00,
            "currency": "KES",
            "gl_account_id": str(acct_ids["6000"])
        },
        created_by=employee_id
    )
    logger.info(f"Payment Link Created: {link_res}")
    
    txn_res = await ple.create_transaction(
        tenant_id=tenant_id,
        link_id=link_res["link_id"],
        data={
            "amount": 2500.00,
            "payer_name": "Alice Developer",
            "payer_email": "alice@dev.com",
            "payer_phone": "+254711222333"
        }
    )
    logger.info(f"Transaction Initiated: {txn_res}")
    
    complete_res = await ple.complete_transaction(
        tenant_id=tenant_id,
        txn_id=txn_res["txn_id"],
        payment_method="mpesa",
        ref_code="MPESA_REF_101"
    )
    logger.info(f"Transaction Completed: {complete_res}")
    assert complete_res["gl_journal_id"] is not None, "Expected payment completion to auto-post to GL"
    
    # Verify transaction results
    async with db.acquire() as conn:
        bank_balance = await conn.fetchval(
            "SELECT closing_balance FROM gl_account_balances WHERE account_id = $1",
            acct_ids["1000"]
        )
        logger.info(f"Verified Bank Account Balance after Payment Link completion: {bank_balance} KES")
        assert bank_balance == 2500.0, f"Expected 2500.0, got {bank_balance}"

    # ==========================================
    # TEST 6: SandboxEngine
    # ==========================================
    logger.info("----------------------------------------")
    logger.info("TEST 6: Testing SandboxEngine...")
    logger.info("----------------------------------------")
    sbe = SandboxEngine(db)
    sandbox_res = await sbe.create_sandbox(
        parent_tenant_id=tenant_id,
        name="Developer Sandbox Space",
        data_mode="isolated"
    )
    logger.info(f"Sandbox Environment Provisioned: {sandbox_res}")
    
    sandbox_tenant_id = sandbox_res["tenant_id"]
    async with db.acquire() as conn:
        accounts_count = await conn.fetchval(
            "SELECT COUNT(*) FROM gl_accounts WHERE tenant_id = $1",
            sandbox_tenant_id
        )
        logger.info(f"Verified Sandbox cloned GL Accounts count: {accounts_count}")
        assert accounts_count > 0, "GL accounts not cloned to sandbox environment"

    # Insert a dummy sandbox record to test reset
    async with db.acquire() as conn:
        await conn.execute(
            """INSERT INTO ocr_documents (ocr_id, tenant_id, document_type, original_filename, storage_path, ocr_status)
               VALUES ($1, $2, 'invoice', 'sandbox_mock.pdf', 'sandbox/path', 'completed')""",
            uuid.uuid4(), sandbox_tenant_id
        )
    
    reset_res = await sbe.reset_sandbox(sandbox_tenant_id)
    logger.info(f"Sandbox Reset Completed: {reset_res}")
    
    async with db.acquire() as conn:
        ocr_count = await conn.fetchval(
            "SELECT COUNT(*) FROM ocr_documents WHERE tenant_id = $1",
            sandbox_tenant_id
        )
        logger.info(f"Verified Sandbox OCR Documents Count after reset: {ocr_count}")
        assert ocr_count == 0, "Sandbox reset did not clear transactional tables"

    # ==========================================
    # TEST 7: WebhookSimulatorEngine
    # ==========================================
    logger.info("----------------------------------------")
    logger.info("TEST 7: Testing WebhookSimulatorEngine...")
    logger.info("----------------------------------------")
    wse = WebhookSimulatorEngine(db)
    
    # We will trigger delivery to a mock target URL: our local FastAPI health check endpoint (proxied to uvicorn port if running, or just local URL)
    # Since port 8320/health might not be actively listening in this environment during test, let's use a public stable mock/test address or a local IP
    # Wait, we can use "http://httpbin.org/post" to test live HTTP delivery! That is a public stable endpoint for testing HTTP requests.
    sim_res = await wse.create_event(
        tenant_id=tenant_id,
        event_type="payment.completed",
        payload={"txn_id": str(uuid.uuid4()), "amount": 2500, "status": "completed"},
        target_url="http://httpbin.org/post"
    )
    logger.info(f"Simulated Event Created: {sim_res}")
    
    deliver_res = await wse.deliver_event(sim_res["sim_id"])
    logger.info(f"Simulated Event Delivery Attempt: {deliver_res}")
    assert isinstance(deliver_res["status_code"], int), "Expected status code to be an integer"

    # ==========================================
    # TEST 8: SessionAuditEngine
    # ==========================================
    logger.info("----------------------------------------")
    logger.info("TEST 8: Testing SessionAuditEngine...")
    logger.info("----------------------------------------")
    sae = SessionAuditEngine(db)
    audit_res = await sae.log_session_event(
        session_id=session_id,
        user_id=employee_id,
        tenant_id=tenant_id,
        event_type="login",
        ip_address="192.168.1.100",
        user_agent="Mozilla/5.0 Chrome/120.0",
        details={"login_method": "passkey", "mfa_verified": True}
    )
    logger.info(f"Session Audit Event Logged: {audit_res}")
    
    trail = await sae.get_session_audit_trail(
        tenant_id=tenant_id,
        user_id=employee_id
    )
    logger.info(f"Session Audit Trail: {trail[0]}")
    assert len(trail) > 0, "Expected session audit trail to contain logged login event"

    # ==========================================
    # TEST 9: DataLineageEngine
    # ==========================================
    logger.info("----------------------------------------")
    logger.info("TEST 9: Testing DataLineageEngine...")
    logger.info("----------------------------------------")
    dle = DataLineageEngine(db)
    
    lineage_res = await dle.record_lineage(
        tenant_id=tenant_id,
        data={
            "source_type": "fee_engine",
            "source_id": "CALC_9921",
            "source_name": "Kenya PAYE statutory bands deduction calculator",
            "source_ts": datetime.now(timezone.utc),
            "transform_type": "calculation",
            "transform_desc": "Computed NSSF contribution & housing levy amounts",
            "formula_used": "FORMULA_NSSF_2024",
            "output_type": "gl_entry",
            "output_id": "GL_JOURNAL_ID_102",
            "output_name": "Statutory deduction posting",
            "quality_score": 98.50,
            "confidence_pct": 100.00,
            "is_verified": True,
            "verified_by": employee_id,
            "verified_at": datetime.now(timezone.utc)
        },
        created_by=employee_id
    )
    logger.info(f"Data Lineage Entry Recorded: {lineage_res}")
    
    trace = await dle.get_lineage_trace(tenant_id, "GL_JOURNAL_ID_102")
    logger.info(f"Data Lineage Trace Log: {trace[0]}")
    assert len(trace) > 0, "Expected data lineage trace to contain output trace record"

    logger.info("----------------------------------------")
    logger.info("ALL EXTENDED TESTS COMPLETED SUCCESSFULLY!")
    logger.info("----------------------------------------")
    
    await db.close()


if __name__ == "__main__":
    asyncio.run(run_tests())
