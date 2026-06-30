# senti_ml/docgen/generators/invoice_gen.py

from datetime import datetime
from ..renderers.html_renderer import render_html
from ..renderers.pdf_renderer  import render_pdf


async def generate_invoice_pdf(invoice: dict, tenant: dict) -> bytes:
    html = render_html("invoice.html", {
        "invoice":        invoice,
        "tenant":         tenant,
        "document_title": f"Invoice {invoice.get('invoice_number', '')}",
        "now":            datetime.now().strftime("%d %b %Y %H:%M"),
    })
    return render_pdf(html)


async def generate_invoice_html(invoice: dict, tenant: dict) -> str:
    return render_html("invoice.html", {
        "invoice":        invoice,
        "tenant":         tenant,
        "document_title": f"Invoice {invoice.get('invoice_number', '')}",
        "now":            datetime.now().strftime("%d %b %Y %H:%M"),
    })
