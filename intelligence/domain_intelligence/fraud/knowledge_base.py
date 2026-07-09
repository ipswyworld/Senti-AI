# intelligence/domain_intelligence/fraud/knowledge_base.py
# Superpacks — fraud domain, distinct from aml/ (money laundering
# typologies) — this covers fraud against the business itself (internal
# and customer-facing), backing the fraud_analyst Digital Worker persona.

KNOWLEDGE_BASE = {
    "occupational_fraud_triangle": {
        "name": "The Fraud Triangle",
        "regulatory_basis": "Standard forensic accounting/criminology framework, referenced in ISA 240",
        "authority": "ACFE (Association of Certified Fraud Examiners) / ISA 240",
        "description": (
            "Pressure (financial need), opportunity (weak controls), and rationalization "
            "(self-justification) are the three conditions criminology research finds "
            "co-occurring in most occupational fraud cases — control design should target "
            "reducing opportunity specifically, since pressure and rationalization are largely "
            "outside an employer's direct control."
        ),
        "common_edge_cases": [
            "A trusted long-tenured employee with unchecked authority (a common opportunity-maximizing condition) is statistically a higher fraud risk profile than the 'suspicious new hire' stereotype, despite intuition often running the other way.",
        ],
    },
    "payment_fraud_typologies": {
        "name": "Payment Fraud Typologies",
        "regulatory_basis": "General fraud-prevention practice, referenced in CBK guidelines",
        "authority": "Central Bank of Kenya (CBK) / general practice",
        "description": (
            "Account takeover, social engineering (including SIM-swap fraud, particularly "
            "relevant given M-Pesa's SIM-tied model), invoice/payee-detail fraud (a fraudster "
            "impersonating a legitimate supplier to redirect a real payment), and synthetic "
            "identity fraud (a fabricated identity built from real and fake data elements) are "
            "the dominant payment fraud patterns."
        ),
        "common_edge_cases": [
            "Sentinel's Behavioral Engine (deviation from a subject's own historical transaction pattern) is specifically well-suited to catching account-takeover — the account itself is 'real,' only the controlling party changed.",
        ],
    },
    "invoice_and_procurement_fraud": {
        "name": "Invoice and Procurement Fraud",
        "regulatory_basis": "General forensic accounting practice",
        "authority": "ACFE / general practice",
        "description": (
            "Shell-vendor fraud (a fictitious supplier created to receive payments for goods/"
            "services never delivered), duplicate invoice submission, and bid-rigging in "
            "procurement are the classic procurement fraud patterns — audit.duplicate_detect "
            "directly targets the duplicate-invoice pattern."
        ),
        "common_edge_cases": [
            "A shell vendor is often deliberately designed to look like a legitimate small supplier (a registered business name, a bank account) — detection typically needs cross-referencing against the approving employee's own personal/family details, not transaction data alone.",
        ],
    },
}


def list_topics() -> list[str]:
    return list(KNOWLEDGE_BASE.keys())
