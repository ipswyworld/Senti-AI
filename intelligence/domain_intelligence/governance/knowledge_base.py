# intelligence/domain_intelligence/governance/knowledge_base.py
# Superpacks — corporate governance domain, distinct from the security/
# root's Security/Governance Center (that's SIEM/ABAC/DLP; this is board/
# ownership/decision-rights governance).

KNOWLEDGE_BASE = {
    "board_governance_basics": {
        "name": "Board Governance Basics",
        "regulatory_basis": "Companies Act 2015, Code of Corporate Governance Practices",
        "authority": "Capital Markets Authority (CMA) — for listed entities; general practice for private companies",
        "description": (
            "Director fiduciary duties (acting in the company's best interest, avoiding "
            "conflicts of interest), the distinction between executive and non-executive "
            "directors, and board committee structures (audit, risk, remuneration) are core "
            "governance concepts — listed companies face CMA's formal Code of Corporate "
            "Governance Practices; private companies aren't bound by it but benefit from "
            "similar discipline."
        ),
        "common_edge_cases": [
            "A director who is also a major shareholder faces a real tension between shareholder interest and the broader fiduciary duty to the company as a whole (including minority shareholders/creditors) — the two aren't automatically the same thing.",
        ],
    },
    "related_party_transaction_governance": {
        "name": "Related Party Transaction Governance",
        "regulatory_basis": "Companies Act 2015, IAS 24 disclosure requirements",
        "authority": "ICPAK / Companies Act",
        "description": (
            "Transactions with directors, major shareholders, or entities they control require "
            "disclosure and often independent approval to prevent self-dealing — this connects "
            "directly to fraud/'s shell-vendor content and Sentinel's Graph Engine (shared "
            "ownership detection), which operationalizes exactly this kind of related-party "
            "risk."
        ),
        "common_edge_cases": [
            "A related-party transaction at genuinely fair market terms is not inherently improper — the governance concern is about disclosure and independent oversight, not a blanket prohibition on related-party dealing.",
        ],
    },
    "decision_rights_and_delegation": {
        "name": "Decision Rights and Delegation of Authority",
        "regulatory_basis": "General corporate governance practice",
        "authority": "General practice",
        "description": (
            "A formal delegation-of-authority matrix (who can approve what value of "
            "transaction, hire, or contract) prevents both bottlenecks (everything routed to "
            "one person) and control failures (unauthorized commitments) — the Policy Engine's "
            "requires_approval/blocked_capabilities layers (core::policies) are a direct "
            "software operationalization of this governance concept."
        ),
        "common_edge_cases": [
            "A delegation matrix that's technically documented but not actually enforced in the systems people use day-to-day (a common gap between policy and practice) provides no real control value despite existing on paper.",
        ],
    },
}


def list_topics() -> list[str]:
    return list(KNOWLEDGE_BASE.keys())
