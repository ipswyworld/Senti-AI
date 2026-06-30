# senti_ml/docgen/generators/payslip_gen.py

from datetime import datetime
from ..renderers.html_renderer import render_html
from ..renderers.pdf_renderer  import render_pdf


async def generate_payslip_pdf(slip: dict, employee: dict, run: dict, tenant: dict) -> bytes:
    html = render_html("payslip.html", {
        "slip":           slip,
        "employee":       employee,
        "run":            run,
        "tenant":         tenant,
        "document_title": f"Payslip — {employee.get('first_name')} {employee.get('last_name')} — {slip.get('period')}",
        "now":            datetime.now().strftime("%d %b %Y %H:%M"),
    })
    return render_pdf(html)


async def generate_payroll_zip(slips: list[dict], employees: dict, run: dict, tenant: dict) -> bytes:
    """Generate a ZIP file containing all payslips for a payroll run."""
    import io, zipfile
    buf = io.BytesIO()
    with zipfile.ZipFile(buf, "w", zipfile.ZIP_DEFLATED) as zf:
        for slip in slips:
            emp = employees.get(slip["employee_id"], {})
            pdf = await generate_payslip_pdf(slip, emp, run, tenant)
            filename = f"payslip_{emp.get('employee_number', slip['employee_id'])}_{slip['period']}.pdf"
            zf.writestr(filename, pdf)
    buf.seek(0)
    return buf.read()
