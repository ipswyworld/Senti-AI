# intelligence/domain_intelligence/crm/knowledge_base.py
# Superpacks — CRM domain, backing the sales_assistant Digital Worker persona.

KNOWLEDGE_BASE = {
    "sales_pipeline_stages": {
        "name": "Standard Sales Pipeline Stages",
        "regulatory_basis": "General sales practice, not statute",
        "authority": "General CRM practice",
        "description": (
            "Lead → qualified opportunity → proposal → negotiation → closed-won/closed-lost "
            "is the common pipeline structure — conversion rate at each stage transition is "
            "the standard health metric, more informative than raw pipeline value alone since "
            "an inflated top-of-funnel with poor conversion isn't actually healthy."
        ),
        "common_edge_cases": [
            "Opportunities that sit unchanged in a stage for an unusually long time ('stalled deals') are a distinct risk signal from ordinary pipeline attrition and should be flagged separately in reporting.",
        ],
    },
    "customer_lifetime_value": {
        "name": "Customer Lifetime Value (CLV)",
        "regulatory_basis": "General CRM/finance practice",
        "authority": "General practice",
        "description": (
            "CLV (expected total revenue/profit from a customer relationship over its full "
            "duration) is a fundamentally different metric from a single transaction's value "
            "or even annual revenue — customer acquisition cost should be evaluated against "
            "CLV, not against first-year revenue alone."
        ),
        "common_edge_cases": [
            "CLV calculated on too short a historical window for a customer relationship still early in its lifecycle will systematically understate its eventual real value.",
        ],
    },
    "data_protection_in_crm": {
        "name": "Data Protection Obligations for CRM Data",
        "regulatory_basis": "Data Protection Act 2019 (see legal/ domain for the general obligation)",
        "authority": "Office of the Data Protection Commissioner (ODPC)",
        "description": (
            "A CRM system holding customer personal data is a data processing activity subject "
            "to the same Data Protection Act obligations as any other personal-data system — "
            "consent basis, retention limits, and data subject access rights all apply to CRM "
            "records specifically, not just to 'formal' compliance systems."
        ),
        "common_edge_cases": [
            "Marketing-consent status and general customer-relationship consent are often conflated in a single CRM opt-in field — a customer who consented to service communications hasn't necessarily consented to marketing, and treating the two as one field is a common compliance gap.",
        ],
    },
}


def list_topics() -> list[str]:
    return list(KNOWLEDGE_BASE.keys())
