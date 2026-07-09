# intelligence/domain_intelligence/business/knowledge_base.py
# Superpacks — general business domain, backing the BusinessQuery intent
# (broader/more general than the specialized finance/accounting/legal domains).

KNOWLEDGE_BASE = {
    "business_registration_pathway": {
        "name": "Business Registration Pathway in Kenya",
        "regulatory_basis": "Business Registration Service Act 2015",
        "authority": "Business Registration Service (BRS), via the eCitizen platform",
        "description": (
            "Business name search/reservation → registration → KRA PIN registration → "
            "single business permit from the relevant county → sector-specific licenses (if "
            "applicable) is the general pathway — most steps are now handled through the "
            "eCitizen digital platform rather than in-person filing."
        ),
        "common_edge_cases": [
            "County-level business permits are a separate requirement from national-level company registration — a nationally registered company still needs a county single business permit to legally operate premises in that county.",
        ],
    },
    "sme_growth_stages": {
        "name": "SME Growth Stage Framework",
        "regulatory_basis": "General business/management practice",
        "authority": "General practice",
        "description": (
            "Startup (product-market fit focus) → growth (scaling operations/systems) → "
            "maturity (efficiency/margin focus) → renewal-or-decline is the standard framework "
            "— the right advice (e.g. whether to prioritize growth spend vs. cost discipline) "
            "genuinely depends on which stage a business is actually in, not a one-size-fits-"
            "all recommendation."
        ),
        "common_edge_cases": [
            "A business can be in growth stage for one product line and maturity for another simultaneously — applying a single stage-based framework to the whole entity can misdiagnose a genuinely mixed situation.",
        ],
    },
    "working_capital_management": {
        "name": "Working Capital Management",
        "regulatory_basis": "General finance practice",
        "authority": "General practice",
        "description": (
            "The cash conversion cycle (days inventory + days receivables - days payables) "
            "measures how long cash is tied up in operations — shortening it (faster "
            "collections, slower payments, leaner inventory) frees cash without needing new "
            "financing, distinct from fee.runway's point-in-time cash-buffer view."
        ),
        "common_edge_cases": [
            "Aggressively extending payment terms to suppliers to shorten the cash conversion cycle can damage supplier relationships/terms over time — it's a genuine trade-off, not a free lever to pull indefinitely.",
        ],
    },
}


def list_topics() -> list[str]:
    return list(KNOWLEDGE_BASE.keys())
