# intelligence/domain_intelligence/bookkeeping/knowledge_base.py
# Superpacks — bookkeeping domain, backing the bookkeeper Digital Worker persona.

KNOWLEDGE_BASE = {
    "double_entry_fundamentals": {
        "name": "Double-Entry Bookkeeping Fundamentals",
        "regulatory_basis": "Universal accounting convention, referenced by IFRS/GAAP",
        "authority": "General accounting practice",
        "description": (
            "Every transaction affects at least two accounts with equal and opposite entries "
            "(debits = credits) — the trial balance's fundamental check is that total debits "
            "equal total credits; a mismatch signals a recording error somewhere, even before "
            "any specific account is examined."
        ),
        "common_edge_cases": [
            "A trial balance that balances (debits = credits) does NOT prove the entries are correct — offsetting errors (e.g. the same wrong amount posted to two different wrong accounts) can balance perfectly while still being wrong.",
        ],
    },
    "bank_reconciliation_process": {
        "name": "Bank Reconciliation Process",
        "regulatory_basis": "General bookkeeping practice",
        "authority": "General practice",
        "description": (
            "Reconciling the book balance against the bank statement balance, accounting for "
            "outstanding checks/deposits-in-transit and bank-only items (fees, interest) not "
            "yet recorded in the books, is a basic but essential control — an unreconciled "
            "account is a common place for errors or fraud to go undetected."
        ),
        "common_edge_cases": [
            "A reconciling item that persists unresolved across multiple periods (rather than clearing the following month) is itself a red flag worth investigating, not just a normal reconciliation artifact.",
        ],
    },
    "accruals_vs_cash_basis": {
        "name": "Accrual vs. Cash Basis Accounting",
        "regulatory_basis": "IFRS requires accrual basis; TOT/small-business tax filings may use cash basis",
        "authority": "ICPAK / KRA",
        "description": (
            "Accrual basis records revenue/expenses when earned/incurred (regardless of cash "
            "timing); cash basis records only when cash actually moves — a business can be "
            "profitable on an accrual basis while cash-poor (revenue recognized but not yet "
            "collected), which fee.runway's cash-focused view specifically exists to surface "
            "separately from accrual-basis profitability."
        ),
        "common_edge_cases": [
            "Mixing the two bases inconsistently within the same set of books (e.g. accruing expenses but recording revenue only on cash receipt) produces genuinely misleading financials, not just an unconventional-but-valid choice.",
        ],
    },
}


def list_topics() -> list[str]:
    return list(KNOWLEDGE_BASE.keys())
