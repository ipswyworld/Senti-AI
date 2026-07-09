# intelligence/domain_intelligence/pensions/knowledge_base.py
#
# Superpacks — pensions domain, backing the PensionQuery intent
# (fee/src/types.rs) beyond NSSF's mandatory-minimum layer (covered in
# taxation/knowledge_base.py) — this domain covers voluntary/occupational
# retirement schemes.

KNOWLEDGE_BASE = {
    "occupational_retirement_schemes": {
        "name": "Occupational Retirement Benefits Schemes",
        "regulatory_basis": "Retirement Benefits Act 1997",
        "authority": "Retirement Benefits Authority (RBA)",
        "description": (
            "Employer-sponsored schemes (defined benefit or defined contribution) registered "
            "and regulated separately from mandatory NSSF — contributions to a registered "
            "scheme up to a statutory limit are tax-deductible, distinct from NSSF's own "
            "mandatory contribution structure."
        ),
        "common_edge_cases": [
            "An employer with a registered occupational scheme meeting minimum standards may qualify for NSSF Tier II contracting-out — conflating the two contribution streams is a common payroll error.",
        ],
    },
    "individual_retirement_funds": {
        "name": "Individual Retirement Benefits Schemes (Personal Pension Plans)",
        "regulatory_basis": "Retirement Benefits Act 1997",
        "authority": "Retirement Benefits Authority (RBA)",
        "description": (
            "Voluntary personal pension plans for individuals (including the self-employed, "
            "who have no employer-sponsored scheme available) with the same tax-deductible "
            "contribution treatment as occupational schemes up to the statutory limit."
        ),
        "common_edge_cases": [
            "Self-employed individuals often assume they have no pension-related tax relief available since they lack an employer — individual schemes exist precisely to close that gap.",
        ],
    },
    "retirement_benefit_access_rules": {
        "name": "Rules for Accessing Retirement Benefits",
        "regulatory_basis": "Retirement Benefits Act 1997, RBA regulations",
        "authority": "Retirement Benefits Authority (RBA)",
        "description": (
            "Full access is generally restricted until the scheme's normal retirement age; "
            "early withdrawal (e.g. on leaving employment before retirement age) is typically "
            "limited to a portion of accrued benefits, with the remainder preserved in the "
            "scheme or transferred to another registered scheme."
        ),
        "common_edge_cases": [
            "Withdrawing before the qualifying retirement age (rather than transferring to another registered scheme) commonly triggers a less favorable tax treatment than an on-schedule retirement withdrawal — a frequent point of member confusion.",
        ],
    },
}


def list_topics() -> list[str]:
    return list(KNOWLEDGE_BASE.keys())
