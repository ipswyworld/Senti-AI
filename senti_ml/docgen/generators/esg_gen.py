# senti_ml/docgen/generators/esg_gen.py
# ESG report generator — PDF and PPTX formats

from datetime import datetime
from ..renderers.html_renderer import render_html
from ..renderers.pdf_renderer  import render_pdf
from ..renderers.pptx_renderer import PPTXBuilder


async def generate_esg_report_pdf(esg: dict, tenant: dict) -> bytes:
    html = render_html("esg_report.html", {
        "esg":            esg,
        "tenant":         tenant,
        "document_title": f"ESG Report {esg.get('period_year', '')}",
        "now":            datetime.now().strftime("%d %b %Y"),
    })
    return render_pdf(html)


async def generate_esg_report_pptx(esg: dict, tenant: dict) -> bytes:
    year = esg.get("period_year", datetime.now().year)
    builder = PPTXBuilder(
        title       = f"ESG Report {year}",
        subtitle    = "Environmental, Social and Governance Performance",
        tenant_name = tenant.get("name", ""),
    )
    builder.add_cover_slide()
    builder.add_section_slide("Environmental Performance")
    builder.add_kpi_slide("Environmental KPIs", [
        {"label": "Energy Consumption",   "value": f"{esg.get('energy_kwh', 0):,.0f}", "unit": "kWh"},
        {"label": "Carbon Emissions",     "value": f"{esg.get('carbon_tonnes', 0):,.1f}", "unit": "tCO2e"},
        {"label": "Water Usage",          "value": f"{esg.get('water_m3', 0):,.0f}", "unit": "m3"},
        {"label": "Renewable Energy",     "value": f"{esg.get('renewable_pct', 0):.1f}", "unit": "%"},
    ])
    builder.add_section_slide("Social Performance")
    builder.add_kpi_slide("Social KPIs", [
        {"label": "Total Employees",      "value": str(esg.get("total_employees", 0)), "unit": ""},
        {"label": "Female Employees",     "value": f"{esg.get('female_pct', 0):.1f}", "unit": "%"},
        {"label": "Training Hours",       "value": f"{esg.get('training_hrs', 0):,.0f}", "unit": "hrs"},
        {"label": "Community Investment", "value": f"KES {esg.get('community_kes', 0):,.0f}", "unit": ""},
    ])
    builder.add_section_slide("Governance Performance")
    narrative = esg.get("narrative", {})
    builder.add_text_slide(
        "CEO Message",
        narrative.get("ceo_message", ""),
    )
    builder.add_text_slide(
        "UN SDG Alignment",
        f"Aligned to SDGs: {', '.join(str(s) for s in esg.get('sdg_alignment', []))}",
        bullet_points=[
            f"GRI Standards: {', '.join(esg.get('gri_standards', []))}",
            f"Assurance: {esg.get('assurance_provider', 'None')}",
        ],
    )
    return builder.build()
