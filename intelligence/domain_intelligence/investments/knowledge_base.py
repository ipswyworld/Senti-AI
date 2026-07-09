# intelligence/domain_intelligence/investments/knowledge_base.py
# Superpacks — investments domain, backing the investment_officer/
# portfolio_manager Digital Worker personas.

KNOWLEDGE_BASE = {
    "collective_investment_schemes": {
        "name": "Collective Investment Schemes (CIS) in Kenya",
        "regulatory_basis": "Capital Markets Act, CIS Regulations",
        "authority": "Capital Markets Authority (CMA)",
        "description": (
            "Unit trusts and mutual funds are licensed and regulated as Collective Investment "
            "Schemes, requiring an independent trustee/custodian structure separating fund "
            "management from asset custody — a structural safeguard against a fund manager "
            "misappropriating client assets."
        ),
        "common_edge_cases": [
            "A CIS's published Net Asset Value (NAV) is only as reliable as its underlying asset valuation methodology — illiquid holdings (unlisted equity, some fixed income) require judgment-based valuation that can lag real market conditions.",
        ],
    },
    "asset_allocation_principles": {
        "name": "Strategic Asset Allocation Principles",
        "regulatory_basis": "General portfolio theory, not statute",
        "authority": "General investment practice",
        "description": (
            "Diversification across asset classes (equity, fixed income, cash, alternatives) "
            "and geographies reduces portfolio-level volatility for a given expected return, "
            "with the specific mix driven by an investor's risk tolerance, time horizon, and "
            "liquidity needs — the Decision Engine's weighted-criteria ranking (Track 2 Wave "
            "3.20) is a simplified operationalization of comparing allocation options on "
            "multiple criteria at once."
        ),
        "common_edge_cases": [
            "Correlations between asset classes are not stable — they tend to rise sharply during systemic crises (when diversification benefit is most needed), which is a genuine limitation of static diversification assumptions.",
        ],
    },
    "retirement_and_goal_based_investing": {
        "name": "Goal-Based / Retirement Investing",
        "regulatory_basis": "General practice, intersects with pensions/ domain's regulatory content",
        "authority": "General investment practice",
        "description": (
            "Time-horizon-appropriate risk-taking (more growth-asset exposure far from a goal, "
            "de-risking as the goal approaches) is the standard framework, distinct from "
            "pure return-maximization — the right portfolio for a specific person's goal isn't "
            "necessarily the objectively 'best-performing' one available."
        ),
        "common_edge_cases": [
            "Sequence-of-returns risk (a bad market year occurring right before/after retirement, when withdrawals begin) can materially damage a retirement plan even if long-run average returns are exactly as projected.",
        ],
    },
}


def list_topics() -> list[str]:
    return list(KNOWLEDGE_BASE.keys())
