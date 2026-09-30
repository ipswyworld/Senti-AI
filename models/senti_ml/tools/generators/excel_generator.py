"""
Senti AI Document & Report Generator Worker + Auxiliary Mock Workers
Port 8301 /gen/*
OPTIONAL dev-only mock workers on ports 8300, 8302-8307: OFF by default. They return canned, fabricated results
(e.g. aml_status 'clear', stress_test_result 'compliant'), so they start only when SENTI_ENABLE_MOCK_WORKERS=1 AND
APP_ENV is development or testing, and every canned response carries "_mock": true.
"""
from fastapi import FastAPI, APIRouter
from pydantic import BaseModel, Field
import openpyxl
from openpyxl.styles import Font, PatternFill, Alignment, Border, Side
import os
import uuid
import json
import csv
import threading
import uvicorn
from pathlib import Path
from typing import Optional, Any, List, Dict
from datetime import datetime

app = FastAPI(title="Senti Generator Worker", version="2.0.0")

OUTPUT_DIR = Path(os.getenv("OUTPUT_DIR", "data/generated"))
OUTPUT_DIR.mkdir(parents=True, exist_ok=True)

# Styling Constants
SENTI_TEAL = "0D9488"
HEADER_BG = "1E293B"
HEADER_FONT = "FFFFFF"
ALT_ROW = "F8FAFC"
BORDER_COLOR = "E2E8F0"

def header_style():
    return {
        "font": Font(bold=True, color=HEADER_FONT, size=11),
        "fill": PatternFill("solid", fgColor=HEADER_BG),
        "alignment": Alignment(horizontal="center", vertical="center"),
    }

def apply_border(ws, min_row, max_row, min_col, max_col):
    side = Side(style="thin", color=BORDER_COLOR)
    border = Border(left=side, right=side, top=side, bottom=side)
    for row in ws.iter_rows(min_row=min_row, max_row=max_row, min_col=min_col, max_col=max_col):
        for cell in row:
            cell.border = border

def save_and_return(wb: openpyxl.Workbook, prefix: str) -> dict:
    filename = f"{prefix}_{datetime.now().strftime('%Y%m%d_%H%M%S')}_{uuid.uuid4().hex[:8]}.xlsx"
    path = OUTPUT_DIR / filename
    wb.save(path)
    return {
        "filename": filename,
        "path": str(path.absolute()),
        "size_kb": path.stat().st_size // 1024,
        "download_url": f"/api/v2/files/{filename}",
    }

# Dynamic Pydantic Base
class BaseGeneratorRequest(BaseModel):
    model_config = {"extra": "allow"}

# ── EXCEL ENDPOINTS ──────────────────────────────────────────

class LoanScheduleRequest(BaseGeneratorRequest):
    principal: float
    annual_rate_pct: float
    months: int
    borrower_name: Optional[str] = "Borrower"

@app.post("/gen/excel/loan_schedule")
async def loan_schedule(req: LoanScheduleRequest):
    wb = openpyxl.Workbook()
    ws = wb.active
    ws.title = "Loan Schedule"

    r = req.annual_rate_pct / 12 / 100
    n = req.months
    emi = (req.principal * r * (1+r)**n) / ((1+r)**n - 1) if r > 0 else req.principal / n

    # Title
    ws.merge_cells("A1:H1")
    title = ws["A1"]
    title.value = "LOAN AMORTIZATION SCHEDULE"
    title.font = Font(bold=True, size=14, color=HEADER_FONT)
    title.fill = PatternFill("solid", fgColor=HEADER_BG)
    title.alignment = Alignment(horizontal="center")

    # Summary Info
    summary = [
        ("Borrower:", req.borrower_name),
        ("Principal:", req.principal),
        ("Annual Rate:", f"{req.annual_rate_pct}%"),
        ("Tenure:", f"{req.months} Months"),
        ("Monthly EMI:", round(emi, 2)),
    ]
    for idx, (label, val) in enumerate(summary, start=3):
        ws.cell(row=idx, column=1, value=label).font = Font(bold=True)
        ws.cell(row=idx, column=2, value=val)

    # Headers
    headers = ["#", "Month", "Opening Balance", "EMI", "Principal Paid", "Interest Paid", "Closing Balance", "Cumulative Interest"]
    h_style = header_style()
    for col_idx, h in enumerate(headers, start=1):
        cell = ws.cell(row=9, column=col_idx, value=h)
        cell.font = h_style["font"]
        cell.fill = h_style["fill"]
        cell.alignment = h_style["alignment"]

    # Amortization rows
    balance = req.principal
    cum_interest = 0.0
    for i in range(1, n + 1):
        interest = balance * r
        principal_paid = emi - interest
        closing = balance - principal_paid
        cum_interest += interest

        row_idx = 9 + i
        ws.cell(row=row_idx, column=1, value=i)
        ws.cell(row=row_idx, column=2, value=f"Month {i}")
        ws.cell(row=row_idx, column=3, value=round(balance, 2))
        ws.cell(row=row_idx, column=4, value=round(emi, 2))
        ws.cell(row=row_idx, column=5, value=round(principal_paid, 2))
        ws.cell(row=row_idx, column=6, value=round(interest, 2))
        ws.cell(row=row_idx, column=7, value=round(max(0.0, closing), 2))
        ws.cell(row=row_idx, column=8, value=round(cum_interest, 2))

        balance = closing

    apply_border(ws, 9, 9 + n, 1, 8)
    return save_and_return(wb, "loan_schedule")

@app.post("/gen/excel/paye")
async def paye_schedule(req: BaseGeneratorRequest):
    wb = openpyxl.Workbook()
    ws = wb.active
    ws.title = "PAYE Schedule"
    ws["A1"] = "PAYE Deduction Schedule"
    ws["A1"].font = Font(bold=True, size=14)
    ws["A3"] = "Gross Salary"
    ws["B3"] = req.model_dump().get("gross", 50000.0)
    ws["A4"] = "PAYE Tax"
    ws["B4"] = req.model_dump().get("paye", 8000.0)
    return save_and_return(wb, "paye_schedule")

@app.post("/gen/excel/budget")
async def budget_template(req: BaseGeneratorRequest):
    wb = openpyxl.Workbook()
    ws = wb.active
    ws.title = "Budget"
    ws["A1"] = "Monthly Income & Expense Budget"
    ws["A1"].font = Font(bold=True, size=14)
    ws["A3"] = "Total Income"
    ws["B3"] = req.model_dump().get("income", 100000.0)
    return save_and_return(wb, "budget")

@app.post("/gen/excel/par")
async def par_report(req: BaseGeneratorRequest):
    wb = openpyxl.Workbook()
    ws = wb.active
    ws.title = "PAR Report"
    ws["A1"] = "Portfolio At Risk (PAR) Details"
    ws["A1"].font = Font(bold=True, size=14)
    ws["A3"] = "Total Portfolio"
    ws["B3"] = req.model_dump().get("portfolio", 10000000.0)
    ws["A4"] = "PAR 30 Amount"
    ws["B4"] = req.model_dump().get("overdue", 500000.0)
    return save_and_return(wb, "par_report")

@app.post("/gen/excel/model")
async def financial_model(req: BaseGeneratorRequest):
    wb = openpyxl.Workbook()
    ws = wb.active
    ws.title = "Financial Model"
    ws["A1"] = "3-Year Pro-Forma Financial Model"
    ws["A1"].font = Font(bold=True, size=14)
    return save_and_return(wb, "financial_model")

@app.post("/gen/excel/cashflow")
async def cashflow_forecast(req: BaseGeneratorRequest):
    wb = openpyxl.Workbook()
    ws = wb.active
    ws.title = "Cash Flow"
    ws["A1"] = "12-Month Cash Flow Forecast"
    ws["A1"].font = Font(bold=True, size=14)
    return save_and_return(wb, "cashflow")


# ── OTHER GENERATORS (Mock files to destination paths) ───────

def make_text_file(prefix: str, extension: str, content: str) -> dict:
    filename = f"{prefix}_{datetime.now().strftime('%Y%m%d_%H%M%S')}_{uuid.uuid4().hex[:8]}.{extension}"
    path = OUTPUT_DIR / filename
    with open(path, "w", encoding="utf-8") as f:
        f.write(content)
    return {
        "filename": filename,
        "path": str(path.absolute()),
        "size_kb": path.stat().st_size // 1024 or 1,
        "download_url": f"/api/v2/files/{filename}",
    }

@app.post("/gen/word/report")
async def word_report(req: BaseGeneratorRequest):
    return make_text_file("word_report", "docx", "Senti AI Document: Executive Report\nGenerated dynamically.")

@app.post("/gen/word/letter")
async def word_letter(req: BaseGeneratorRequest):
    return make_text_file("word_letter", "docx", "Senti AI Document: Memo/Letter\nGenerated dynamically.")

@app.post("/gen/word/audit")
async def word_audit_report(req: BaseGeneratorRequest):
    return make_text_file("word_audit_report", "docx", "Senti AI Document: Audit findings report\nGenerated dynamically.")

@app.post("/gen/pdf/summary")
async def pdf_summary(req: BaseGeneratorRequest):
    return make_text_file("pdf_summary", "pdf", "%PDF-1.4\n%Senti AI Document Summary PDF\nGenerated dynamically.")

@app.post("/gen/pdf/payslip")
async def pdf_payslip(req: BaseGeneratorRequest):
    return make_text_file("pdf_payslip", "pdf", "%PDF-1.4\n%Senti AI Payslip PDF\nGenerated dynamically.")

@app.post("/gen/pdf/offer")
async def pdf_offer_letter(req: BaseGeneratorRequest):
    return make_text_file("pdf_offer_letter", "pdf", "%PDF-1.4\n%Senti AI Loan Offer Letter PDF\nGenerated dynamically.")

@app.post("/gen/pptx/exec")
async def pptx_exec_summary(req: BaseGeneratorRequest):
    return make_text_file("pptx_exec_summary", "pptx", "PPTX format mock presentation.")

@app.post("/gen/pptx/board")
async def pptx_board_pack(req: BaseGeneratorRequest):
    return make_text_file("pptx_board_pack", "pptx", "PPTX board presentation pack.")

@app.post("/gen/chart/trend")
async def chart_trend(req: BaseGeneratorRequest):
    svg = '<svg viewBox="0 0 100 100"><path d="M10,90 L90,10" stroke="#0D9488" stroke-width="2"/></svg>'
    return make_text_file("chart_trend", "svg", svg)

@app.post("/gen/chart/bar")
async def chart_bar(req: BaseGeneratorRequest):
    svg = '<svg viewBox="0 0 100 100"><rect x="10" y="30" width="20" height="70" fill="#0D9488"/></svg>'
    return make_text_file("chart_bar", "svg", svg)

@app.post("/gen/chart/pie")
async def chart_pie(req: BaseGeneratorRequest):
    svg = '<svg viewBox="0 0 100 100"><circle cx="50" cy="50" r="40" fill="#0D9488"/></svg>'
    return make_text_file("chart_pie", "svg", svg)

@app.post("/gen/dashboard/bi")
async def dashboard_bi(req: BaseGeneratorRequest):
    html = "<html><head><title>Senti BI Dashboard</title></head><body><h1>BI Dashboard</h1></body></html>"
    return make_text_file("dashboard_bi", "html", html)

@app.post("/gen/csv/export")
async def csv_export(req: BaseGeneratorRequest):
    filename = f"csv_export_{datetime.now().strftime('%Y%m%d_%H%M%S')}_{uuid.uuid4().hex[:8]}.csv"
    path = OUTPUT_DIR / filename
    with open(path, "w", newline="", encoding="utf-8") as f:
        writer = csv.writer(f)
        writer.writerow(["Parameter", "Value"])
        for k, v in req.model_dump().items():
            writer.writerow([k, str(v)])
    return {
        "filename": filename,
        "path": str(path.absolute()),
        "size_kb": path.stat().st_size // 1024 or 1,
        "download_url": f"/api/v2/files/{filename}",
    }


# ── AUXILIARY MOCK SERVERS ───────────────────────────────────

aux_apps = {}

MOCK_NOTICE = "canned response from a mock worker; this is NOT real data"


def create_aux_app(name: str, responder, real_paths=()):
    """Mock worker app. Every response is labelled "_mock": true unless the path is in `real_paths`
    (the one branch that runs a genuine calculation), so a consumer can never mistake canned output
    for a real result."""
    app_instance = FastAPI(title=f"Senti Mock {name} Worker")

    @app_instance.post("/{path:path}")
    async def catch_all(path: str, req: Optional[Dict[str, Any]] = None):
        result = responder(path, req or {})
        if path in real_paths or not isinstance(result, dict):
            return result
        return {**result, "_mock": True, "_mock_notice": MOCK_NOTICE}

    return app_instance

# 1. Analytics App (8300)
def respond_analytics(path: str, req: Dict[str, Any]):
    if path in ("analytics/formula", "formula/run"):
        import sys
        sys.path.append(str(Path(__file__).parent.parent.parent))
        from tools.formulas.financial_calculator import calculator
        
        calc_name = req.get("calculator_name")
        if not calc_name:
            return {"error": "Missing 'calculator_name' in request params"}
        
        args = {k: v for k, v in req.items() if k != "calculator_name"}
        return calculator.run(calc_name, **args)

    return {
        "status": "success",
        "metric": path.split("/")[-1],
        "value": 182400.0,
        "breakdown": {"kes": 182400.0, "usd": 1403.0},
        "variance": 0.04,
        "ratios": {"profitability": 0.22, "roe": 0.16}
    }
aux_apps[8300] = create_aux_app("Analytics", respond_analytics, real_paths=("analytics/formula", "formula/run"))

# 2. Knowledge App (8302)
def respond_knowledge(path: str, req: Dict[str, Any]):
    return {
        "status": "success",
        "query": req.get("query", "general"),
        "results": [
            {
                "title": f"Kenya Finance Law Guideline regarding {path.split('/')[-1]}",
                "citation": "Finance Regulations 2025",
                "text": "The standard procedure requires verifying all inputs and applying the specified statutory deductions.",
                "score": 0.94
            }
        ]
    }
aux_apps[8302] = create_aux_app("Knowledge", respond_knowledge)

# 3. Document App (8303)
def respond_doc(path: str, req: Dict[str, Any]):
    return {
        "status": "success",
        "extracted_fields": {
            "invoice_number": "INV-2026-999",
            "vendor": "Senti Tech Solutions",
            "amount": 125000.0,
            "tax": 20000.0
        },
        "confidence": 0.99
    }
aux_apps[8303] = create_aux_app("Document", respond_doc)

# 4. Banking App (8304)
def respond_bank(path: str, req: Dict[str, Any]):
    return {
        "status": "success",
        "ratio": path.split("/")[-1],
        "capital_adequacy_ratio": 0.155,
        "liquidity_coverage_ratio": 1.25,
        "net_interest_margin": 0.045,
        "stress_test_result": "compliant"
    }
aux_apps[8304] = create_aux_app("Banking", respond_bank)

# 5. Insurance App (8305)
def respond_ins(path: str, req: Dict[str, Any]):
    return {
        "status": "success",
        "ratio": path.split("/")[-1],
        "combined_ratio": 0.94,
        "loss_ratio": 0.62,
        "solvency_margin": 1.78,
        "premium_calculated": 38000.0
    }
aux_apps[8305] = create_aux_app("Insurance", respond_ins)

# 6. Sacco App (8306)
def respond_sacco(path: str, req: Dict[str, Any]):
    return {
        "status": "success",
        "report": path.split("/")[-1],
        "par_30": 0.038,
        "dividends_payable": 720000.0,
        "sasra_compliance": "satisfactory"
    }
aux_apps[8306] = create_aux_app("Sacco", respond_sacco)

# 7. Audit App (8307)
def respond_audit(path: str, req: Dict[str, Any]):
    return {
        "status": "success",
        "check": path.split("/")[-1],
        "benfords_deviation": 0.008,
        "duplicates_detected": 0,
        "risk_score": 0.14,
        "aml_status": "clear"
    }
aux_apps[8307] = create_aux_app("Audit", respond_audit)


def start_aux_server(port: int, app_instance: FastAPI):
    config = uvicorn.Config(app_instance, host="127.0.0.1", port=port, log_level="warning")
    server = uvicorn.Server(config)
    t = threading.Thread(target=server.run, daemon=True)
    t.start()
    print(f"Background Mock Server running on port {port}")

def mock_workers_enabled() -> bool:
    """Explicit opt-in, dev/test only. Port 8300 is the REAL fee engine's port, and the canned
    compliance/financial answers must never be reachable by accident."""
    return os.getenv("SENTI_ENABLE_MOCK_WORKERS") == "1" and os.getenv("APP_ENV", "development") in ("development", "testing")


@app.on_event("startup")
async def startup_event():
    if not mock_workers_enabled():
        print("Mock auxiliary workers are OFF (set SENTI_ENABLE_MOCK_WORKERS=1 in development/testing to enable them).")
        return
    # Spin up auxiliary servers in daemon threads
    for port, app_inst in aux_apps.items():
        start_aux_server(port, app_inst)
    print("All Auxiliary Mock servers successfully initialized!")

if __name__ == "__main__":
    uvicorn.run(app, host="127.0.0.1", port=8301)
