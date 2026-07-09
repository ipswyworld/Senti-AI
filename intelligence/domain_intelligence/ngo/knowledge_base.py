# intelligence/domain_intelligence/ngo/knowledge_base.py
# Superpacks — NGO/non-profit domain.

KNOWLEDGE_BASE = {
    "ngo_registration_and_governance": {
        "name": "NGO Registration and Governance",
        "regulatory_basis": "Public Benefit Organizations Act 2013 (and predecessor NGO Coordination Act provisions still in transitional use)",
        "authority": "PBO Regulatory Authority / NGO Coordination Board",
        "description": (
            "Registration as a Public Benefit Organization (or under the still-transitioning "
            "prior NGO framework) requires a defined public-benefit purpose, a governing board "
            "distinct from paid management, and specific annual reporting obligations distinct "
            "from a for-profit company's statutory filings."
        ),
        "common_edge_cases": [
            "An NGO's founder(s) also serving as paid staff (common in small/founder-led NGOs) creates a governance tension similar to the related-party concerns in governance/ — the board's independent oversight role is compromised if the same people effectively control both the board and management.",
        ],
    },
    "donor_fund_restriction_accounting": {
        "name": "Restricted vs. Unrestricted Fund Accounting",
        "regulatory_basis": "IFRS for NPOs / donor agreement terms (not a single Kenyan statute)",
        "authority": "General non-profit accounting practice",
        "description": (
            "Donor funds are often restricted to a specific project/purpose by the grant "
            "agreement itself — spending restricted funds outside their designated purpose "
            "(even temporarily, intending to 'pay it back' from unrestricted funds later) is a "
            "grant-compliance breach independent of any accounting-presentation question."
        ),
        "common_edge_cases": [
            "Restricted-fund tracking failures often surface as an innocent-looking cash-flow timing issue (borrowing across funds to cover a short-term gap) rather than looking like clear-cut fraud — the distinction matters for how it should be handled, but the compliance breach exists either way.",
        ],
    },
    "grant_reporting_obligations": {
        "name": "Grant Reporting Obligations",
        "regulatory_basis": "Donor-specific grant agreement terms",
        "authority": "Individual donor requirements",
        "description": (
            "Financial and narrative reporting cadence, currency, and format requirements vary "
            "by donor (bilateral government donors, foundations, multilaterals each have their "
            "own templates and audit requirements) — there is no single unified 'NGO reporting "
            "standard' the way there's a single tax filing regime; each grant agreement is its "
            "own reporting contract."
        ),
        "common_edge_cases": [
            "Missing a donor's specific reporting deadline (even for a minor administrative reason) can trigger a funding-disbursement hold — donor reporting compliance carries real, immediate cash-flow consequences, unlike many other administrative deadlines.",
        ],
    },
}


def list_topics() -> list[str]:
    return list(KNOWLEDGE_BASE.keys())
