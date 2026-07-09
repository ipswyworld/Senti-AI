# intelligence/domain_intelligence/government/knowledge_base.py
# Superpacks — government/public-sector domain (distinct from governance/,
# which is corporate governance).

KNOWLEDGE_BASE = {
    "county_vs_national_government": {
        "name": "County vs. National Government Functions",
        "regulatory_basis": "Constitution of Kenya 2010, Fourth Schedule",
        "authority": "Council of Governors / National Government",
        "description": (
            "Kenya's devolved system splits functions between national government (e.g. "
            "national security, foreign affairs) and 47 county governments (e.g. county "
            "health facilities, local trade licensing, county roads) — a business dealing with "
            "'government' needs to know which level actually has jurisdiction over the "
            "specific matter at hand, since the two levels have genuinely separate processes."
        ),
        "common_edge_cases": [
            "Some functions are concurrent (both levels have a role, e.g. agriculture policy nationally vs. extension services at county level) rather than cleanly exclusive to one level — assuming a single clean split for every function is an oversimplification.",
        ],
    },
    "public_finance_management": {
        "name": "Public Finance Management Principles",
        "regulatory_basis": "Public Finance Management Act 2012",
        "authority": "National Treasury / Office of the Controller of Budget",
        "description": (
            "Budget-making follows a structured annual cycle (Budget Policy Statement → "
            "estimates → appropriation → in-year reporting → audit) with the Controller of "
            "Budget authorizing withdrawals from public funds — relevant context for any "
            "business whose customers or payment flows include public entities."
        ),
        "common_edge_cases": [
            "Public entity payment delays are frequently tied to the government's own budget-cycle cash-flow timing (e.g. delayed disbursements from national to county government) rather than any dispute over the underlying invoice — useful context when assessing a public-sector receivable's risk.",
        ],
    },
    "regulatory_authority_landscape": {
        "name": "Kenya's Regulatory Authority Landscape",
        "regulatory_basis": "Various sector-specific establishing statutes",
        "authority": "General reference",
        "description": (
            "CBK (banking/payments), CMA (capital markets), IRA (insurance), RBA (pensions), "
            "SASRA (SACCOs), CA (communications), and ODPC (data protection) each regulate a "
            "distinct financial/digital-services sector — a fintech spanning multiple of these "
            "(e.g. payments + savings + insurance-adjacent products) may need to engage with "
            "several regulators simultaneously, not just the most obviously applicable one."
        ),
        "common_edge_cases": [
            "A product that blends features from two regulated categories (e.g. a savings product with an insurance component) can trigger overlapping jurisdiction from two regulators at once — this ambiguity itself is a real compliance risk to flag early, not resolve unilaterally.",
        ],
    },
}


def list_topics() -> list[str]:
    return list(KNOWLEDGE_BASE.keys())
