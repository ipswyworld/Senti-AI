# senti_ml/docgen/test_docgen_additions.py
# Verification tests for ESG and Interactive HTML document generators

import asyncio
import os
from pathlib import Path
from datetime import date

import senti_ml.docgen.renderers.pdf_renderer as pdf_renderer

# Mock render_pdf if WeasyPrint is not available (e.g., on Windows without native GObject DLLs)
if not pdf_renderer.WEASYPRINT_AVAILABLE:
    print("WARNING: WeasyPrint is not available. Mocking render_pdf for tests...")
    pdf_renderer.render_pdf = lambda html, base_url=None: b"%PDF-1.4 mock pdf content"

from senti_ml.docgen.generators.esg_gen import generate_esg_report_pdf, generate_esg_report_pptx
from senti_ml.docgen.generators.interactive_html_gen import generate_financial_dashboard_html, generate_business_health_html

SCRATCH_DIR = Path(__file__).parent.parent.parent / "scratch"


def setup_scratch():
    SCRATCH_DIR.mkdir(parents=True, exist_ok=True)


async def test_generators():
    print("Setting up test payloads...")
    setup_scratch()

    tenant = {
        "name": "Acme Africa Limited",
        "kra_pin": "A001234567B",
    }

    esg = {
        "period_year": 2026,
        "period_type": "annual",
        "status": "published",
        "assurance_provider": "SGS Kenya",
        "energy_kwh": 125000.0,
        "renewable_pct": 45.5,
        "carbon_tonnes": 34.2,
        "water_m3": 1200.0,
        "recycled_pct": 60.0,
        "waste_tonnes": 12.5,
        "total_employees": 150,
        "female_pct": 38.5,
        "local_hire_pct": 95.0,
        "training_hrs": 450.0,
        "community_kes": 500000.0,
        "lost_time_injuries": 0,
        "board_size": 9,
        "independent_directors_pct": 66.7,
        "female_board_pct": 33.3,
        "audit_committee": True,
        "whistleblower": True,
        "anti_corruption": True,
        "iso_certifications": ["ISO 14001", "ISO 9001"],
        "sdg_alignment": [7, 8, 12, 13],
        "gri_standards": ["GRI 302", "GRI 305", "GRI 401"],
        "narrative": {
            "ceo_message": "We are proud of our sustainability achievements in 2026.",
            "environmental": "We reduced emissions by 15% through solar installation.",
            "social": "We maintained our zero-injury workplace standard.",
            "governance": "Our board remains committed to high governance standards."
        }
    }

    income_statement = {
        "total_revenue": 12000000.0,
        "total_cogs": 5000000.0,
        "gross_profit": 7000000.0,
        "total_opex": 3000000.0,
        "net_profit": 4000000.0,
        "gross_margin": 58.3,
        "net_margin": 33.3,
        "ebit": 4500000.0,
        "revenue": [
            {"name": "Pharmacy Sales", "net_movement": -8000000.0},
            {"name": "Clinic Consultation", "net_movement": -4000000.0}
        ],
        "opex": [
            {"name": "Salaries & Wages", "net_movement": -1500000.0},
            {"name": "Rent", "net_movement": -800000.0},
            {"name": "Utilities", "net_movement": -700000.0}
        ]
    }

    balance_sheet = {
        "total_assets": 15000000.0,
        "total_liabilities": 5000000.0,
        "total_equity": 10000000.0,
        "balanced": True
    }

    cash_position = {
        "total_kes": 4500000.0,
        "mpesa_float": 1500000.0,
        "accounts": [
            {"name": "KCB Operating Acc", "current_balance": 2000000.0},
            {"name": "Equity Business Acc", "current_balance": 1000000.0},
            {"name": "M-Pesa Till", "current_balance": 1500000.0}
        ]
    }

    health_data = {
        "score": 82.5,
        "grade": "A-",
        "period": "Q2 2026",
        "factors": [
            {"name": "Liquidity", "score": 90.0, "status": "excellent"},
            {"name": "Profitability", "score": 85.0, "status": "good"},
            {"name": "Solvency", "score": 75.0, "status": "good"},
            {"name": "Efficiency", "score": 80.0, "status": "good"}
        ]
    }

    # 1. Test ESG PDF Generation
    print("Testing generate_esg_report_pdf...")
    pdf_bytes = await generate_esg_report_pdf(esg, tenant)
    assert len(pdf_bytes) > 0, "PDF bytes should not be empty"
    assert pdf_bytes.startswith(b"%PDF"), "Should start with PDF magic bytes"
    pdf_path = SCRATCH_DIR / "esg_report.pdf"
    with open(pdf_path, "wb") as f:
        f.write(pdf_bytes)
    print(f"  Saved PDF to {pdf_path}")

    # 2. Test ESG PPTX Generation
    print("Testing generate_esg_report_pptx...")
    pptx_bytes = await generate_esg_report_pptx(esg, tenant)
    assert len(pptx_bytes) > 0, "PPTX bytes should not be empty"
    pptx_path = SCRATCH_DIR / "esg_report.pptx"
    with open(pptx_path, "wb") as f:
        f.write(pptx_bytes)
    print(f"  Saved PPTX to {pptx_path}")

    # 3. Test Interactive Financial Dashboard HTML Generation
    print("Testing generate_financial_dashboard_html...")
    dashboard_html = await generate_financial_dashboard_html(
        income_statement, balance_sheet, cash_position, tenant, "2026-01-01", "2026-06-30"
    )
    assert len(dashboard_html) > 0, "HTML string should not be empty"
    assert "<!DOCTYPE html>" in dashboard_html, "Should be valid HTML shell"
    assert "Acme Africa Limited" in dashboard_html
    dashboard_path = SCRATCH_DIR / "financial_dashboard.html"
    with open(dashboard_path, "w", encoding="utf-8") as f:
        f.write(dashboard_html)
    print(f"  Saved Dashboard HTML to {dashboard_path}")

    # 4. Test Business Health Score HTML Generation
    print("Testing generate_business_health_html...")
    health_html = await generate_business_health_html(health_data, tenant)
    assert len(health_html) > 0, "HTML string should not be empty"
    assert "<!DOCTYPE html>" in health_html
    assert "Business Health Score" in health_html
    health_path = SCRATCH_DIR / "business_health.html"
    with open(health_path, "w", encoding="utf-8") as f:
        f.write(health_html)
    print(f"  Saved Health HTML to {health_path}")

    print("\nALL DOCUMENT GENERATOR TESTS PASSED SUCCESSFULLY!")


if __name__ == "__main__":
    asyncio.run(test_generators())
