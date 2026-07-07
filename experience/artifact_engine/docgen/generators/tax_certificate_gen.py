# senti_ml/docgen/generators/tax_certificate_gen.py

from datetime import datetime
from ..renderers.html_renderer import render_html
from ..renderers.pdf_renderer  import render_pdf


async def generate_p9_certificate(employee: dict, slip_summary: dict, tenant: dict, year: str) -> bytes:
    """
    Generate Kenya P9A tax certificate (annual PAYE summary for employee).
    Required by KRA — submitted by employer, given to employee for tax returns.
    """
    context = {
        "employee":       employee,
        "slip_summary":   slip_summary,
        "tenant":         tenant,
        "year":           year,
        "document_title": f"P9A Tax Certificate — {employee.get('first_name')} {employee.get('last_name')} — {year}",
        "now":            datetime.now().strftime("%d %b %Y %H:%M"),
    }
    html = render_html("p9_certificate.html", context)
    return render_pdf(html)


async def generate_vat_return_pdf(
    vat_summary: dict,
    tenant:      dict,
    period:      str,
) -> bytes:
    """Generate VAT return summary document for iTax filing reference."""
    html = render_html("vat_return.html", {
        "vat_summary":    vat_summary,
        "tenant":         tenant,
        "period":         period,
        "document_title": f"VAT Return Summary — {period}",
        "now":            datetime.now().strftime("%d %b %Y %H:%M"),
    })
    return render_pdf(html)
