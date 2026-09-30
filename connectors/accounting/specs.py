"""Column-alias specs for QuickBooks-style and Sage-style CSV exports.

These are the header names each product commonly emits for the list/report
exports named below; matching is case/punctuation-insensitive. A column that
is not listed here is ignored. Required fields are enforced at file level
(missing column => the whole file is rejected with a clear message) and again
per row (blank value => that row is rejected).

`required` entries that are tuples mean "at least one of these columns must exist".

Kinds
  accounts       chart of accounts
  customers      customer list
  suppliers      vendor / supplier list
  invoices       sales invoices (A/R)
  bills          supplier bills (A/P)
  payments       customer payments received (applied to invoices)
  bill_payments  supplier payments made (applied to bills)
"""
from __future__ import annotations

QB, SAGE = "quickbooks", "sage"

KIND_ORDER = ["accounts", "customers", "suppliers", "invoices", "bills", "payments", "bill_payments"]

_PARTY_COMMON = {
    "kra_pin": ["Tax ID", "Tax Number", "KRA PIN", "PIN", "VAT Reg Number", "VAT Registration Number", "Tax Registration Number"],
    "currency": ["Currency", "Curr"],
}

SPECS: dict[str, dict] = {
    "accounts": {
        "required": ["name", "type"],
        QB: {
            "code": ["Accnt. #", "Account #", "Account Number", "Number"],
            "name": ["Account", "Account Name", "Name"],
            "type": ["Type", "Account Type"],
            "detail_type": ["Detail Type"],
            "balance": ["Balance", "Balance Total", "Total Balance"],
            "currency": ["Currency"],
        },
        SAGE: {
            "code": ["Account Code", "Ledger Account", "Nominal Code", "Nominal", "A/C", "Code", "Account Ref"],
            "name": ["Name", "Account Name", "Account Description", "Description"],
            "type": ["Category", "Account Type", "Type", "Ledger Type"],
            "balance": ["Balance", "Closing Balance"],
            "currency": ["Currency"],
        },
    },
    "customers": {
        "required": [("name", "ref")],
        QB: {"name": ["Customer", "Customer Name", "Display Name", "Name"], **_PARTY_COMMON},
        SAGE: {
            "ref": ["Customer Ref", "Account Ref", "Customer Code", "Account Number", "A/C Ref", "Customer Account"],
            "name": ["Name", "Customer Name", "Company Name", "Company"],
            **_PARTY_COMMON,
        },
    },
    "suppliers": {
        "required": [("name", "ref")],
        QB: {"name": ["Vendor", "Vendor Name", "Supplier", "Display Name", "Name"], **_PARTY_COMMON},
        SAGE: {
            "ref": ["Supplier Ref", "Account Ref", "Supplier Code", "Account Number", "A/C Ref", "Supplier Account"],
            "name": ["Name", "Supplier Name", "Company Name", "Company"],
            **_PARTY_COMMON,
        },
    },
    "invoices": {
        "required": ["number", "date", "total", ("customer", "customer_ref")],
        QB: {
            "number": ["Num", "No.", "No", "Invoice No.", "Invoice #", "Invoice Number", "Invoice No"],
            "customer": ["Customer", "Customer Name", "Name"],
            "date": ["Date", "Invoice Date", "Txn Date"],
            "due_date": ["Due Date"],
            "total": ["Amount", "Total", "Total Amount"],
            "open_balance": ["Open Balance", "Balance"],
            "status": ["Status"],
            "txn_type": ["Transaction Type", "Type"],
            "currency": ["Currency"],
        },
        SAGE: {
            "number": ["Invoice Number", "Invoice No", "Invoice No.", "Doc No", "Document No", "Reference"],
            "customer_ref": ["Customer Ref", "Account Ref", "Customer Code", "A/C Ref", "Customer Account"],
            "customer": ["Customer Name", "Customer"],
            "date": ["Date", "Invoice Date", "Transaction Date"],
            "due_date": ["Due Date"],
            "net": ["Net Amount", "Net", "Net Total"],
            "tax": ["Tax Amount", "VAT", "Tax", "VAT Amount"],
            "total": ["Gross Amount", "Gross", "Total", "Invoice Total", "Total Amount"],
            "open_balance": ["Outstanding", "Outstanding Amount", "Balance", "Amount Outstanding"],
            "status": ["Status"],
            "txn_type": ["Transaction Type", "Doc Type", "Type"],
            "currency": ["Currency", "Curr"],
        },
    },
    "bills": {
        "required": ["number", "date", "total", ("supplier", "supplier_ref")],
        QB: {
            "number": ["Bill No.", "Bill No", "Bill Number", "Num", "Ref No.", "Ref No", "Number", "No."],
            "supplier": ["Vendor", "Vendor Name", "Supplier", "Name"],
            "date": ["Date", "Bill Date", "Txn Date"],
            "due_date": ["Due Date"],
            "total": ["Amount", "Total", "Total Amount", "Original Amount"],
            "open_balance": ["Open Balance", "Balance"],
            "status": ["Status"],
            "txn_type": ["Transaction Type", "Type"],
            "currency": ["Currency"],
        },
        SAGE: {
            "number": ["Invoice Number", "Supplier Invoice No", "Supplier Invoice Number", "Bill Number", "Invoice No", "Doc No", "Reference"],
            "supplier_ref": ["Supplier Ref", "Account Ref", "Supplier Code", "A/C Ref", "Supplier Account"],
            "supplier": ["Supplier Name", "Supplier"],
            "date": ["Date", "Invoice Date", "Transaction Date"],
            "due_date": ["Due Date"],
            "net": ["Net Amount", "Net", "Net Total"],
            "tax": ["Tax Amount", "VAT", "Tax", "VAT Amount"],
            "total": ["Gross Amount", "Gross", "Total", "Invoice Total", "Total Amount"],
            "open_balance": ["Outstanding", "Outstanding Amount", "Balance", "Amount Outstanding"],
            "status": ["Status"],
            "txn_type": ["Transaction Type", "Doc Type", "Type"],
            "currency": ["Currency", "Curr"],
        },
    },
    "payments": {
        "required": ["date", "amount", ("customer", "customer_ref")],
        QB: {
            "date": ["Date", "Payment Date"],
            "reference": ["Ref No.", "Ref No", "Num", "Payment #", "Reference", "Reference No."],
            "customer": ["Customer", "Customer Name", "Received From", "Name"],
            "invoice": ["Invoice", "Invoice No.", "Invoice #", "Invoice Number", "Applied To"],
            "method": ["Payment Method", "Method"],
            "deposit_to": ["Deposit To", "Deposit To Account"],
            "amount": ["Amount", "Payment Amount", "Total"],
            "currency": ["Currency"],
        },
        SAGE: {
            "date": ["Date", "Payment Date", "Receipt Date"],
            "reference": ["Reference", "Receipt No", "Receipt Number", "Payment Reference"],
            "customer_ref": ["Customer Ref", "Account Ref", "Customer Code", "A/C Ref", "Customer Account"],
            "customer": ["Customer Name", "Customer"],
            "invoice": ["Invoice Number", "Invoice No", "Invoice No.", "Invoice"],
            "method": ["Payment Method", "Method", "Payment Type"],
            "deposit_to": ["Bank Account", "Bank", "Bank Ref"],
            "amount": ["Amount", "Payment Amount", "Gross Amount", "Total"],
            "currency": ["Currency", "Curr"],
        },
    },
    "bill_payments": {
        "required": ["date", "amount", ("supplier", "supplier_ref")],
        QB: {
            "date": ["Date", "Payment Date"],
            "reference": ["Ref No.", "Ref No", "Num", "Check No.", "Payment #", "Reference"],
            "supplier": ["Vendor", "Vendor Name", "Payee", "Supplier", "Name"],
            "bill": ["Bill No.", "Bill No", "Bill Number", "Bill", "Applied To", "Invoice"],
            "method": ["Payment Method", "Method"],
            "deposit_to": ["Bank Account", "Account", "Payment Account"],
            "amount": ["Amount", "Payment Amount", "Total"],
            "currency": ["Currency"],
        },
        SAGE: {
            "date": ["Date", "Payment Date"],
            "reference": ["Reference", "Payment Reference", "Cheque No"],
            "supplier_ref": ["Supplier Ref", "Account Ref", "Supplier Code", "A/C Ref", "Supplier Account"],
            "supplier": ["Supplier Name", "Supplier"],
            "bill": ["Invoice Number", "Supplier Invoice No", "Bill Number", "Invoice No", "Invoice"],
            "method": ["Payment Method", "Method", "Payment Type"],
            "deposit_to": ["Bank Account", "Bank", "Bank Ref"],
            "amount": ["Amount", "Payment Amount", "Gross Amount", "Total"],
            "currency": ["Currency", "Curr"],
        },
    },
}


def dialect_specs(kind: str) -> dict[str, dict]:
    s = SPECS[kind]
    return {QB: s[QB], SAGE: s[SAGE]}
