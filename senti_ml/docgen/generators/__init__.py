# senti_ml/docgen/generators/__init__.py
# Document Generators

from .invoice_gen import generate_invoice_pdf, generate_invoice_html
from .payslip_gen import generate_payslip_pdf, generate_payroll_zip
from .financial_statements_gen import (
    generate_financial_statements_pdf,
    generate_board_pack_pptx,
    generate_annual_report_zip,
)
from .tax_certificate_gen import generate_p9_certificate, generate_vat_return_pdf
from .esg_gen import generate_esg_report_pdf, generate_esg_report_pptx
from .interactive_html_gen import generate_financial_dashboard_html, generate_business_health_html

__all__ = [
    "generate_invoice_pdf",
    "generate_invoice_html",
    "generate_payslip_pdf",
    "generate_payroll_zip",
    "generate_financial_statements_pdf",
    "generate_board_pack_pptx",
    "generate_annual_report_zip",
    "generate_p9_certificate",
    "generate_vat_return_pdf",
    "generate_esg_report_pdf",
    "generate_esg_report_pptx",
    "generate_financial_dashboard_html",
    "generate_business_health_html",
]
