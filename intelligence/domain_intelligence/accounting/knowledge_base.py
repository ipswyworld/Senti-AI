# intelligence/domain_intelligence/accounting/knowledge_base.py
#
# Track 2 Wave 3.17: Superpacks — the standards/reasoning layer behind the
# GL/journal/ledger mechanics already live in `core::ledger` and the
# `gl_accounts`/`gl_journal_entries` schema (Track 1-era migrations).

KNOWLEDGE_BASE = {
    "double_entry": {
        "name": "Double-Entry Bookkeeping",
        "regulatory_basis": "IFRS / IAS conceptual framework; Companies Act 2015 (Kenya) requires proper books of account",
        "authority": "International Accounting Standards Board (IASB); Institute of Certified Public Accountants of Kenya (ICPAK)",
        "description": (
            "Every transaction recorded as equal and offsetting debit/credit entries across "
            "at least two accounts — the structural invariant `gl_journal_entries`/"
            "`gl_journal_lines` enforce (a journal's lines must sum to zero)."
        ),
        "common_edge_cases": [
            "Multi-currency transactions require a functional-currency translation at the transaction date's rate, with resulting FX gain/loss posted separately — a common source of unbalanced journals when handled incorrectly.",
        ],
    },
    "accrual_basis": {
        "name": "Accrual Basis of Accounting",
        "regulatory_basis": "IFRS/IAS 1 (Presentation of Financial Statements)",
        "authority": "International Accounting Standards Board (IASB)",
        "description": (
            "Revenue and expenses recognized when earned/incurred, not when cash changes "
            "hands — the standard basis for IFRS-compliant financial statements, distinct "
            "from cash-basis accounting some micro/small businesses use informally."
        ),
        "common_edge_cases": [
            "A business using cash-basis records internally but needing to file IFRS-compliant statements (e.g. for a bank loan application) needs an explicit accrual adjustment/conversion, not just a relabeling.",
        ],
    },
    "revenue_recognition": {
        "name": "Revenue Recognition (IFRS 15)",
        "regulatory_basis": "IFRS 15 — Revenue from Contracts with Customers",
        "authority": "International Accounting Standards Board (IASB)",
        "description": (
            "Five-step model: identify the contract, identify performance obligations, "
            "determine transaction price, allocate the price to obligations, recognize "
            "revenue as each obligation is satisfied — replaces the older "
            "risk-and-rewards-transfer model."
        ),
        "common_edge_cases": [
            "Multi-element arrangements (e.g. a SaaS subscription bundled with implementation services) require allocating transaction price across distinct performance obligations, recognized on different schedules — a common source of premature revenue recognition when treated as one lump payment.",
        ],
    },
    "expected_credit_loss_provisioning": {
        "name": "Provision for Doubtful Debts (IFRS 9, non-bank context)",
        "regulatory_basis": "IFRS 9 simplified approach for trade receivables",
        "authority": "International Accounting Standards Board (IASB)",
        "description": (
            "Non-financial-institution businesses apply IFRS 9's simplified expected-credit-"
            "loss approach to trade receivables — a provision matrix based on aging buckets "
            "and historical loss rates, distinct from the full staged ECL model banks use "
            "(see the banking domain's ifrs9_ecl entry)."
        ),
        "common_edge_cases": [],
    },
    "reconciliation": {
        "name": "Bank/GL Reconciliation",
        "regulatory_basis": "Standard internal control practice; ISA 315 (auditor's risk assessment considers reconciliation controls)",
        "authority": "Institute of Certified Public Accountants of Kenya (ICPAK) / International Auditing and Assurance Standards Board (IAASB)",
        "description": (
            "Periodic matching of the bank statement balance against the GL cash account "
            "balance, identifying and explaining every difference (outstanding checks, "
            "deposits in transit, bank fees not yet recorded) — a core control weakness area "
            "auditors specifically test."
        ),
        "common_edge_cases": [
            "Unreconciled differences that persist across multiple periods are a red flag for either a control failure or, in worse cases, concealment of a discrepancy — this is exactly the kind of anomaly `audit.duplicate_detect`/`audit.journal_risk` (Track 1 tools) are meant to help surface.",
        ],
    },
}


def list_topics() -> list[str]:
    return list(KNOWLEDGE_BASE.keys())
