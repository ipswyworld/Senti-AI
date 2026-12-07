# senti_ml/docgen/docgen_main.py — complete with all endpoints

import os, uuid, logging
from datetime import date, datetime
from typing import Optional
import asyncpg
from fastapi import FastAPI, HTTPException, Query
from fastapi.middleware.cors import CORSMiddleware
from fastapi.responses import StreamingResponse, Response
from dotenv import load_dotenv
import io

load_dotenv()
logger       = logging.getLogger("docgen")
DATABASE_URL = os.getenv("DATABASE_URL", "")

app = FastAPI(title="Senti DocGen", version="1.0.0")
app.add_middleware(CORSMiddleware, allow_origins=["*"], allow_methods=["*"], allow_headers=["*"])

_db: Optional[asyncpg.Pool] = None

from .generators.invoice_gen             import generate_invoice_pdf, generate_invoice_html
from .generators.payslip_gen             import generate_payslip_pdf, generate_payroll_zip
from .generators.financial_statements_gen import (
    generate_financial_statements_pdf,
    generate_board_pack_pptx,
    generate_annual_report_zip,
)
from .generators.tax_certificate_gen     import generate_p9_certificate, generate_vat_return_pdf
from .generators.esg_gen             import generate_esg_report_pdf, generate_esg_report_pptx
from .generators.interactive_html_gen import (
    generate_financial_dashboard_html,
    generate_business_health_html,
)
from fastapi.responses import HTMLResponse


@app.on_event("startup")
async def startup():
    global _db
    if DATABASE_URL:
        _db = await asyncpg.create_pool(DATABASE_URL, min_size=2, max_size=8)
    logger.info("DocGen started — port 8319")


@app.get("/health")
async def health():
    return {"status": "ok", "service": "Senti DocGen v1", "renderers": ["WeasyPrint", "python-pptx", "Jinja2"]}


# ── INVOICE ───────────────────────────────────────────────────

@app.post("/generate/invoice/pdf")
async def invoice_pdf(body: dict):
    pdf = await generate_invoice_pdf(body.get("invoice", {}), body.get("tenant", {}))
    return Response(content=pdf, media_type="application/pdf",
                    headers={"Content-Disposition": f"attachment; filename=invoice_{body.get('invoice', {}).get('invoice_number', 'doc')}.pdf"})


@app.post("/generate/invoice/html")
async def invoice_html(body: dict):
    html = await generate_invoice_html(body.get("invoice", {}), body.get("tenant", {}))
    return Response(content=html, media_type="text/html")


# ── PAYSLIP ───────────────────────────────────────────────────

@app.post("/generate/payslip/pdf")
async def payslip_pdf(body: dict):
    pdf = await generate_payslip_pdf(
        body.get("slip", {}), body.get("employee", {}),
        body.get("run", {}), body.get("tenant", {}),
    )
    emp = body.get("employee", {})
    filename = f"payslip_{emp.get('employee_number', 'emp')}_{body.get('slip', {}).get('period', '')}.pdf"
    return Response(content=pdf, media_type="application/pdf",
                    headers={"Content-Disposition": f"attachment; filename={filename}"})


@app.post("/generate/payroll/zip")
async def payroll_zip(body: dict):
    """Generate ZIP of all payslips for a payroll run."""
    run_id = body.get("run_id")
    tenant = body.get("tenant", {})

    if not _db or not run_id:
        raise HTTPException(400, "run_id and database required")

    # A-60: was looked up by run_id alone, so any caller could download another business's payslips (with bank
    # account and KRA PIN). The gateway pins tenant_id into the body; the run must belong to it.
    tenant_id = body.get("tenant_id")
    if not tenant_id:
        raise HTTPException(400, "tenant_id required")
    run = await _db.fetchrow(
        "SELECT * FROM payroll_runs WHERE run_id = $1 AND tenant_id = $2", uuid.UUID(run_id), tenant_id
    )
    if not run:
        raise HTTPException(404, "payroll run not found")
    slips = await _db.fetch(
        """SELECT ps.*, e.first_name, e.last_name, e.employee_number, e.kra_pin,
                  e.payment_method, e.mpesa_number, e.bank_name, e.bank_account
           FROM payroll_slips ps
           JOIN employees e ON e.employee_id = ps.employee_id
           WHERE ps.run_id = $1""",
        uuid.UUID(run_id),
    )

    employees_map = {str(s["employee_id"]): dict(s) for s in slips}
    slips_list    = [dict(s) for s in slips]

    zip_bytes = await generate_payroll_zip(slips_list, employees_map, dict(run), tenant)
    return Response(
        content  = zip_bytes,
        media_type = "application/zip",
        headers  = {"Content-Disposition": f"attachment; filename=payroll_{dict(run).get('period', '')}.zip"},
    )


# ── FINANCIAL STATEMENTS ──────────────────────────────────────

@app.post("/generate/financial-statements/pdf")
async def financial_statements_pdf(body: dict):
    pdf = await generate_financial_statements_pdf(
        body.get("income_statement", {}),
        body.get("balance_sheet", {}),
        body.get("cash_position", {}),
        body.get("tenant", {}),
        body.get("period_from", ""),
        body.get("period_to", ""),
    )
    return Response(content=pdf, media_type="application/pdf",
                    headers={"Content-Disposition": "attachment; filename=financial_statements.pdf"})


@app.post("/generate/board-pack/pptx")
async def board_pack_pptx(body: dict):
    pptx = await generate_board_pack_pptx(
        body.get("income_statement", {}),
        body.get("balance_sheet", {}),
        body.get("cash_position", {}),
        body.get("kpis", []),
        body.get("tenant", {}),
        body.get("period", ""),
        body.get("narrative", ""),
    )
    period = body.get("period", "pack")
    return Response(
        content    = pptx,
        media_type = "application/vnd.openxmlformats-officedocument.presentationml.presentation",
        headers    = {"Content-Disposition": f"attachment; filename=board_pack_{period}.pptx"},
    )


@app.post("/generate/annual-report/zip")
async def annual_report_zip(body: dict):
    zip_bytes = await generate_annual_report_zip(
        body.get("income_statement", {}),
        body.get("balance_sheet", {}),
        body.get("cash_position", {}),
        body.get("payroll_summary", {}),
        body.get("kpis", []),
        body.get("tenant", {}),
        body.get("year", str(date.today().year)),
        body.get("narrative", ""),
    )
    year = body.get("year", str(date.today().year))
    return Response(content=zip_bytes, media_type="application/zip",
                    headers={"Content-Disposition": f"attachment; filename=annual_report_{year}.zip"})


# ── TAX CERTIFICATES ──────────────────────────────────────────

@app.post("/generate/tax/p9")
async def p9_certificate(body: dict):
    pdf = await generate_p9_certificate(
        body.get("employee", {}),
        body.get("slip_summary", {}),
        body.get("tenant", {}),
        body.get("year", str(date.today().year)),
    )
    emp  = body.get("employee", {})
    year = body.get("year", str(date.today().year))
    return Response(content=pdf, media_type="application/pdf",
                    headers={"Content-Disposition": f"attachment; filename=p9_{emp.get('employee_number', 'emp')}_{year}.pdf"})


@app.post("/generate/tax/vat-return")
async def vat_return_pdf(body: dict):
    pdf = await generate_vat_return_pdf(
        body.get("vat_summary", {}),
        body.get("tenant", {}),
        body.get("period", ""),
    )
    return Response(content=pdf, media_type="application/pdf",
                    headers={"Content-Disposition": f"attachment; filename=vat_return_{body.get('period', '')}.pdf"})


# ── ESG REPORT ────────────────────────────────────────────────

@app.post("/generate/esg/pdf")
async def esg_pdf(body: dict):
    pdf = await generate_esg_report_pdf(body.get("esg", {}), body.get("tenant", {}))
    year = body.get("esg", {}).get("period_year", "")
    return Response(content=pdf, media_type="application/pdf",
                    headers={"Content-Disposition": f"attachment; filename=esg_report_{year}.pdf"})


@app.post("/generate/esg/pptx")
async def esg_pptx(body: dict):
    pptx = await generate_esg_report_pptx(body.get("esg", {}), body.get("tenant", {}))
    year = body.get("esg", {}).get("period_year", "")
    return Response(
        content=pptx,
        media_type="application/vnd.openxmlformats-officedocument.presentationml.presentation",
        headers={"Content-Disposition": f"attachment; filename=esg_report_{year}.pptx"},
    )


# ── HTML INTERACTIVE REPORTS ──────────────────────────────────

@app.post("/generate/html/financial-dashboard")
async def financial_dashboard_html(body: dict):
    html = await generate_financial_dashboard_html(
        body.get("income_statement", {}),
        body.get("balance_sheet", {}),
        body.get("cash_position", {}),
        body.get("tenant", {}),
        body.get("period_from", ""),
        body.get("period_to", ""),
    )
    period_from = body.get("period_from", "")
    return Response(
        content=html, media_type="text/html",
        headers={"Content-Disposition": f"attachment; filename=financial_dashboard_{period_from}.html"},
    )


@app.post("/generate/html/business-health")
async def business_health_html(body: dict):
    html = await generate_business_health_html(
        body.get("health_data", {}),
        body.get("tenant", {}),
    )
    return Response(
        content=html, media_type="text/html",
        headers={"Content-Disposition": "attachment; filename=business_health.html"},
    )


if __name__ == "__main__":
    import uvicorn
    uvicorn.run(app, host="0.0.0.0", port=8319, log_level="info")
