# intelligence/domain_intelligence/inventory/knowledge_base.py
# Superpacks — inventory domain, backing the inventory_manager Digital Worker persona.

KNOWLEDGE_BASE = {
    "reorder_point_calculation": {
        "name": "Reorder Point and Safety Stock",
        "regulatory_basis": "General inventory management practice",
        "authority": "General practice",
        "description": (
            "Reorder point = (average daily usage × lead time) + safety stock — safety stock "
            "exists specifically to buffer against demand or lead-time variability, and should "
            "be sized based on that variability, not set as an arbitrary flat buffer regardless "
            "of how predictable a given item's demand actually is."
        ),
        "common_edge_cases": [
            "Applying the same safety-stock policy uniformly across all SKUs, when demand variability differs hugely between fast-moving and slow-moving items, systematically over-stocks predictable items and under-stocks volatile ones.",
        ],
    },
    "abc_inventory_classification": {
        "name": "ABC Inventory Classification",
        "regulatory_basis": "General inventory management practice (Pareto-based)",
        "authority": "General practice",
        "description": (
            "Classifying inventory into A (high value, tight control), B (moderate), and C "
            "(low value, high count, loose control) items based on value contribution lets "
            "management attention concentrate where it matters most — treating every SKU with "
            "equal control rigor wastes effort on low-value C items."
        ),
        "common_edge_cases": [
            "A low-value C item that's a critical bottleneck component (e.g. a cheap part without which an entire assembly can't ship) needs tighter control than its raw value classification alone would suggest — value-based ABC classification should be adjusted for criticality, not applied mechanically.",
        ],
    },
    "inventory_shrinkage_and_fraud": {
        "name": "Inventory Shrinkage and Fraud Indicators",
        "regulatory_basis": "General retail/inventory practice, intersects with fraud/ domain",
        "authority": "General practice",
        "description": (
            "Shrinkage (the gap between recorded and physically counted inventory) from theft, "
            "administrative error, or vendor fraud is a standard retail/warehouse risk metric "
            "— a persistently elevated shrinkage rate at one specific location (vs. others in "
            "the same business) is a stronger investigative signal than the aggregate rate "
            "alone."
        ),
        "common_edge_cases": [
            "Shrinkage attributed to 'administrative error' as a default catch-all category can mask actual theft if root-cause investigation doesn't go beyond the initial categorization.",
        ],
    },
}


def list_topics() -> list[str]:
    return list(KNOWLEDGE_BASE.keys())
