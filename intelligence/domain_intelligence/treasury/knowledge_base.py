# intelligence/domain_intelligence/treasury/knowledge_base.py
#
# Superpacks — treasury domain. The conceptual layer behind the `bank.*`
# tools (alco_report, car, lcr, nsfr, ifrs9_ecl, basel3, stress_test,
# npl_ratio, nim, roe, cost_income, yield_assets).

KNOWLEDGE_BASE = {
    "capital_adequacy_ratio": {
        "name": "Capital Adequacy Ratio (CAR)",
        "regulatory_basis": "Banking Act, CBK Prudential Guidelines (Basel III-aligned)",
        "authority": "Central Bank of Kenya (CBK)",
        "description": (
            "Ratio of a bank's capital to its risk-weighted assets, with CBK-mandated minimums "
            "typically set above the Basel III baseline (a Kenya-specific buffer on top of the "
            "international standard) — the bank.car tool computes this against current CBK "
            "minimums."
        ),
        "common_edge_cases": [
            "Off-balance-sheet exposures (letters of credit, guarantees) must be risk-weighted and included in the denominator — omitting them understates the true capital requirement.",
        ],
    },
    "liquidity_coverage_ratio": {
        "name": "Liquidity Coverage Ratio (LCR) and Net Stable Funding Ratio (NSFR)",
        "regulatory_basis": "Basel III liquidity framework, CBK Prudential Guidelines",
        "authority": "Central Bank of Kenya (CBK)",
        "description": (
            "LCR measures whether high-quality liquid assets cover net cash outflows over a "
            "30-day stress scenario; NSFR measures longer-term (one-year horizon) funding "
            "stability — the two are complementary short-term vs structural liquidity "
            "measures, not interchangeable."
        ),
        "common_edge_cases": [
            "Concentrated deposit funding (a few large depositors) can pass NSFR's stable-funding classification on paper while carrying real concentration risk NSFR alone doesn't capture.",
        ],
    },
    "ifrs9_expected_credit_loss": {
        "name": "IFRS 9 Expected Credit Loss (ECL)",
        "regulatory_basis": "IFRS 9, as adopted for Kenyan bank financial reporting",
        "authority": "Institute of Certified Public Accountants of Kenya (ICPAK) / CBK",
        "description": (
            "Forward-looking provisioning model replacing the old incurred-loss approach — "
            "loans are staged (1: performing, 2: significant increase in credit risk, 3: "
            "credit-impaired) with provisioning calculated differently per stage (12-month ECL "
            "for Stage 1, lifetime ECL for Stages 2-3)."
        ),
        "common_edge_cases": [
            "A loan can move to Stage 2 due to a qualitative trigger (e.g. an unfavorable macro forecast for the borrower's sector) even with no missed payments yet — staging isn't purely a days-past-due mechanism.",
        ],
    },
    "alco_function": {
        "name": "Asset-Liability Committee (ALCO) Function",
        "regulatory_basis": "CBK Prudential Guidelines on risk management",
        "authority": "Central Bank of Kenya (CBK)",
        "description": (
            "ALCO manages interest rate risk, liquidity risk, and funding strategy at the "
            "institution level — the bank.alco_report tool consolidates the ratios (NIM, LCR, "
            "NSFR, cost-income) an ALCO pack typically reviews together rather than in "
            "isolation."
        ),
        "common_edge_cases": [
            "Improving NIM by extending asset maturities without matching funding maturities improves current earnings while increasing interest rate/liquidity risk — a classic ALCO trade-off, not a free improvement.",
        ],
    },
}


def list_topics() -> list[str]:
    return list(KNOWLEDGE_BASE.keys())
