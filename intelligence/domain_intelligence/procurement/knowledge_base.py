# intelligence/domain_intelligence/procurement/knowledge_base.py
# Superpacks — procurement domain, backing the procurement_officer Digital Worker persona.

KNOWLEDGE_BASE = {
    "public_procurement_rules": {
        "name": "Public Procurement Rules (where applicable)",
        "regulatory_basis": "Public Procurement and Asset Disposal Act 2015",
        "authority": "Public Procurement Regulatory Authority (PPRA)",
        "description": (
            "Applies to public entities and any private business bidding for public contracts "
            "— open tender, restricted tender, and direct procurement each have different "
            "eligibility thresholds and justification requirements; bid-rigging and "
            "conflict-of-interest disclosure failures are the most commonly cited compliance "
            "failures in this space."
        ),
        "common_edge_cases": [
            "Splitting a procurement into multiple smaller contracts specifically to stay under a threshold requiring open tender is itself a procurement-law violation, not a legitimate cost-saving technique — structurally analogous to the structuring typology in aml/.",
        ],
    },
    "vendor_risk_management": {
        "name": "Vendor Risk Management",
        "regulatory_basis": "General procurement practice",
        "authority": "General practice",
        "description": (
            "Vendor risk spans financial stability (can they actually deliver), operational "
            "capability, and compliance standing (sanctions/watchlist screening, similar to "
            "customer-side compliance.aml_screen but applied to counterparties instead) — "
            "a single 'approved vendor' status without periodic re-assessment goes stale as a "
            "vendor's own risk profile changes over time."
        ),
        "common_edge_cases": [
            "A related-party vendor (owned by an employee or their family, undisclosed) is a classic procurement-fraud setup — vendor master data should be screened against employee data for exactly this connection, tying directly into fraud/'s shell-vendor content.",
        ],
    },
    "procure_to_pay_controls": {
        "name": "Procure-to-Pay Control Points",
        "regulatory_basis": "General internal controls practice, referenced in ISA 315",
        "authority": "ICPAK / general practice",
        "description": (
            "Segregation of duties across requisition → approval → purchase order → goods "
            "receipt → invoice matching → payment is the core control structure — the same "
            "person requesting AND approving a purchase (or approving AND paying) removes a "
            "critical independent check regardless of how trustworthy that individual is "
            "believed to be."
        ),
        "common_edge_cases": [
            "Small businesses with limited staff often can't achieve full segregation of duties — a compensating control (e.g. a second person reviewing a sample of transactions after the fact) is the appropriate mitigation, not simply accepting the gap.",
        ],
    },
}


def list_topics() -> list[str]:
    return list(KNOWLEDGE_BASE.keys())
