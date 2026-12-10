# senti_ml/business/business_main.py
# Port 8320 — Extended SentiBusiness engine

import os, logging, uuid
from datetime import date
from decimal import Decimal
from typing import Optional
import asyncpg
from fastapi import FastAPI, Query, HTTPException, Header
from fastapi.responses import Response
from fastapi.middleware.cors import CORSMiddleware
from pydantic import BaseModel
from dotenv import load_dotenv

load_dotenv()

from .gl.engine    import GLEngine
from .pos.engine   import POSEngine
from .pos.pharmacy import PharmacyEngine
from .pos.clinic   import ClinicEngine
from .payroll.engine  import PayrollEngine
from .treasury.engine import TreasuryEngine
from .credit.engine   import CreditEngine
from .expense_engine import ExpenseEngine
from .ocr_engine import OCREngine
from .budget_engine import BudgetEngine
from .supplier_engine import SupplierEngine
from .payment_links_engine import PaymentLinksEngine
from .sandbox_engine import SandboxEngine
from .webhook_simulator_engine import WebhookSimulatorEngine
from .session_audit_engine import SessionAuditEngine
from .data_lineage_engine import DataLineageEngine
from .invoice_engine import InvoiceEngine, InvoiceError, InvoiceNotFound
from .receipt_engine import ReceiptEngine, ReceiptError, ReceiptSourceNotFound
from .kra_export import KraExportEngine, ExportError

logger       = logging.getLogger("sentibusiness")
DATABASE_URL = os.getenv("DATABASE_URL", "")
KAFKA_BROKERS= os.getenv("KAFKA_BROKERS", "localhost:9092")

app = FastAPI(title="SentiBusiness Engine", version="2.0.0")
app.add_middleware(CORSMiddleware, allow_origins=["*"], allow_methods=["*"], allow_headers=["*"])

from .main_extended import router as extended_router
app.include_router(extended_router)

_db:       Optional[asyncpg.Pool] = None
_gl:       Optional[GLEngine]     = None
_pos:      Optional[POSEngine]    = None
_pharmacy: Optional[PharmacyEngine] = None
_clinic:   Optional[ClinicEngine] = None
_payroll:  Optional[PayrollEngine]= None
_treasury: Optional[TreasuryEngine]=None
_credit:   Optional[CreditEngine] = None
_expense:  Optional[ExpenseEngine] = None
_ocr:      Optional[OCREngine]     = None
_budget:   Optional[BudgetEngine]  = None
_supplier: Optional[SupplierEngine] = None
_payment_links: Optional[PaymentLinksEngine] = None
_sandbox:  Optional[SandboxEngine] = None
_webhook_sim: Optional[WebhookSimulatorEngine] = None
_session_audit: Optional[SessionAuditEngine] = None
_data_lineage: Optional[DataLineageEngine] = None
_invoices: Optional[InvoiceEngine] = None
_receipts: Optional[ReceiptEngine] = None
_kra: Optional[KraExportEngine] = None


@app.on_event("startup")
async def startup():
    global _db, _gl, _pos, _pharmacy, _clinic, _payroll, _treasury, _credit
    global _expense, _ocr, _budget, _supplier, _payment_links, _sandbox, _webhook_sim, _session_audit, _data_lineage
    global _invoices, _receipts, _kra
    if DATABASE_URL:
        _db      = await asyncpg.create_pool(DATABASE_URL, min_size=3, max_size=15)
        _gl      = GLEngine(_db)
        _pos     = POSEngine(_db, _gl)
        _pharmacy = PharmacyEngine(_db, _gl)
        _clinic  = ClinicEngine(_db, _gl)
        _payroll = PayrollEngine(_db, _gl)
        _treasury= TreasuryEngine(_db, _gl)
        _credit  = CreditEngine(_db)
        _expense = ExpenseEngine(_db)
        _ocr     = OCREngine(_db)
        _budget  = BudgetEngine(_db)
        _supplier = SupplierEngine(_db)
        _payment_links = PaymentLinksEngine(_db)
        _sandbox = SandboxEngine(_db)
        _webhook_sim = WebhookSimulatorEngine(_db)
        _session_audit = SessionAuditEngine(_db)
        _data_lineage = DataLineageEngine(_db)
        _invoices = InvoiceEngine(_db, _gl)
        _receipts = ReceiptEngine(_db, _invoices)
        _kra = KraExportEngine(_db)
    logger.info("SentiBusiness Engine started - port 8320")


@app.get("/health")
async def health():
    return {"status": "ok", "service": "SentiBusiness Engine v2"}


# ── GL ENDPOINTS ──────────────────────────────────────────────

@app.post("/gl/provision")
async def provision_coa(body: dict):
    tenant_id = body.get("tenant_id")
    industry  = body.get("industry", "all")
    if not tenant_id:
        raise HTTPException(400, "tenant_id required")
    count = await _gl.provision_chart_of_accounts(tenant_id, industry)
    return {"provisioned": count, "tenant_id": tenant_id}


@app.post("/gl/journal")
async def post_journal(body: dict):
    tenant_id = body.get("tenant_id")
    date_val  = date.fromisoformat(body.get("date", date.today().isoformat()))
    lines     = body.get("lines", [])
    if not lines:
        raise HTTPException(400, "lines required")
    journal_id = await _gl.post_journal_entry(
        tenant_id  = tenant_id,
        date_val   = date_val,
        narration  = body.get("narration", ""),
        lines      = lines,
        source     = body.get("source", "manual"),
        source_id  = body.get("source_id"),
        reference  = body.get("reference"),
        created_by = body.get("created_by"),
    )
    return {"journal_id": journal_id}


@app.get("/gl/trial-balance")
async def trial_balance(tenant_id: str = Query(...), period: str = Query(default=None)):
    return await _gl.trial_balance(tenant_id, period)


@app.get("/gl/income-statement")
async def income_statement(
    tenant_id:   str = Query(...),
    period_from: str = Query(...),
    period_to:   str = Query(...),
):
    return await _gl.income_statement(tenant_id, period_from, period_to)


@app.get("/gl/balance-sheet")
async def balance_sheet(tenant_id: str = Query(...), period: str = Query(...)):
    return await _gl.balance_sheet(tenant_id, period)


# ── POS ENDPOINTS ─────────────────────────────────────────────

@app.post("/pos/sessions/open")
async def open_session(body: dict):
    session_id = await _pos.open_session(
        terminal_id   = body["terminal_id"],
        tenant_id     = body["tenant_id"],
        cashier_id    = body["cashier_id"],
        opening_float = Decimal(str(body.get("opening_float", 0))),
    )
    return {"session_id": session_id}


# A-60: these routes act on a record by its id alone. The gateway now always sends the caller's own tenant_id, so
# each one first checks the record belongs to that tenant (404 otherwise, so ids of other tenants are not confirmable).
_OWNED_TABLES = {
    "pos_sessions": "session_id",
    "fnb_orders": "order_id",
    "payroll_runs": "run_id",
    "webhook_simulator_events": "sim_id",
}


async def _require_owned(table: str, record_id: str, tenant_id: str) -> None:
    id_col = _OWNED_TABLES[table]   # table and column come from the fixed map above, never from input
    try:
        rid = uuid.UUID(record_id)
    except ValueError:
        raise HTTPException(404, "not found")
    found = await _db.fetchval(f"SELECT 1 FROM {table} WHERE {id_col} = $1 AND tenant_id = $2", rid, tenant_id)
    if not found:
        raise HTTPException(404, "not found")


@app.post("/pos/sessions/{session_id}/close")
async def close_session(session_id: str, body: dict, tenant_id: str = Query(...)):
    await _require_owned("pos_sessions", session_id, tenant_id)
    return await _pos.close_session(session_id, Decimal(str(body.get("closing_float", 0))), body.get("notes"))


@app.post("/pos/sale")
async def process_sale(body: dict):
    return await _pos.process_sale(
        tenant_id      = body["tenant_id"],
        session_id     = body["session_id"],
        terminal_id    = body["terminal_id"],
        items          = body["items"],
        payment_method = body.get("payment_method", "cash"),
        payment_splits = body.get("payment_splits"),
        mpesa_receipt  = body.get("mpesa_receipt"),
        card_ref       = body.get("card_ref"),
        customer_id    = body.get("customer_id"),
        customer_name  = body.get("customer_name"),
        discount_amount= Decimal(str(body.get("discount_amount", 0))),
        vertical       = body.get("vertical", "retail"),
        vertical_data  = body.get("vertical_data"),
        notes          = body.get("notes"),
    )


@app.post("/pos/refund")
async def process_refund(body: dict):
    return await _pos.process_refund(
        original_transaction_id = body["original_transaction_id"],
        refund_items  = body["items"],
        reason        = body.get("reason", "Customer request"),
        tenant_id     = body["tenant_id"],
        session_id    = body["session_id"],
        terminal_id   = body["terminal_id"],
    )


@app.post("/pos/fnb/tables/{table_id}/open")
async def fnb_open_table(table_id: str, body: dict):
    order_id = await _pos.fnb_open_table(
        tenant_id   = body["tenant_id"],
        terminal_id = body["terminal_id"],
        table_id    = table_id,
        waiter_id   = body["waiter_id"],
        session_id  = body["session_id"],
        covers      = body.get("covers", 1),
    )
    return {"order_id": order_id}


@app.post("/pos/fnb/orders/{order_id}/items")
async def fnb_add_items(order_id: str, body: dict, tenant_id: str = Query(...)):
    await _require_owned("fnb_orders", order_id, tenant_id)
    return await _pos.fnb_add_items(order_id, body["items"])


@app.post("/pos/fnb/orders/{order_id}/settle")
async def fnb_settle(order_id: str, body: dict):
    return await _pos.fnb_settle_order(
        order_id       = order_id,
        tenant_id      = body["tenant_id"],
        session_id     = body["session_id"],
        terminal_id    = body["terminal_id"],
        payment_method = body.get("payment_method", "mpesa"),
        mpesa_receipt  = body.get("mpesa_receipt"),
    )


@app.post("/pos/services/appointments")
async def book_appointment(body: dict):
    from datetime import datetime
    appt_id = await _pos.services_book_appointment(
        tenant_id    = body["tenant_id"],
        customer_id  = body.get("customer_id"),
        staff_id     = body.get("staff_id"),
        service_type = body["service_type"],
        scheduled_at = datetime.fromisoformat(body["scheduled_at"]),
        duration_mins= body.get("duration_mins", 60),
        notes        = body.get("notes"),
    )
    return {"appointment_id": appt_id}


@app.post("/pos/services/appointments/{appt_id}/checkout")
async def services_checkout(appt_id: str, body: dict):
    return await _pos.services_checkout(
        appointment_id = appt_id,
        tenant_id      = body["tenant_id"],
        session_id     = body["session_id"],
        terminal_id    = body["terminal_id"],
        items          = body["items"],
        payment_method = body.get("payment_method", "mpesa"),
        mpesa_receipt  = body.get("mpesa_receipt"),
    )


@app.post("/pos/sacco/deposit")
async def sacco_deposit(body: dict):
    return await _pos.sacco_receive_deposit(
        tenant_id      = body["tenant_id"],
        member_id      = body["member_id"],
        amount         = Decimal(str(body["amount"])),
        deposit_type   = body.get("deposit_type", "savings"),
        session_id     = body["session_id"],
        terminal_id    = body["terminal_id"],
        payment_method = body.get("payment_method", "mpesa"),
        mpesa_receipt  = body.get("mpesa_receipt"),
    )


@app.post("/pos/sacco/loan-repayment")
async def sacco_loan_repayment(body: dict):
    return await _pos.sacco_receive_loan_repayment(
        tenant_id      = body["tenant_id"],
        member_id      = body["member_id"],
        loan_id        = body["loan_id"],
        amount         = Decimal(str(body["amount"])),
        session_id     = body["session_id"],
        terminal_id    = body["terminal_id"],
        payment_method = body.get("payment_method", "mpesa"),
        mpesa_receipt  = body.get("mpesa_receipt"),
    )


# ── PHARMACY POS VERTICAL ENDPOINTS ───────────────────────────

@app.post("/pos/pharmacy/drugs")
async def pos_pharmacy_add_drug(body: dict):
    tenant_id = body.get("tenant_id")
    drug = body.get("drug")
    if not tenant_id or not drug:
        raise HTTPException(400, "tenant_id and drug required")
    drug_id = await _pharmacy.add_drug(tenant_id, drug)
    return {"drug_id": drug_id}


@app.post("/pos/pharmacy/stock/receive")
async def pos_pharmacy_receive_stock(body: dict):
    tenant_id = body.get("tenant_id")
    drug_id = body.get("drug_id")
    batch_number = body.get("batch_number")
    quantity = Decimal(str(body.get("quantity", 0)))
    unit_cost = Decimal(str(body.get("unit_cost", 0)))
    expiry_date = date.fromisoformat(body.get("expiry_date"))
    supplier = body.get("supplier")
    grn_number = body.get("grn_number")
    location = body.get("location", "main")

    if not all([tenant_id, drug_id, batch_number, expiry_date]):
        raise HTTPException(400, "tenant_id, drug_id, batch_number, and expiry_date required")

    inventory_id = await _pharmacy.receive_stock(
        tenant_id=tenant_id,
        drug_id=drug_id,
        batch_number=batch_number,
        quantity=quantity,
        unit_cost=unit_cost,
        expiry_date=expiry_date,
        supplier=supplier,
        grn_number=grn_number,
        location=location,
    )
    return {"inventory_id": inventory_id}


@app.get("/pos/pharmacy/stock/near-expiry")
async def pos_pharmacy_check_near_expiry(
    tenant_id: str = Query(...),
    days: int = Query(default=90),
):
    results = await _pharmacy.check_near_expiry(tenant_id, days)
    return {"drugs": results}


@app.post("/pos/pharmacy/prescriptions")
async def pos_pharmacy_create_prescription(body: dict):
    tenant_id = body.get("tenant_id")
    patient_id = body.get("patient_id")
    patient_name = body.get("patient_name")
    prescriber_name = body.get("prescriber_name")
    prescriber_reg = body.get("prescriber_reg")
    items = body.get("items", [])
    diagnosis = body.get("diagnosis")
    diagnosis_icd10 = body.get("diagnosis_icd10")
    clinic_visit_id = body.get("clinic_visit_id")
    patient_nhif = body.get("patient_nhif")
    valid_days = int(body.get("valid_days", 30))
    is_external = bool(body.get("is_external", False))

    if not all([tenant_id, patient_name, prescriber_name, items]):
        raise HTTPException(400, "tenant_id, patient_name, prescriber_name, and items required")

    rx_id = await _pharmacy.create_prescription(
        tenant_id=tenant_id,
        patient_id=patient_id,
        patient_name=patient_name,
        prescriber_name=prescriber_name,
        prescriber_reg=prescriber_reg,
        items=items,
        diagnosis=diagnosis,
        diagnosis_icd10=diagnosis_icd10,
        clinic_visit_id=clinic_visit_id,
        patient_nhif=patient_nhif,
        valid_days=valid_days,
        is_external=is_external,
    )
    return {"prescription_id": rx_id}


@app.get("/pos/pharmacy/prescriptions/{prescription_id}/validate")
async def pos_pharmacy_validate_prescription(prescription_id: str, tenant_id: str = Query(...)):
    return await _pharmacy.validate_prescription(prescription_id, tenant_id)


@app.post("/pos/pharmacy/dispense")
async def pos_pharmacy_dispense(body: dict):
    tenant_id = body.get("tenant_id")
    session_id = body.get("session_id")
    terminal_id = body.get("terminal_id")
    patient_name = body.get("patient_name")
    items = body.get("items", [])
    dispensed_by = body.get("dispensed_by")
    payment_method = body.get("payment_method", "cash")
    mpesa_receipt = body.get("mpesa_receipt")
    prescription_id = body.get("prescription_id")
    patient_id = body.get("patient_id")
    patient_nhif = body.get("patient_nhif")
    scheme_id = body.get("scheme_id")

    if not all([tenant_id, session_id, terminal_id, patient_name, items, dispensed_by]):
        raise HTTPException(400, "tenant_id, session_id, terminal_id, patient_name, items, and dispensed_by required")

    try:
        res = await _pharmacy.dispense(
            tenant_id=tenant_id,
            session_id=session_id,
            terminal_id=terminal_id,
            patient_name=patient_name,
            items=items,
            dispensed_by=dispensed_by,
            payment_method=payment_method,
            mpesa_receipt=mpesa_receipt,
            prescription_id=prescription_id,
            patient_id=patient_id,
            patient_nhif=patient_nhif,
            scheme_id=scheme_id,
        )
        return res
    except ValueError as e:
        raise HTTPException(400, str(e))


# ── CLINIC POS VERTICAL ENDPOINTS ─────────────────────────────

@app.post("/pos/clinic/patients")
async def pos_clinic_register_patient(body: dict):
    tenant_id = body.get("tenant_id")
    patient = body.get("patient")
    if not tenant_id or not patient:
        raise HTTPException(400, "tenant_id and patient required")
    patient_id = await _clinic.register_patient(tenant_id, patient)
    return {"patient_id": patient_id}


@app.get("/pos/clinic/patients/{patient_id}")
async def pos_clinic_get_patient(patient_id: str, tenant_id: str = Query(...)):
    patient = await _clinic.get_patient(tenant_id, patient_id)
    if not patient:
        raise HTTPException(404, "Patient not found")
    return patient


@app.get("/pos/clinic/patients/search")
async def pos_clinic_search_patients(tenant_id: str = Query(...), query: str = Query(...)):
    results = await _clinic.search_patients(tenant_id, query)
    return {"patients": results}


@app.get("/pos/clinic/patients/{patient_id}/history")
async def pos_clinic_get_patient_history(patient_id: str, tenant_id: str = Query(...)):
    history = await _clinic.get_patient_history(tenant_id, patient_id)
    return history


@app.post("/pos/clinic/visits")
async def pos_clinic_open_visit(body: dict):
    tenant_id = body.get("tenant_id")
    patient_id = body.get("patient_id")
    visit_type = body.get("visit_type", "outpatient")
    chief_complaint = body.get("chief_complaint", "")
    doctor_id = body.get("doctor_id")
    nurse_id = body.get("nurse_id")
    consultation_fee = Decimal(str(body.get("consultation_fee", 0)))

    if not tenant_id or not patient_id:
        raise HTTPException(400, "tenant_id and patient_id required")

    visit_id = await _clinic.open_visit(
        tenant_id=tenant_id,
        patient_id=patient_id,
        visit_type=visit_type,
        chief_complaint=chief_complaint,
        doctor_id=doctor_id,
        nurse_id=nurse_id,
        consultation_fee=consultation_fee,
    )
    return {"visit_id": visit_id}


@app.post("/pos/clinic/visits/{visit_id}/vitals")
async def pos_clinic_record_vitals(visit_id: str, body: dict):
    tenant_id = body.get("tenant_id")
    patient_id = body.get("patient_id")
    vitals = body.get("vitals", {})
    recorded_by = body.get("recorded_by")

    if not tenant_id or not patient_id or not vitals:
        raise HTTPException(400, "tenant_id, patient_id, and vitals required")

    vitals_id = await _clinic.record_vitals(
        tenant_id=tenant_id,
        visit_id=visit_id,
        patient_id=patient_id,
        vitals=vitals,
        recorded_by=recorded_by,
    )
    return {"vitals_id": vitals_id}


@app.put("/pos/clinic/visits/{visit_id}/consultation")
async def pos_clinic_update_consultation(visit_id: str, body: dict):
    tenant_id = body.get("tenant_id")
    history = body.get("history")
    examination = body.get("examination")
    diagnosis_primary = body.get("diagnosis_primary")
    diagnosis_primary_desc = body.get("diagnosis_primary_desc")
    diagnosis_secondary = body.get("diagnosis_secondary")
    treatment_plan = body.get("treatment_plan")
    follow_up_date = date.fromisoformat(body["follow_up_date"]) if body.get("follow_up_date") else None
    follow_up_notes = body.get("follow_up_notes")

    if not tenant_id:
        raise HTTPException(400, "tenant_id required")

    await _clinic.update_consultation(
        tenant_id=tenant_id,
        visit_id=visit_id,
        history=history,
        examination=examination,
        diagnosis_primary=diagnosis_primary,
        diagnosis_primary_desc=diagnosis_primary_desc,
        diagnosis_secondary=diagnosis_secondary,
        treatment_plan=treatment_plan,
        follow_up_date=follow_up_date,
        follow_up_notes=follow_up_notes,
    )
    return {"status": "updated"}


@app.post("/pos/clinic/visits/{visit_id}/labs")
async def pos_clinic_request_labs(visit_id: str, body: dict):
    tenant_id = body.get("tenant_id")
    patient_id = body.get("patient_id")
    test_ids = body.get("test_ids", [])
    requested_by = body.get("requested_by")
    clinical_notes = body.get("clinical_notes")
    priority = body.get("priority", "routine")
    nhif_number = body.get("nhif_number")
    scheme_id = body.get("scheme_id")

    if not tenant_id or not patient_id or not test_ids or not requested_by:
        raise HTTPException(400, "tenant_id, patient_id, test_ids, and requested_by required")

    request_id = await _clinic.request_labs(
        tenant_id=tenant_id,
        visit_id=visit_id,
        patient_id=patient_id,
        test_ids=test_ids,
        requested_by=requested_by,
        clinical_notes=clinical_notes,
        priority=priority,
        nhif_number=nhif_number,
        scheme_id=scheme_id,
    )
    return {"lab_request_id": request_id}


@app.post("/pos/clinic/labs/results")
async def pos_clinic_record_lab_result(body: dict):
    tenant_id = body.get("tenant_id")
    request_id = body.get("request_id")
    visit_id = body.get("visit_id")
    patient_id = body.get("patient_id")
    test_id = body.get("test_id")
    test_name = body.get("test_name")
    result_value = body.get("result_value")
    result_unit = body.get("result_unit")
    normal_range = body.get("normal_range")
    is_abnormal = bool(body.get("is_abnormal", False))
    is_critical = bool(body.get("is_critical", False))
    technician_id = body.get("technician_id")
    verified_by = body.get("verified_by")
    notes = body.get("notes")

    if not all([tenant_id, request_id, visit_id, patient_id, test_id, test_name, result_value]):
        raise HTTPException(400, "tenant_id, request_id, visit_id, patient_id, test_id, test_name, and result_value required")

    result_id = await _clinic.record_lab_result(
        tenant_id=tenant_id,
        request_id=request_id,
        visit_id=visit_id,
        patient_id=patient_id,
        test_id=test_id,
        test_name=test_name,
        result_value=result_value,
        result_unit=result_unit,
        normal_range=normal_range,
        is_abnormal=is_abnormal,
        is_critical=is_critical,
        technician_id=technician_id,
        verified_by=verified_by,
        notes=notes,
    )
    return {"result_id": result_id}


@app.post("/pos/clinic/visits/{visit_id}/close")
async def pos_clinic_close_visit(visit_id: str, body: dict):
    tenant_id = body.get("tenant_id")
    session_id = body.get("session_id")
    terminal_id = body.get("terminal_id")
    payment_method = body.get("payment_method", "cash")
    mpesa_receipt = body.get("mpesa_receipt")
    discharge_summary = body.get("discharge_summary")
    nhif_number = body.get("nhif_number")
    scheme_id = body.get("scheme_id")

    if not tenant_id or not session_id or not terminal_id:
        raise HTTPException(400, "tenant_id, session_id, and terminal_id required")

    try:
        res = await _clinic.close_visit_and_bill(
            tenant_id=tenant_id,
            visit_id=visit_id,
            session_id=session_id,
            terminal_id=terminal_id,
            payment_method=payment_method,
            mpesa_receipt=mpesa_receipt,
            discharge_summary=discharge_summary,
            nhif_number=nhif_number,
            scheme_id=scheme_id,
        )
        return res
    except ValueError as e:
        raise HTTPException(400, str(e))


@app.post("/pos/clinic/visits/{visit_id}/prescription")
async def pos_clinic_generate_prescription(visit_id: str, body: dict):
    tenant_id = body.get("tenant_id")
    doctor_id = body.get("doctor_id")
    drug_orders = body.get("drug_orders", [])

    if not tenant_id or not drug_orders:
        raise HTTPException(400, "tenant_id and drug_orders required")

    try:
        rx_id = await _clinic.generate_prescription_for_pharmacy(
            tenant_id=tenant_id,
            visit_id=visit_id,
            doctor_id=doctor_id,
            drug_orders=drug_orders,
        )
        return {"prescription_id": rx_id}
    except ValueError as e:
        raise HTTPException(400, str(e))


# ── PAYROLL ENDPOINTS ─────────────────────────────────────────

@app.post("/payroll/runs")
async def create_payroll_run(body: dict):
    run_id = await _payroll.create_payroll_run(
        tenant_id    = body["tenant_id"],
        period       = body["period"],
        pay_date     = date.fromisoformat(body["pay_date"]),
        employee_ids = body.get("employee_ids"),
        created_by   = body.get("created_by"),
    )
    return {"run_id": run_id}


@app.post("/payroll/runs/{run_id}/approve")
async def approve_payroll(run_id: str, body: dict, tenant_id: str = Query(...)):
    await _require_owned("payroll_runs", run_id, tenant_id)
    journal_id = await _payroll.approve_and_post(run_id, body.get("approved_by", "system"))
    return {"run_id": run_id, "journal_id": journal_id, "status": "approved"}


@app.get("/payroll/runs")
async def list_payroll_runs(tenant_id: str = Query(...)):
    rows = await _db.fetch(
        "SELECT * FROM payroll_runs WHERE tenant_id = $1 ORDER BY period DESC",
        tenant_id,
    )
    return {"runs": [dict(r) for r in rows]}


@app.get("/payroll/runs/{run_id}/slips")
async def get_payroll_slips(run_id: str, tenant_id: str = Query(...)):
    await _require_owned("payroll_runs", run_id, tenant_id)
    rows = await _db.fetch(
        """SELECT ps.*, e.first_name, e.last_name, e.employee_number, e.kra_pin
           FROM payroll_slips ps
           JOIN employees e ON e.employee_id = ps.employee_id
           WHERE ps.run_id = $1""",
        uuid.UUID(run_id),
    )
    return {"slips": [dict(r) for r in rows]}


# ── TREASURY ENDPOINTS ────────────────────────────────────────

@app.get("/treasury/position")
async def cash_position(tenant_id: str = Query(...)):
    return await _treasury.cash_position(tenant_id)


@app.post("/treasury/receipt")
async def treasury_receipt(body: dict):
    tx_id = await _treasury.record_receipt(
        tenant_id    = body["tenant_id"],
        treasury_id  = body["treasury_id"],
        amount       = Decimal(str(body["amount"])),
        date_val     = date.fromisoformat(body.get("date", date.today().isoformat())),
        reference    = body.get("reference", ""),
        counterparty = body.get("counterparty", ""),
        description  = body.get("description", ""),
        source       = body.get("source", "manual"),
        source_id    = body.get("source_id"),
    )
    return {"treasury_tx_id": tx_id}


@app.post("/treasury/transfer")
async def treasury_transfer(body: dict):
    out_id, in_id = await _treasury.transfer(
        tenant_id   = body["tenant_id"],
        from_id     = body["from_id"],
        to_id       = body["to_id"],
        amount      = Decimal(str(body["amount"])),
        date_val    = date.fromisoformat(body.get("date", date.today().isoformat())),
        reference   = body.get("reference", ""),
        description = body.get("description", ""),
    )
    return {"outbound_id": out_id, "inbound_id": in_id}


@app.get("/treasury/forecast")
async def cash_forecast(
    tenant_id:       str     = Query(...),
    period:          str     = Query(...),
    opening_balance: float   = Query(default=0.0),
):
    return await _treasury.generate_cash_flow_forecast(
        tenant_id, period, Decimal(str(opening_balance))
    )


# ── CREDIT ENDPOINTS ──────────────────────────────────────────

@app.post("/credit/score/{customer_id}")
async def score_customer(customer_id: str, body: dict):
    return await _credit.score_customer(customer_id, body["tenant_id"])


@app.post("/credit/limit/{customer_id}")
async def set_credit_limit(customer_id: str, body: dict):
    return await _credit.set_credit_limit(
        customer_id  = customer_id,
        tenant_id    = body["tenant_id"],
        credit_limit = Decimal(str(body["credit_limit"])),
        set_by       = body.get("set_by", "system"),
    )


@app.get("/credit/check/{customer_id}")
async def check_credit(
    customer_id: str,
    tenant_id:   str   = Query(...),
    requested:   float = Query(...),
):
    return await _credit.check_credit_availability(
        customer_id, tenant_id, Decimal(str(requested))
    )


# ── PHARMACY ENDPOINTS ────────────────────────────────────────

@app.post("/pharmacy/drugs")
async def add_drug(body: dict):
    drug_id = await _pharmacy.add_drug(body.get("tenant_id"), body)
    return {"drug_id": drug_id}


@app.post("/pharmacy/stock/receive")
async def receive_stock(body: dict):
    inv_id = await _pharmacy.receive_stock(
        tenant_id    = body["tenant_id"],
        drug_id      = body["drug_id"],
        batch_number = body["batch_number"],
        quantity     = Decimal(str(body["quantity"])),
        unit_cost    = Decimal(str(body["unit_cost"])),
        expiry_date  = date.fromisoformat(body["expiry_date"]),
        supplier     = body.get("supplier"),
        grn_number   = body.get("grn_number"),
    )
    return {"inventory_id": inv_id}


@app.get("/pharmacy/expiry-alerts")
async def expiry_alerts(tenant_id: str = Query(...), days: int = Query(default=90)):
    return {"alerts": await _pharmacy.check_near_expiry(tenant_id, days)}


@app.post("/pharmacy/prescriptions")
async def create_prescription(body: dict):
    rx_id = await _pharmacy.create_prescription(
        tenant_id       = body["tenant_id"],
        patient_id      = body.get("patient_id"),
        patient_name    = body["patient_name"],
        prescriber_name = body["prescriber_name"],
        prescriber_reg  = body.get("prescriber_reg", ""),
        items           = body["items"],
        diagnosis       = body.get("diagnosis"),
        diagnosis_icd10 = body.get("diagnosis_icd10"),
        clinic_visit_id = body.get("clinic_visit_id"),
        patient_nhif    = body.get("patient_nhif"),
        is_external     = body.get("is_external", False),
    )
    return {"prescription_id": rx_id}


@app.get("/pharmacy/prescriptions/{rx_id}/validate")
async def validate_rx(rx_id: str, tenant_id: str = Query(...)):
    return await _pharmacy.validate_prescription(rx_id, tenant_id)


@app.post("/pharmacy/dispense")
async def dispense_drugs(body: dict):
    return await _pharmacy.dispense(
        tenant_id       = body["tenant_id"],
        session_id      = body["session_id"],
        terminal_id     = body["terminal_id"],
        patient_name    = body["patient_name"],
        items           = body["items"],
        dispensed_by    = body["dispensed_by"],
        payment_method  = body.get("payment_method", "cash"),
        mpesa_receipt   = body.get("mpesa_receipt"),
        prescription_id = body.get("prescription_id"),
        patient_id      = body.get("patient_id"),
        patient_nhif    = body.get("patient_nhif"),
        scheme_id       = body.get("scheme_id"),
    )


# ── CLINIC ENDPOINTS ──────────────────────────────────────────

@app.post("/clinic/patients")
async def register_patient(body: dict):
    patient_id = await _clinic.register_patient(body.get("tenant_id"), body)
    return {"patient_id": patient_id}


@app.get("/clinic/patients/search")
async def search_patients(tenant_id: str = Query(...), q: str = Query(...)):
    return {"patients": await _clinic.search_patients(tenant_id, q)}


@app.get("/clinic/patients/{patient_id}/history")
async def patient_history(patient_id: str, tenant_id: str = Query(...)):
    return await _clinic.get_patient_history(tenant_id, patient_id)


@app.post("/clinic/visits")
async def open_visit(body: dict):
    visit_id = await _clinic.open_visit(
        tenant_id        = body["tenant_id"],
        patient_id       = body["patient_id"],
        visit_type       = body.get("visit_type", "outpatient"),
        chief_complaint  = body.get("chief_complaint", ""),
        doctor_id        = body.get("doctor_id"),
        nurse_id         = body.get("nurse_id"),
        consultation_fee = Decimal(str(body.get("consultation_fee", 0))),
    )
    return {"visit_id": visit_id}


@app.post("/clinic/visits/{visit_id}/vitals")
async def record_vitals(visit_id: str, body: dict):
    vitals_id = await _clinic.record_vitals(
        body["tenant_id"], visit_id, body["patient_id"],
        body.get("vitals", {}), body.get("recorded_by"),
    )
    return {"vitals_id": vitals_id}


@app.patch("/clinic/visits/{visit_id}/consultation")
async def update_consultation(visit_id: str, body: dict):
    await _clinic.update_consultation(
        tenant_id              = body["tenant_id"],
        visit_id               = visit_id,
        history                = body.get("history"),
        examination            = body.get("examination"),
        diagnosis_primary      = body.get("diagnosis_primary"),
        diagnosis_primary_desc = body.get("diagnosis_primary_desc"),
        diagnosis_secondary    = body.get("diagnosis_secondary"),
        treatment_plan         = body.get("treatment_plan"),
        follow_up_date         = date.fromisoformat(body["follow_up_date"]) if body.get("follow_up_date") else None,
    )
    return {"updated": True}


@app.post("/clinic/visits/{visit_id}/labs")
async def request_labs(visit_id: str, body: dict):
    request_id = await _clinic.request_labs(
        tenant_id      = body["tenant_id"],
        visit_id       = visit_id,
        patient_id     = body["patient_id"],
        test_ids       = body["test_ids"],
        requested_by   = body.get("requested_by"),
        clinical_notes = body.get("clinical_notes"),
        priority       = body.get("priority", "routine"),
        nhif_number    = body.get("nhif_number"),
        scheme_id      = body.get("scheme_id"),
    )
    return {"lab_request_id": request_id}


@app.post("/clinic/labs/{request_id}/results")
async def record_lab_result(request_id: str, body: dict):
    result_id = await _clinic.record_lab_result(
        tenant_id     = body["tenant_id"],
        request_id    = request_id,
        visit_id      = body["visit_id"],
        patient_id    = body["patient_id"],
        test_id       = body["test_id"],
        test_name     = body["test_name"],
        result_value  = body["result_value"],
        result_unit   = body.get("result_unit"),
        normal_range  = body.get("normal_range"),
        is_abnormal   = body.get("is_abnormal", False),
        is_critical   = body.get("is_critical", False),
        technician_id = body.get("technician_id"),
        verified_by   = body.get("verified_by"),
    )
    return {"result_id": result_id}


@app.post("/clinic/visits/{visit_id}/prescription")
async def generate_prescription(visit_id: str, body: dict):
    rx_id = await _clinic.generate_prescription_for_pharmacy(
        body["tenant_id"], visit_id,
        body.get("doctor_id"), body["drug_orders"],
    )
    return {"prescription_id": rx_id}


@app.post("/clinic/visits/{visit_id}/discharge")
async def discharge_and_bill(visit_id: str, body: dict):
    return await _clinic.close_visit_and_bill(
        tenant_id         = body["tenant_id"],
        visit_id          = visit_id,
        session_id        = body["session_id"],
        terminal_id       = body["terminal_id"],
        payment_method    = body.get("payment_method", "cash"),
        mpesa_receipt     = body.get("mpesa_receipt"),
        discharge_summary = body.get("discharge_summary"),
        nhif_number       = body.get("nhif_number"),
        scheme_id         = body.get("scheme_id"),
    )


# ── EXPENSE ENDPOINTS ─────────────────────────────────────────

@app.post("/business/expense/claims")
async def expense_create_claim(body: dict):
    try:
        return await _expense.create_claim(
            tenant_id   = body["tenant_id"],
            employee_id = body["employee_id"],
            title       = body["title"],
            description = body.get("description", ""),
            line_items  = body.get("line_items", []),
        )
    except Exception as e:
        raise HTTPException(400, str(e))

@app.post("/business/expense/claims/{claim_id}/submit")
async def expense_submit_claim(claim_id: str, body: dict):
    try:
        return await _expense.submit_claim(claim_id, body["tenant_id"])
    except Exception as e:
        raise HTTPException(400, str(e))

@app.post("/business/expense/claims/{claim_id}/approve")
async def expense_approve_claim(claim_id: str, body: dict):
    try:
        return await _expense.approve_claim(
            claim_id    = claim_id,
            tenant_id   = body["tenant_id"],
            approved_by = body["approved_by"],
            approve     = body["approve"],
            notes       = body.get("notes", ""),
        )
    except Exception as e:
        raise HTTPException(400, str(e))

@app.get("/business/expense/claims")
async def expense_list_claims(
    tenant_id:   str = Query(...),
    status:      str = Query(default=None),
    employee_id: str = Query(default=None),
    page:        int = Query(default=1),
    limit:       int = Query(default=20),
):
    try:
        return await _expense.get_claims(
            tenant_id   = tenant_id,
            status      = status,
            employee_id = employee_id,
            page        = page,
            limit       = limit,
        )
    except Exception as e:
        raise HTTPException(400, str(e))

# ── OCR ENDPOINTS ─────────────────────────────────────────────

@app.post("/business/ocr/process")
async def ocr_process_document(body: dict):
    try:
        # Accepts file content as base64 encoded string to simplify JSON API payload
        file_bytes = __import__("base64").b64decode(body["file_content"])
        return await _ocr.process_document(
            tenant_id     = body["tenant_id"],
            document_type = body["document_type"],
            file_content  = file_bytes,
            filename      = body["filename"],
            mime_type     = body.get("mime_type", "application/pdf"),
            storage_path  = body.get("storage_path"),
        )
    except Exception as e:
        raise HTTPException(400, str(e))

# ── BUDGET ENDPOINTS ──────────────────────────────────────────

@app.post("/business/budgets")
async def budget_create(body: dict):
    try:
        return await _budget.create_budget(
            tenant_id   = body["tenant_id"],
            name        = body["name"],
            fiscal_year = int(body["fiscal_year"]),
            period_type = body.get("period_type", "annual"),
            lines       = body.get("lines", []),
            created_by  = body.get("created_by"),
        )
    except Exception as e:
        raise HTTPException(400, str(e))

@app.post("/business/budgets/{budget_id}/activate")
async def budget_activate(budget_id: str, body: dict):
    try:
        return await _budget.activate_budget(
            budget_id   = budget_id,
            tenant_id   = body["tenant_id"],
            approved_by = body["approved_by"],
        )
    except Exception as e:
        raise HTTPException(400, str(e))

@app.get("/business/budgets/{budget_id}/vs-actual")
async def budget_vs_actual(
    budget_id:   str,
    tenant_id:   str = Query(...),
    start_month: int = Query(default=1),
    end_month:   int = Query(default=12),
):
    try:
        return await _budget.get_budget_vs_actual(
            tenant_id   = tenant_id,
            budget_id   = budget_id,
            start_month = start_month,
            end_month   = end_month,
        )
    except Exception as e:
        raise HTTPException(400, str(e))

# ── SUPPLIER ENDPOINTS ────────────────────────────────────────

@app.post("/business/suppliers")
async def supplier_create(body: dict):
    try:
        return await _supplier.create_supplier(body["tenant_id"], body)
    except Exception as e:
        raise HTTPException(400, str(e))

@app.post("/business/suppliers/invoices")
async def supplier_create_invoice(body: dict):
    try:
        return await _supplier.create_supplier_invoice(body["tenant_id"], body)
    except Exception as e:
        raise HTTPException(400, str(e))

@app.post("/business/suppliers/invoices/{invoice_id}/approve")
async def supplier_approve_invoice(invoice_id: str, body: dict):
    try:
        return await _supplier.approve_invoice(
            invoice_id  = invoice_id,
            tenant_id   = body["tenant_id"],
            approved_by = body["approved_by"],
        )
    except Exception as e:
        raise HTTPException(400, str(e))

@app.get("/business/suppliers/ap-aging")
async def supplier_ap_aging(tenant_id: str = Query(...)):
    try:
        return await _supplier.get_ap_aging(tenant_id)
    except Exception as e:
        raise HTTPException(400, str(e))

# ── PAYMENT LINKS ENDPOINTS ───────────────────────────────────

@app.post("/business/payment-links")
async def payment_link_create(body: dict):
    try:
        return await _payment_links.create_payment_link(
            tenant_id  = body["tenant_id"],
            data       = body,
            created_by = body.get("created_by"),
        )
    except Exception as e:
        raise HTTPException(400, str(e))

@app.get("/business/payment-links/{code}")
async def payment_link_get(code: str):
    link = await _payment_links.get_payment_link_by_code(code)
    if not link:
        raise HTTPException(404, "Payment link not found")
    return link

@app.get("/business/payment-links")
async def payment_link_list(tenant_id: str = Query(...)):
    try:
        return await _payment_links.list_payment_links(tenant_id)
    except Exception as e:
        raise HTTPException(400, str(e))

@app.delete("/business/payment-links/{link_id}")
async def payment_link_deactivate(link_id: str, tenant_id: str = Query(...)):
    try:
        return await _payment_links.deactivate_payment_link(tenant_id, link_id)
    except Exception as e:
        raise HTTPException(400, str(e))

@app.post("/business/payment-links/{link_id}/transactions")
async def payment_link_create_transaction(link_id: str, body: dict):
    try:
        return await _payment_links.create_transaction(
            tenant_id = body["tenant_id"],
            link_id   = link_id,
            data      = body,
        )
    except Exception as e:
        raise HTTPException(400, str(e))

@app.post("/business/payment-links/transactions/{txn_id}/complete")
async def payment_link_complete_transaction(txn_id: str, body: dict):
    try:
        return await _payment_links.complete_transaction(
            tenant_id      = body["tenant_id"],
            txn_id         = txn_id,
            payment_method = body.get("payment_method", "mpesa"),
            ref_code       = body["ref_code"],
        )
    except Exception as e:
        raise HTTPException(400, str(e))

# ── SANDBOX ENDPOINTS ─────────────────────────────────────────

@app.post("/business/sandbox")
async def sandbox_create(body: dict):
    try:
        return await _sandbox.create_sandbox(
            parent_tenant_id = body["parent_tenant_id"],
            name             = body.get("name", "Sandbox"),
            data_mode        = body.get("data_mode", "isolated"),
        )
    except Exception as e:
        raise HTTPException(400, str(e))

@app.get("/business/sandbox")
async def sandbox_get(tenant_id: str = Query(...)):
    sb = await _sandbox.get_sandbox(tenant_id)
    if not sb:
        raise HTTPException(404, "Sandbox environment not found")
    return sb

@app.post("/business/sandbox/reset")
async def sandbox_reset(body: dict):
    try:
        return await _sandbox.reset_sandbox(body["tenant_id"])
    except Exception as e:
        raise HTTPException(400, str(e))

# ── WEBHOOK SIMULATOR ENDPOINTS ────────────────────────────────

@app.post("/business/webhooks/simulator/events")
async def webhook_sim_create(body: dict):
    try:
        return await _webhook_sim.create_event(
            tenant_id  = body["tenant_id"],
            event_type = body["event_type"],
            payload    = body["payload"],
            target_url = body["target_url"],
        )
    except Exception as e:
        raise HTTPException(400, str(e))

@app.post("/business/webhooks/simulator/events/{sim_id}/deliver")
async def webhook_sim_deliver(sim_id: str, tenant_id: str = Query(...)):
    await _require_owned("webhook_simulator_events", sim_id, tenant_id)
    try:
        return await _webhook_sim.deliver_event(sim_id)
    except Exception as e:
        raise HTTPException(400, str(e))

@app.get("/business/webhooks/simulator/events")
async def webhook_sim_list(tenant_id: str = Query(...)):
    try:
        return await _webhook_sim.list_events(tenant_id)
    except Exception as e:
        raise HTTPException(400, str(e))

# ── SESSION AUDIT ENDPOINTS ────────────────────────────────────

@app.post("/business/sessions/audit")
async def session_audit_log(body: dict):
    try:
        return await _session_audit.log_session_event(
            session_id = body["session_id"],
            user_id    = body["user_id"],
            tenant_id  = body["tenant_id"],
            event_type = body["event_type"],
            ip_address = body.get("ip_address"),
            user_agent = body.get("user_agent"),
            details    = body.get("details"),
        )
    except Exception as e:
        raise HTTPException(400, str(e))

@app.get("/business/sessions/audit")
async def session_audit_get(
    tenant_id:  str = Query(...),
    user_id:    str = Query(default=None),
    session_id: str = Query(default=None),
    limit:      int = Query(default=50),
    offset:     int = Query(default=0),
):
    try:
        return await _session_audit.get_session_audit_trail(
            tenant_id  = tenant_id,
            user_id    = user_id,
            session_id = session_id,
            limit      = limit,
            offset     = offset,
        )
    except Exception as e:
        raise HTTPException(400, str(e))

# ── DATA LINEAGE ENDPOINTS ────────────────────────────────────

@app.post("/business/data-lineage")
async def data_lineage_record(body: dict):
    try:
        return await _data_lineage.record_lineage(
            tenant_id  = body["tenant_id"],
            data       = body,
            created_by = body.get("created_by"),
        )
    except Exception as e:
        raise HTTPException(400, str(e))

@app.get("/business/data-lineage/{output_id}")
async def data_lineage_trace(output_id: str, tenant_id: str = Query(...)):
    try:
        return await _data_lineage.get_lineage_trace(tenant_id, output_id)
    except Exception as e:
        raise HTTPException(400, str(e))


if __name__ == "__main__":
    import uvicorn
    uvicorn.run(app, host="0.0.0.0", port=8320, log_level="info")


# ── A-45: SALES INVOICES, RECEIPTS, KRA VAT EXPORT ──────────────
# tenant_id is pinned by the gateway (core/api business.rs proxy_to); x-senti-user-id is the verified caller.

def _business_error(exc: Exception):
    if isinstance(exc, (InvoiceNotFound, ReceiptSourceNotFound)):
        raise HTTPException(404, "not found")
    if isinstance(exc, (InvoiceError, ReceiptError, ExportError)):
        raise HTTPException(400, str(exc))
    if isinstance(exc, ValueError):  # ledger refused the entry (GLEngine raises ValueError)
        raise HTTPException(502, str(exc))
    raise exc


@app.post("/business/invoices")
async def invoice_create(body: dict, x_senti_user_id: Optional[str] = Header(default=None)):
    try:
        return await _invoices.create_invoice(body["tenant_id"], body, created_by=x_senti_user_id)
    except KeyError:
        raise HTTPException(400, "tenant_id required")
    except Exception as e:
        _business_error(e)


@app.get("/business/invoices")
async def invoice_list(tenant_id: str = Query(...), status: Optional[str] = Query(default=None),
                       limit: int = Query(default=100)):
    return await _invoices.list_invoices(tenant_id, status, limit)


@app.get("/business/invoices/ar-aging")
async def invoice_ar_aging(tenant_id: str = Query(...), as_of: Optional[str] = Query(default=None)):
    try:
        return await _invoices.ar_aging(tenant_id, date.fromisoformat(as_of) if as_of else None)
    except ValueError:
        raise HTTPException(400, "as_of must be YYYY-MM-DD")


@app.get("/business/invoices/{invoice_id}")
async def invoice_get(invoice_id: str, tenant_id: str = Query(...)):
    try:
        return await _invoices.get_invoice(tenant_id, invoice_id)
    except Exception as e:
        _business_error(e)


@app.post("/business/invoices/{invoice_id}/issue")
async def invoice_issue(invoice_id: str, body: dict, x_senti_user_id: Optional[str] = Header(default=None)):
    try:
        when = date.fromisoformat(body["invoice_date"]) if body.get("invoice_date") else None
        return await _invoices.issue_invoice(body["tenant_id"], invoice_id, issued_by=x_senti_user_id,
                                             invoice_date=when)
    except Exception as e:
        _business_error(e)


@app.post("/business/invoices/{invoice_id}/payments")
async def invoice_payment(invoice_id: str, body: dict, x_senti_user_id: Optional[str] = Header(default=None)):
    try:
        return await _invoices.record_payment(body["tenant_id"], invoice_id, body, recorded_by=x_senti_user_id)
    except Exception as e:
        _business_error(e)


@app.post("/business/invoices/{invoice_id}/void")
async def invoice_void(invoice_id: str, body: dict, x_senti_user_id: Optional[str] = Header(default=None)):
    try:
        return await _invoices.void_invoice(body["tenant_id"], invoice_id, body.get("reason", ""),
                                            voided_by=x_senti_user_id)
    except Exception as e:
        _business_error(e)


@app.post("/business/receipts/send")
async def receipt_send(body: dict, x_senti_user_id: Optional[str] = Header(default=None)):
    try:
        return await _receipts.send_receipt(body["tenant_id"], body, requested_by=x_senti_user_id)
    except Exception as e:
        _business_error(e)


@app.get("/business/receipts")
async def receipt_list(tenant_id: str = Query(...), source_id: str = Query(...)):
    try:
        return await _receipts.list_deliveries(tenant_id, source_id)
    except ValueError:
        raise HTTPException(400, "source_id must be a UUID")


@app.get("/business/kra/vat-summary")
async def kra_vat_summary(tenant_id: str = Query(...), period: str = Query(...)):
    try:
        data = await _kra.build(tenant_id, period)
    except Exception as e:
        _business_error(e)
    return {"period": period, **data["summary"]}


@app.get("/business/kra/vat-export")
async def kra_vat_export(tenant_id: str = Query(...), period: str = Query(...), register: str = Query(...)):
    try:
        text = await _kra.export_csv(tenant_id, period, register)
    except Exception as e:
        _business_error(e)
    return Response(content=text, media_type="text/csv",
                    headers={"Content-Disposition": f'attachment; filename="vat_{register}_{period}.csv"'})
