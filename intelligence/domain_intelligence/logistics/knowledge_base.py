# intelligence/domain_intelligence/logistics/knowledge_base.py
# Superpacks — logistics domain, backing inventory_manager/operations_manager personas.

KNOWLEDGE_BASE = {
    "supply_chain_visibility": {
        "name": "Supply Chain Visibility Levels",
        "regulatory_basis": "General logistics/operations practice",
        "authority": "General practice",
        "description": (
            "Tier-1 visibility (direct suppliers) vs. multi-tier visibility (suppliers' "
            "suppliers) — most businesses have good tier-1 visibility but very limited "
            "visibility further upstream, which becomes a real risk when a disruption "
            "originates two or three tiers back and shows up only as an unexplained tier-1 "
            "delay."
        ),
        "common_edge_cases": [
            "A single-source dependency several tiers upstream (invisible from a tier-1-only view) can create concentration risk that looks like ordinary supplier diversification from the buyer's direct vantage point.",
        ],
    },
    "logistics_cost_categories": {
        "name": "Logistics Cost Categories",
        "regulatory_basis": "General logistics/cost-accounting practice",
        "authority": "General practice",
        "description": (
            "Transportation, warehousing, inventory carrying cost, and order-processing cost "
            "are the standard logistics cost breakdown — inventory carrying cost in particular "
            "(capital tied up, storage, obsolescence/spoilage risk) is often underweighted in "
            "informal cost analysis relative to the more visible transportation cost."
        ),
        "common_edge_cases": [
            "Reducing transportation cost by ordering in larger, less frequent batches increases inventory carrying cost — the two categories trade off against each other and optimizing one in isolation can worsen total logistics cost.",
        ],
    },
    "last_mile_delivery_kenya": {
        "name": "Last-Mile Delivery Constraints in Kenya",
        "regulatory_basis": "General logistics practice",
        "authority": "General practice",
        "description": (
            "Informal addressing systems (many locations lack formal postal addresses), "
            "boda-boda (motorcycle) delivery as the dominant last-mile mode in urban areas, "
            "and cash-on-delivery as a common payment expectation are Kenya-specific last-mile "
            "realities that a generic global logistics model doesn't capture."
        ),
        "common_edge_cases": [
            "Cash-on-delivery introduces a reconciliation and fraud-risk dimension (a delivery agent handling cash) that a fully prepaid delivery model doesn't have — this connects directly to the fraud/ domain's occupational-fraud content.",
        ],
    },
}


def list_topics() -> list[str]:
    return list(KNOWLEDGE_BASE.keys())
