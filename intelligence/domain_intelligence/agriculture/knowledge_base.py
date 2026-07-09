# intelligence/domain_intelligence/agriculture/knowledge_base.py
# Superpacks — agriculture domain.

KNOWLEDGE_BASE = {
    "agrifinance_products": {
        "name": "Agricultural Finance Products",
        "regulatory_basis": "CBK guidelines on agricultural lending, general banking practice",
        "authority": "Central Bank of Kenya (CBK) / general practice",
        "description": (
            "Input-financing loans (seed/fertilizer credit repaid at harvest), warehouse-"
            "receipt-backed lending (see commodities/ domain), and index-based agricultural "
            "insurance (payouts triggered by weather-index thresholds rather than individual "
            "loss assessment) are the dominant agrifinance product categories in Kenya."
        ),
        "common_edge_cases": [
            "Index-based insurance can have 'basis risk' — a farmer suffers a real loss but the weather index at the reference station didn't cross the payout threshold, or vice versa — a structural limitation of index products worth flagging, not a product defect to hide.",
        ],
    },
    "smallholder_credit_risk": {
        "name": "Smallholder Farmer Credit Risk Assessment",
        "regulatory_basis": "General agricultural lending practice",
        "authority": "General practice",
        "description": (
            "Smallholder farmers typically lack the formal financial records conventional "
            "credit scoring relies on — alternative data (mobile money transaction history, "
            "cooperative membership standing, satellite-derived crop health data) is "
            "increasingly used to assess creditworthiness where formal records don't exist."
        ),
        "common_edge_cases": [
            "A single bad harvest season (weather-driven, not a reflection of the farmer's actual creditworthiness) can look identical to genuine credit deterioration in transaction-history-based scoring unless the model explicitly separates seasonal/weather effects from behavioral ones.",
        ],
    },
    "cooperative_structures": {
        "name": "Agricultural Cooperative Structures",
        "regulatory_basis": "Co-operative Societies Act (Cap 490)",
        "authority": "State Department for Co-operatives",
        "description": (
            "Farmer cooperatives (SACCOs and marketing cooperatives) aggregate smallholder "
            "produce for better market access and often serve as the practical channel for "
            "input financing and payment collection — a cooperative's own governance/financial "
            "health is itself a material factor in assessing risk for lending done through it."
        ),
        "common_edge_cases": [
            "A cooperative acting as a loan intermediary creates a layer of aggregation risk — individual farmer creditworthiness and cooperative-level operational/governance risk are two distinct risk dimensions that shouldn't be conflated into one score.",
        ],
    },
}


def list_topics() -> list[str]:
    return list(KNOWLEDGE_BASE.keys())
