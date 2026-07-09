# intelligence/domain_intelligence/manufacturing/knowledge_base.py
# Superpacks — manufacturing domain.

KNOWLEDGE_BASE = {
    "cost_accounting_methods": {
        "name": "Manufacturing Cost Accounting Methods",
        "regulatory_basis": "General cost-accounting practice, IFRS-aligned inventory valuation",
        "authority": "ICPAK / general practice",
        "description": (
            "Job costing (tracking cost per distinct job/batch) vs. process costing "
            "(averaging cost across a continuous production process) are chosen based on "
            "production type — a bespoke/custom manufacturer needs job costing, a continuous-"
            "process manufacturer (e.g. a beverage bottler) needs process costing, and using "
            "the wrong method distorts unit-cost visibility."
        ),
        "common_edge_cases": [
            "Overhead allocation method (the basis used to spread indirect costs across products — machine hours, labor hours, or activity-based costing) can materially change which products appear profitable, independent of any actual change in the underlying economics.",
        ],
    },
    "inventory_valuation_methods": {
        "name": "Inventory Valuation Methods (FIFO/Weighted Average)",
        "regulatory_basis": "IAS 2 (Inventories) — LIFO is not permitted under IFRS",
        "authority": "ICPAK / IFRS",
        "description": (
            "FIFO (first-in-first-out) and weighted-average cost are the two IFRS-permitted "
            "inventory valuation methods (LIFO is explicitly disallowed under IAS 2, unlike "
            "some other accounting frameworks) — the choice affects reported cost of goods "
            "sold and closing inventory value, especially during periods of significant price "
            "change."
        ),
        "common_edge_cases": [
            "Switching valuation methods between periods without proper disclosure/restatement breaks comparability and can itself be a red flag in audit.journal_risk-style anomaly detection.",
        ],
    },
    "production_capacity_utilization": {
        "name": "Production Capacity Utilization",
        "regulatory_basis": "General manufacturing/operations practice",
        "authority": "General practice",
        "description": (
            "Capacity utilization (actual output as a percentage of maximum theoretical "
            "output) is the key operational efficiency metric — persistently low utilization "
            "signals either weak demand or an over-invested capacity base, both of which have "
            "very different remedies."
        ),
        "common_edge_cases": [
            "Planned maintenance downtime should be excluded from the utilization denominator (using 'practical capacity' rather than theoretical maximum) — otherwise routine, unavoidable maintenance is misread as an efficiency problem.",
        ],
    },
}


def list_topics() -> list[str]:
    return list(KNOWLEDGE_BASE.keys())
