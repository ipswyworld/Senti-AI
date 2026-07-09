# intelligence/domain_intelligence/insurance/knowledge_base.py
#
# Superpacks — insurance domain. The regulatory/conceptual layer behind
# the `ins.*` tools already in core::tools::registry (premium_calc,
# loss_ratio, combined_ratio, solvency_margin, reinsurance, mortality_table,
# ira_return, expense_ratio, claims_triangle, life_valuation).

KNOWLEDGE_BASE = {
    "ira_regulation": {
        "name": "Insurance Regulatory Authority (IRA) Oversight",
        "regulatory_basis": "Insurance Act (Cap 487)",
        "authority": "Insurance Regulatory Authority (IRA)",
        "description": (
            "IRA licenses and supervises all insurers, reinsurers, and intermediaries "
            "operating in Kenya, sets minimum capital/solvency requirements, and mandates "
            "periodic statutory returns (the 'IRA return' the ins.ira_return tool computes "
            "against)."
        ),
        "common_edge_cases": [
            "Composite insurers (life + general) face separate solvency requirements per business class, not one blended figure.",
        ],
        "reporting_cadence": "Quarterly and annual statutory returns to IRA.",
    },
    "solvency_margin": {
        "name": "Solvency Margin Requirement",
        "regulatory_basis": "Insurance Act, Risk-Based Capital framework",
        "authority": "Insurance Regulatory Authority (IRA)",
        "description": (
            "Insurers must maintain admissible assets in excess of liabilities by a minimum "
            "margin, calibrated to the risk profile of the business under Kenya's Risk-Based "
            "Capital (RBC) framework rather than a flat statutory minimum alone."
        ),
        "common_edge_cases": [
            "Non-admissible assets (e.g. certain related-party receivables) must be excluded from the solvency calculation even though they appear on the balance sheet.",
        ],
        "reporting_cadence": "Quarterly.",
    },
    "loss_and_combined_ratios": {
        "name": "Loss Ratio and Combined Ratio",
        "regulatory_basis": "Standard actuarial/underwriting practice, referenced in IRA returns",
        "authority": "Insurance Regulatory Authority (IRA) / industry standard",
        "description": (
            "Loss ratio (claims incurred / premiums earned) measures underwriting performance "
            "in isolation; combined ratio adds the expense ratio on top, giving the full "
            "picture of whether underwriting itself is profitable before investment income."
        ),
        "common_edge_cases": [
            "A combined ratio under 100% means underwriting profit; over 100% means the insurer is relying on investment income to be profitable overall — a common point of confusion when reading these ratios in isolation.",
        ],
        "reporting_cadence": "Ongoing management metric, reported quarterly/annually.",
    },
    "reinsurance_treaties": {
        "name": "Reinsurance Arrangements",
        "regulatory_basis": "Insurance Act, IRA reinsurance guidelines",
        "authority": "Insurance Regulatory Authority (IRA)",
        "description": (
            "Kenyan insurers are required to cede a portion of certain risks to reinsurers "
            "(historically including compulsory cessions to Kenya Reinsurance Corporation for "
            "some classes) — treaty (proportional/non-proportional) vs facultative reinsurance "
            "have different capital-relief and reporting implications."
        ),
        "common_edge_cases": [
            "Facultative reinsurance is negotiated per-risk and doesn't automatically provide the same capital relief a standing treaty arrangement does — verify treaty terms before assuming standard relief.",
        ],
        "reporting_cadence": "Per treaty renewal cycle, typically annual.",
    },
}


def list_topics() -> list[str]:
    return list(KNOWLEDGE_BASE.keys())
