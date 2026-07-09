# intelligence/domain_intelligence/banking/knowledge_base.py
#
# Track 2 Wave 3.17: Superpacks — the regulatory/conceptual layer behind
# `core::tools::registry`'s bank.* ratio calculators (CAR, LCR, NSFR, NIM,
# NPL, IFRS9 ECL, Basel III, stress test).

KNOWLEDGE_BASE = {
    "capital_adequacy": {
        "name": "Capital Adequacy Ratio (CAR)",
        "regulatory_basis": "CBK Prudential Guidelines (CBK/PG/), Banking Act",
        "authority": "Central Bank of Kenya (CBK)",
        "description": (
            "Measures a bank's capital against its risk-weighted assets. CBK sets minimum "
            "core capital and total capital ratios above the Basel III global minimums, "
            "reflecting Kenya-specific prudential requirements."
        ),
        "common_edge_cases": [
            "A bank can be compliant on total CAR while still breaching the core (Tier 1) capital minimum — both ratios must be checked independently, not just the blended total.",
            "Risk-weighted assets calculations differ materially between the standardized approach and internal-ratings-based approaches — comparing CAR across banks using different approaches without normalizing is misleading.",
        ],
    },
    "liquidity_coverage": {
        "name": "Liquidity Coverage Ratio (LCR)",
        "regulatory_basis": "Basel III liquidity framework, adopted via CBK guidelines",
        "authority": "Central Bank of Kenya (CBK)",
        "description": (
            "Ratio of high-quality liquid assets to expected net cash outflows over a 30-day "
            "stress period — measures short-term liquidity resilience."
        ),
        "common_edge_cases": [
            "Contingent liabilities (undrawn credit lines, letters of credit) must be included in stressed outflow estimates, not just on-balance-sheet obligations.",
        ],
    },
    "npl_ratio": {
        "name": "Non-Performing Loan (NPL) Ratio",
        "regulatory_basis": "CBK Prudential Guidelines on asset classification",
        "authority": "Central Bank of Kenya (CBK)",
        "description": (
            "Proportion of gross loans classified as non-performing (generally 90+ days "
            "past due) — a core asset-quality indicator CBK monitors closely, with elevated "
            "NPL ratios triggering supervisory attention."
        ),
        "common_edge_cases": [
            "Restructured/rescheduled loans have specific classification rules — a loan can remain classified as non-performing for a defined period after restructuring even if payments resume, to prevent evergreening.",
        ],
    },
    "ifrs9_ecl": {
        "name": "IFRS 9 Expected Credit Loss (ECL)",
        "regulatory_basis": "IFRS 9 (international accounting standard), CBK guidance on implementation",
        "authority": "IFRS Foundation / CBK",
        "description": (
            "Forward-looking credit-loss provisioning model replacing the older incurred-loss "
            "model — requires banks to provision for expected losses across three stages "
            "based on credit-risk deterioration since origination."
        ),
        "common_edge_cases": [
            "Stage transfers (12-month ECL to lifetime ECL) are triggered by 'significant increase in credit risk,' a qualitative judgment banks must document consistently, not just a mechanical days-past-due rule.",
        ],
    },
    "basel_iii": {
        "name": "Basel III Compliance",
        "regulatory_basis": "Basel III international framework, localized via CBK Prudential Guidelines",
        "authority": "Basel Committee on Banking Supervision / Central Bank of Kenya",
        "description": (
            "Global regulatory framework covering capital adequacy, leverage ratios, and "
            "liquidity requirements, adapted for the Kenyan banking sector with CBK-specific "
            "minimums that are often stricter than the Basel global floor."
        ),
        "common_edge_cases": [],
    },
}


def list_topics() -> list[str]:
    return list(KNOWLEDGE_BASE.keys())
