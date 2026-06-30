# senti_ml/docgen/generators/financial_statements_gen.py
# Full financial statements package: P&L + Balance Sheet + Cash Flow

from datetime import datetime
from ..renderers.pptx_renderer import PPTXBuilder
from ..renderers.html_renderer import render_html
from ..renderers.pdf_renderer  import render_pdf


async def generate_financial_statements_pdf(
    income_statement: dict,
    balance_sheet:    dict,
    cash_position:    dict,
    tenant:           dict,
    period_from:      str,
    period_to:        str,
) -> bytes:
    context = {
        "income_statement":  income_statement,
        "balance_sheet":     balance_sheet,
        "cash_position":     cash_position,
        "tenant":            tenant,
        "period_from":       period_from,
        "period_to":         period_to,
        "document_title":    f"Financial Statements — {period_from} to {period_to}",
        "now":               datetime.now().strftime("%d %b %Y %H:%M"),
    }
    html = render_html("financial_statements.html", context)
    return render_pdf(html)


async def generate_board_pack_pptx(
    income_statement: dict,
    balance_sheet:    dict,
    cash_position:    dict,
    kpis:             list[dict],
    tenant:           dict,
    period:           str,
    narrative:        str = "",
) -> bytes:
    """
    Generate a board pack PPTX with:
    - Cover slide
    - Executive KPI summary
    - P&L summary table
    - Balance sheet summary
    - Cash position
    - Narrative / commentary
    """
    builder = PPTXBuilder(
        title       = f"{tenant.get('name', 'Board Pack')}",
        subtitle    = f"Management Accounts — {period}",
        tenant_name = tenant.get("name", ""),
    )

    builder.add_cover_slide()
    builder.add_section_slide("Executive Summary", f"Management accounts for {period}")

    # KPI slide
    builder.add_kpi_slide("Key Performance Indicators", kpis[:4])

    # P&L summary
    is_data = income_statement
    pl_rows = [
        ["Revenue",      f"KES {is_data.get('total_revenue', 0):,.0f}",  ""],
        ["Cost of Sales",f"KES {is_data.get('total_cogs', 0):,.0f}",     ""],
        ["Gross Profit", f"KES {is_data.get('gross_profit', 0):,.0f}",   f"{is_data.get('gross_margin', 0):.1f}%"],
        ["Operating Expenses", f"KES {is_data.get('total_opex', 0):,.0f}", ""],
        ["EBIT",         f"KES {is_data.get('ebit', 0):,.0f}",           ""],
        ["Net Profit",   f"KES {is_data.get('net_profit', 0):,.0f}",     f"{is_data.get('net_margin', 0):.1f}%"],
    ]
    builder.add_table_slide(
        "Income Statement Summary",
        ["Line Item", "Amount", "Margin"],
        pl_rows,
    )

    # Balance sheet summary
    bs_data = balance_sheet
    bs_rows = [
        ["Total Assets",       f"KES {bs_data.get('total_assets', 0):,.0f}"],
        ["Total Liabilities",  f"KES {bs_data.get('total_liabilities', 0):,.0f}"],
        ["Total Equity",       f"KES {bs_data.get('total_equity', 0):,.0f}"],
        ["Balanced",           "Yes" if bs_data.get("balanced") else "No"],
    ]
    builder.add_table_slide("Balance Sheet Summary", ["Item", "Amount"], bs_rows)

    # Cash position
    cp_rows = [[a["name"], a["account_type"].upper(), f"KES {a['current_balance']:,.0f}"]
               for a in cash_position.get("accounts", [])]
    builder.add_kpi_slide("Cash Position", [
        {"label": "Total Cash",   "value": f"KES {cash_position.get('total_kes', 0):,.0f}",  "unit": ""},
        {"label": "M-Pesa Float", "value": f"KES {cash_position.get('mpesa_float', 0):,.0f}", "unit": ""},
        {"label": "Bank Total",   "value": f"KES {cash_position.get('bank_total', 0):,.0f}",  "unit": ""},
    ])

    # Narrative
    if narrative:
        builder.add_text_slide("Management Commentary", narrative)

    return builder.build()


async def generate_annual_report_zip(
    income_statement:   dict,
    balance_sheet:      dict,
    cash_position:      dict,
    payroll_summary:    dict,
    kpis:               list[dict],
    tenant:             dict,
    year:               str,
    narrative:          str = "",
) -> bytes:
    """Generate a full annual report ZIP: PDF statements + Board pack PPTX."""
    import io, zipfile

    statements_pdf = await generate_financial_statements_pdf(
        income_statement, balance_sheet, cash_position,
        tenant, f"{year}-01", f"{year}-12",
    )
    board_pack_pptx = await generate_board_pack_pptx(
        income_statement, balance_sheet, cash_position,
        kpis, tenant, year, narrative,
    )

    buf = io.BytesIO()
    with zipfile.ZipFile(buf, "w", zipfile.ZIP_DEFLATED) as zf:
        zf.writestr(f"financial_statements_{year}.pdf", statements_pdf)
        zf.writestr(f"board_pack_{year}.pptx",          board_pack_pptx)
    buf.seek(0)
    return buf.read()
