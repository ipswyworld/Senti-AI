# intelligence/domain_intelligence/lending/knowledge_base.py
#
# Track 2 Wave 3.17: Superpacks — covers SACCO/credit lending (there is no
# separate "sacco" domain folder among the 51 scaffolded; `lending` is the
# closest actual match and covers SACCO lending alongside general credit),
# the regulatory layer behind `core::tools::registry`'s sacco.* tools
# (PAR analysis, dividend calc, SASRA return, liquidity ratio) and
# `compliance.sacco_loan_decision`.

KNOWLEDGE_BASE = {
    "par_portfolio_at_risk": {
        "name": "Portfolio at Risk (PAR)",
        "regulatory_basis": "SASRA Prudential Standards for deposit-taking SACCOs",
        "authority": "SACCO Societies Regulatory Authority (SASRA)",
        "description": (
            "Proportion of a loan portfolio with payments overdue beyond a threshold "
            "(commonly PAR 30 — 30+ days overdue), the primary asset-quality metric SASRA "
            "uses for SACCO supervision. Distinct from a straight default rate: PAR captures "
            "the outstanding balance of at-risk loans, not just the count of delinquent "
            "accounts."
        ),
        "common_edge_cases": [
            "PAR should be calculated on the outstanding balance of the entire loan (once any part is overdue past the threshold), not just the overdue installment amount — a common under-reporting error.",
            "Restructured loans need separate tracking; SASRA guidance restricts when a restructured loan can be removed from PAR reporting.",
        ],
    },
    "sasra_capital_adequacy": {
        "name": "SACCO Capital Adequacy (Core Capital / Institutional Capital ratios)",
        "regulatory_basis": "SACCO Societies Act 2008, SASRA Prudential Standards",
        "authority": "SACCO Societies Regulatory Authority (SASRA)",
        "description": (
            "SASRA sets minimum core capital and institutional capital ratios distinct from "
            "CBK's bank capital framework — SACCOs are member-owned cooperatives with "
            "different capital structure norms (member shares count differently than bank "
            "shareholder equity)."
        ),
        "common_edge_cases": [],
    },
    "liquidity_ratio": {
        "name": "SACCO Liquidity Ratio",
        "regulatory_basis": "SASRA Prudential Standards",
        "authority": "SACCO Societies Regulatory Authority (SASRA)",
        "description": (
            "Minimum ratio of liquid assets to savings deposits and short-term liabilities, "
            "ensuring a SACCO can meet member withdrawal demand without a liquidity crunch."
        ),
        "common_edge_cases": [
            "Member share capital is generally NOT counted as a liquid, withdrawable liability the same way savings deposits are — conflating the two overstates liquidity risk.",
        ],
    },
    "loan_affordability": {
        "name": "Loan Affordability / Debt-to-Income Assessment",
        "regulatory_basis": "General prudent-lending practice; informs `compliance.sacco_loan_decision`'s DTI thresholds",
        "authority": "Internal credit policy, informed by SASRA guidance on responsible lending",
        "description": (
            "Assessing whether a borrower's existing debt obligations plus a proposed new "
            "loan's repayment stay within a sustainable share of monthly income — the "
            "mechanism `compliance.sacco_loan_decision` (Track 1) implements as an "
            "approve/refer/decline threshold."
        ),
        "common_edge_cases": [
            "Informal/irregular income (common among SACCO members who are small-business owners or informal-sector workers) needs a different affordability assessment approach than salaried-income DTI ratios — a rigid formula applied uniformly can unfairly exclude creditworthy informal-sector borrowers.",
        ],
    },
    "dividend_calculation": {
        "name": "SACCO Dividend / Interest on Deposits",
        "regulatory_basis": "SACCO Societies Act, SACCO by-laws",
        "authority": "SASRA / individual SACCO governance",
        "description": (
            "Distribution of surplus to members as dividends on share capital and interest "
            "on deposits, subject to SASRA rules on minimum statutory reserve allocation "
            "before any distribution."
        ),
        "common_edge_cases": [
            "Statutory minimum reserve requirements must be met before dividend declaration — a SACCO cannot distribute a surplus that would breach its minimum institutional capital ratio.",
        ],
    },
}


def list_topics() -> list[str]:
    return list(KNOWLEDGE_BASE.keys())
