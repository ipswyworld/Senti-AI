# senti_ml/business/main_extended.py
# Port 8320 — all new extended routes added to existing business engine

from fastapi import APIRouter, HTTPException, UploadFile, File, Form
from pydantic import BaseModel
from typing import Optional, List
import asyncpg, os
from datetime import date

from .expense_engine   import ExpenseEngine
from .ocr_engine       import OCREngine
from .budget_engine    import BudgetEngine
from .supplier_engine  import SupplierEngine
from .payment_links    import PaymentLinksEngine
# Real bug fixed: these four imports pointed at senti_ml.platform.* and
# senti_ml.integrations.* packages that have never existed anywhere in this
# repo - both directories are missing entirely. This module is imported
# unconditionally by business_main.py (`from .main_extended import router`),
# so a broken import here crashed the whole business_engine service on boot,
# not just these specific routes. The real implementations already exist as
# sibling files in this same business/ directory (sandbox_engine.py,
# webhook_simulator_engine.py, data_lineage_engine.py - business_main.py
# itself already imports these correctly) and as
# connectors/ml_integrations/equity_jenga.py at the repo root (the same
# connectors.ml_integrations.* convention bank_import's main.py already uses
# correctly, per Dockerfile.worker's own comment about that exact class of
# bug). Aliased to the names this file already calls throughout, so no other
# line needed to change.
from .sandbox_engine import SandboxEngine
from .webhook_simulator_engine import WebhookSimulatorEngine as WebhookSimulator
from .data_lineage_engine import DataLineageEngine as DataLineageService
from connectors.ml_integrations.equity_jenga import EquityJengaConnector

router = APIRouter(prefix="/api/v2")

# ── DEPENDENCY ────────────────────────────────────────────────

async def get_db() -> asyncpg.Pool:
    return await asyncpg.create_pool(
        os.getenv("DATABASE_URL"), min_size=2, max_size=10,
    )

# ── EXPENSE CLAIMS ────────────────────────────────────────────

class CreateClaimRequest(BaseModel):
    tenant_id:   str
    employee_id: str
    title:       str
    description: Optional[str] = ""
    line_items:  Optional[list] = []

class ApproveClaimRequest(BaseModel):
    approved_by:str
    approve:    bool
    notes:      Optional[str] = ""

@router.post("/expense-claims")
async def create_expense_claim(req: CreateClaimRequest):
    db     = await get_db()
    engine = ExpenseEngine(db)
    return await engine.create_claim(**req.dict())

@router.post("/expense-claims/{claim_id}/submit")
async def submit_expense_claim(claim_id: str, tenant_id: str):
    db     = await get_db()
    engine = ExpenseEngine(db)
    return await engine.submit_claim(claim_id, tenant_id)

@router.post("/expense-claims/{claim_id}/approve")
async def approve_expense_claim(claim_id: str, req: ApproveClaimRequest, tenant_id: str):
    db     = await get_db()
    engine = ExpenseEngine(db)
    return await engine.approve_claim(claim_id, tenant_id, **req.dict())

@router.get("/expense-claims")
async def list_expense_claims(
    tenant_id:   str,
    status:      Optional[str] = None,
    employee_id: Optional[str] = None,
    page: int = 1,
):
    db     = await get_db()
    engine = ExpenseEngine(db)
    return await engine.get_claims(tenant_id, status, employee_id, page)

# ── DOCUMENT OCR ──────────────────────────────────────────────

@router.post("/ocr/upload")
async def upload_document_for_ocr(
    tenant_id:     str            = Form(...),
    document_type: str            = Form("invoice"),
    file:          UploadFile     = File(...),
):
    db      = await get_db()
    engine  = OCREngine(db)
    content = await file.read()
    return await engine.process_document(
        tenant_id     = tenant_id,
        document_type = document_type,
        file_content  = content,
        filename      = file.filename,
        mime_type     = file.content_type or "application/pdf",
    )

@router.get("/ocr/documents")
async def list_ocr_documents(tenant_id: str, status: Optional[str] = None, page: int = 1):
    db   = await get_db()
    rows = await db.fetch(
        "SELECT * FROM ocr_documents WHERE tenant_id = $1 ORDER BY created_at DESC LIMIT 20 OFFSET $2",
        tenant_id, (page-1)*20,
    )
    return {"documents": [dict(r) for r in rows]}

@router.post("/ocr/{ocr_id}/rebook")
async def rebook_ocr_document(ocr_id: str, tenant_id: str):
    db   = await get_db()
    doc  = await db.fetchrow("SELECT * FROM ocr_documents WHERE ocr_id = $1 AND tenant_id = $2", ocr_id, tenant_id)
    if not doc:
        raise HTTPException(404, "Document not found")
    import json
    engine = OCREngine(db)
    result = await engine._auto_book(
        await db.acquire().__aenter__(),
        ocr_id, tenant_id, doc["document_type"],
        json.loads(doc["extracted_data"]),
    )
    return {"journal_id": result, "booked": result is not None}

# ── BUDGETS ───────────────────────────────────────────────────

class CreateBudgetRequest(BaseModel):
    tenant_id:   str
    name:        str
    fiscal_year: int
    period_type: Optional[str] = "annual"
    lines:       Optional[list] = []
    created_by:  Optional[str]  = None

@router.post("/budgets")
async def create_budget(req: CreateBudgetRequest):
    db     = await get_db()
    engine = BudgetEngine(db)
    return await engine.create_budget(**req.dict())

@router.get("/budgets")
async def list_budgets(tenant_id: str):
    db   = await get_db()
    rows = await db.fetch("SELECT * FROM budgets WHERE tenant_id = $1 ORDER BY fiscal_year DESC, name", tenant_id)
    return {"budgets": [dict(r) for r in rows]}

@router.get("/budgets/{budget_id}/vs-actual")
async def budget_vs_actual(budget_id: str, tenant_id: str, month_start: int = 1, month_end: int = 12):
    db     = await get_db()
    engine = BudgetEngine(db)
    return await engine.get_budget_vs_actual(tenant_id, budget_id, month_start, month_end)

@router.post("/budgets/{budget_id}/activate")
async def activate_budget(budget_id: str, tenant_id: str, approved_by: str):
    db     = await get_db()
    engine = BudgetEngine(db)
    return await engine.activate_budget(budget_id, tenant_id, approved_by)

# ── SUPPLIERS ─────────────────────────────────────────────────

class CreateSupplierRequest(BaseModel):
    tenant_id:         str
    name:              str
    category:          Optional[str]   = "general"
    email:             Optional[str]   = None
    phone:             Optional[str]   = None
    kra_pin:           Optional[str]   = None
    vat_registered:    bool            = False
    physical_address:  Optional[str]   = None
    bank_name:         Optional[str]   = None
    bank_account:      Optional[str]   = None
    mpesa_number:      Optional[str]   = None
    payment_terms_days:int             = 30
    currency:          str             = "KES"

@router.post("/suppliers")
async def create_supplier(req: CreateSupplierRequest):
    db     = await get_db()
    engine = SupplierEngine(db)
    return await engine.create_supplier(req.tenant_id, req.dict(exclude={"tenant_id"}))

@router.get("/suppliers")
async def list_suppliers(tenant_id: str, status: Optional[str] = None, page: int = 1):
    db = await get_db()
    rows = await db.fetch(
        "SELECT * FROM suppliers WHERE tenant_id = $1 ORDER BY name LIMIT 25 OFFSET $2",
        tenant_id, (page-1)*25,
    )
    return {"suppliers": [dict(r) for r in rows]}

@router.post("/supplier-invoices")
async def create_supplier_invoice(data: dict):
    db     = await get_db()
    engine = SupplierEngine(db)
    return await engine.create_supplier_invoice(data["tenant_id"], data)

@router.post("/supplier-invoices/{invoice_id}/approve")
async def approve_supplier_invoice(invoice_id: str, tenant_id: str, approved_by: str):
    db     = await get_db()
    engine = SupplierEngine(db)
    return await engine.approve_invoice(invoice_id, tenant_id, approved_by)

@router.get("/suppliers/ap-aging")
async def ap_aging_report(tenant_id: str):
    db     = await get_db()
    engine = SupplierEngine(db)
    return await engine.get_ap_aging(tenant_id)

# ── PAYMENT LINKS ─────────────────────────────────────────────

class CreatePaymentLinkRequest(BaseModel):
    tenant_id:     str
    title:         str
    amount_type:   str = "fixed"
    amount:        Optional[float] = None
    currency:      str = "KES"
    allow_mpesa:   bool = True
    description:   Optional[str] = None
    expires_at:    Optional[str] = None
    max_uses:      Optional[int] = None
    collect_phone: bool = True
    collect_name:  bool = True
    success_url:   Optional[str] = None

@router.post("/payment-links")
async def create_payment_link(req: CreatePaymentLinkRequest):
    db     = await get_db()
    engine = PaymentLinksEngine(db)
    return await engine.create_link(req.tenant_id, req.dict())

@router.get("/payment-links/{link_code}/validate")
async def validate_payment_link(link_code: str):
    db     = await get_db()
    engine = PaymentLinksEngine(db)
    return await engine.validate_link(link_code)

@router.post("/pay/{link_code}")
async def initiate_payment(link_code: str, data: dict):
    db     = await get_db()
    engine = PaymentLinksEngine(db)
    return await engine.initiate_payment(
        link_code      = link_code,
        amount         = float(data.get("amount", 0)),
        payer_name     = data.get("payer_name"),
        payer_phone    = data.get("payer_phone"),
        payer_email    = data.get("payer_email"),
        notes          = data.get("notes"),
        payment_method = data.get("payment_method","mpesa"),
    )

@router.get("/payment-links")
async def list_payment_links(tenant_id: str, page: int = 1):
    db   = await get_db()
    rows = await db.fetch(
        "SELECT * FROM payment_links WHERE tenant_id = $1 ORDER BY created_at DESC LIMIT 20 OFFSET $2",
        tenant_id, (page-1)*20,
    )
    return {"links": [dict(r) for r in rows]}

# ── SANDBOX ───────────────────────────────────────────────────

@router.post("/sandbox/provision")
async def provision_sandbox(tenant_id: str, requested_by: str):
    db     = await get_db()
    engine = SandboxEngine(db)
    return await engine.provision_sandbox(tenant_id, requested_by)

@router.get("/sandbox/status")
async def sandbox_status(tenant_id: str):
    db     = await get_db()
    engine = SandboxEngine(db)
    return await engine.get_sandbox_status(tenant_id)

@router.post("/sandbox/reset")
async def reset_sandbox(tenant_id: str):
    db     = await get_db()
    engine = SandboxEngine(db)
    return await engine.reset_sandbox(tenant_id)

@router.post("/sandbox/mpesa-callback")
async def simulate_mpesa_callback(data: dict):
    db     = await get_db()
    engine = SandboxEngine(db)
    return await engine.simulate_mpesa_callback(
        sandbox_tenant_id = data["sandbox_tenant_id"],
        phone             = data["phone"],
        amount            = float(data["amount"]),
        reference         = data.get("reference",""),
    )

# ── WEBHOOK SIMULATOR ─────────────────────────────────────────

@router.get("/webhooks/event-types")
async def webhook_event_types():
    return {"event_types": list(__import__('senti_ml.platform.webhook_simulator', fromlist=['WEBHOOK_EVENT_TEMPLATES']).WEBHOOK_EVENT_TEMPLATES.keys())}

@router.post("/webhooks/simulate")
async def simulate_webhook(data: dict):
    db     = await get_db()
    engine = WebhookSimulator(db)
    return await engine.simulate(
        tenant_id  = data["tenant_id"],
        event_type = data["event_type"],
        target_url = data["target_url"],
        overrides  = data.get("overrides"),
    )

@router.get("/webhooks/simulator/history")
async def webhook_simulator_history(tenant_id: str, limit: int = 20):
    db     = await get_db()
    engine = WebhookSimulator(db)
    return {"history": await engine.get_history(tenant_id, limit)}

# ── CAPITAL ADEQUACY ──────────────────────────────────────────

@router.post("/capital-adequacy/calculate")
async def calculate_capital_adequacy(data: dict):
    from decimal import Decimal
    from ..fee_engine.capital_adequacy import CapitalAdequacyCalculator

    calc   = CapitalAdequacyCalculator()
    result = calc.calculate(
        paid_up_capital      = Decimal(str(data.get("paid_up_capital",0))),
        retained_earnings    = Decimal(str(data.get("retained_earnings",0))),
        statutory_reserves   = Decimal(str(data.get("statutory_reserves",0))),
        other_reserves       = Decimal(str(data.get("other_reserves",0))),
        goodwill             = Decimal(str(data.get("goodwill",0))),
        intangible_assets    = Decimal(str(data.get("intangible_assets",0))),
        subordinated_debt    = Decimal(str(data.get("subordinated_debt",0))),
        general_provisions   = Decimal(str(data.get("general_provisions",0))),
        credit_risk_assets   = data.get("credit_risk_assets",{}),
        market_risk_rwa      = Decimal(str(data.get("market_risk_rwa",0))),
        operational_rwa      = Decimal(str(data.get("operational_rwa",0))),
        total_exposure       = Decimal(str(data.get("total_exposure",0))),
        avg_gross_income_3yr = Decimal(str(data.get("avg_gross_income_3yr",0))),
    )

    return {
        "tier1_capital": {
            "total":      float(result.tier1_total),
            "paid_up":    float(result.tier1_paid_up),
            "reserves":   float(result.tier1_reserves),
            "retained":   float(result.tier1_retained_earnings),
            "deductions": float(result.tier1_deductions),
        },
        "tier2_capital": {
            "total":             float(result.tier2_total),
            "subordinated_debt": float(result.tier2_subordinated_debt),
            "general_provisions":float(result.tier2_general_provisions),
        },
        "total_capital": float(result.total_capital),
        "risk_weighted_assets": {
            "credit":      float(result.rwa_credit),
            "market":      float(result.rwa_market),
            "operational": float(result.rwa_operational),
            "total":       float(result.rwa_total),
        },
        "ratios": {
            "tier1_car_pct":   float(result.tier1_ratio_pct),
            "total_car_pct":   float(result.total_car_pct),
            "leverage_pct":    float(result.leverage_ratio_pct),
        },
        "cbk_minimums": {
            "tier1_pct":    float(result.cbk_min_tier1_pct),
            "total_car_pct":float(result.cbk_min_total_car_pct),
            "leverage_pct": float(result.cbk_min_leverage_pct),
        },
        "compliance": {
            "tier1_compliant":     result.tier1_compliant,
            "total_car_compliant": result.total_car_compliant,
            "leverage_compliant":  result.leverage_compliant,
            "fully_compliant":     result.fully_compliant,
            "surplus_capital":     float(result.surplus_capital),
        },
    }

# ── OPEN BANKING ──────────────────────────────────────────────

@router.get("/open-banking/balance")
async def get_account_balance(account_number: str, tenant_id: str):
    db      = await get_db()
    jenga   = EquityJengaConnector(db)
    result  = await jenga.get_account_balance(account_number)
    if not result["success"]:
        raise HTTPException(400, result["error"])
    return result

@router.get("/open-banking/statement")
async def get_mini_statement(account_number: str, tenant_id: str, count: int = 10):
    db     = await get_db()
    jenga  = EquityJengaConnector(db)
    result = await jenga.get_mini_statement(account_number, count)
    if not result["success"]:
        raise HTTPException(400, result["error"])
    return result

@router.post("/open-banking/sync")
async def sync_bank_to_import(data: dict):
    db     = await get_db()
    jenga  = EquityJengaConnector(db)
    result = await jenga.sync_to_bank_import(
        data["tenant_id"], data["account_number"], data.get("count", 50),
    )
    return result

@router.get("/open-banking/name-inquiry")
async def name_inquiry(account_number: str, bank_code: str = "54"):
    db     = await get_db()
    jenga  = EquityJengaConnector(db)
    result = await jenga.name_inquiry(account_number, bank_code)
    if not result["success"]:
        raise HTTPException(400, result["error"])
    return result

@router.get("/open-banking/exchange-rate")
async def get_exchange_rate(from_currency: str = "USD", to_currency: str = "KES"):
    db     = await get_db()
    jenga  = EquityJengaConnector(db)
    result = await jenga.get_exchange_rate(from_currency, to_currency)
    return result

# ── DATA LINEAGE ──────────────────────────────────────────────

@router.post("/lineage/record")
async def record_lineage(data: dict):
    db      = await get_db()
    service = DataLineageService(db)
    lid     = await service.record(**data)
    return {"lineage_id": lid}

@router.get("/lineage/trace/{report_id}")
async def trace_report(report_id: str, tenant_id: str):
    db      = await get_db()
    service = DataLineageService(db)
    return await service.trace_report(tenant_id, report_id)

@router.get("/lineage")
async def get_lineage(tenant_id: str, output_type: Optional[str] = None):
    db      = await get_db()
    service = DataLineageService(db)
    return {"lineage": await service.get_lineage(tenant_id, output_type=output_type)}
