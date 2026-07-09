# intelligence/domain_intelligence/aml/knowledge_base.py
#
# Superpacks — AML domain. The conceptual/typology layer behind Senti
# Sentinel's rule/graph/behavioral engines (core/api/src/sentinel.rs) and
# the compliance.aml_screen tool — this is "what these patterns mean and
# why," not the detection logic itself.

KNOWLEDGE_BASE = {
    "structuring": {
        "name": "Structuring / Smurfing",
        "regulatory_basis": "POCAMLA (Proceeds of Crime and Anti-Money Laundering Act)",
        "authority": "Financial Reporting Centre (FRC)",
        "description": (
            "Deliberately splitting a large transaction into multiple smaller ones to stay "
            "under reporting thresholds. Sentinel's rapid_succession + large_transaction "
            "co-occurrence heuristic is a direct, simplified operationalization of this "
            "typology."
        ),
        "common_edge_cases": [
            "Legitimate high-frequency small transactions (e.g. a retail business's daily takings) can superficially resemble structuring — volume alone isn't sufficient evidence, pattern consistency with the subject's declared business model matters.",
        ],
        "filing_requirement": "Suspicious Transaction Report (STR) to FRC within the statutory window once suspicion is formed.",
    },
    "layering": {
        "name": "Layering",
        "regulatory_basis": "POCAMLA",
        "authority": "Financial Reporting Centre (FRC)",
        "description": (
            "Moving funds through multiple accounts/entities/jurisdictions to obscure their "
            "origin, distinct from placement (getting illicit funds into the system) and "
            "integration (making layered funds appear legitimate) — the three classic AML "
            "stages."
        ),
        "common_edge_cases": [
            "Layering via genuinely related legitimate entities (e.g. a group's own subsidiaries) can look identical to layering through shell companies on transaction data alone — ownership-chain context (Sentinel's Graph Engine) is what actually distinguishes them.",
        ],
        "filing_requirement": "STR to FRC.",
    },
    "trade_based_laundering": {
        "name": "Trade-Based Money Laundering (TBML)",
        "regulatory_basis": "POCAMLA, FATF Trade-Based Money Laundering guidance",
        "authority": "Financial Reporting Centre (FRC) / FATF",
        "description": (
            "Using trade transactions (over/under-invoicing, phantom shipments, multiple "
            "invoicing of the same goods) to move value across borders while appearing to be "
            "legitimate commerce — much harder to detect than pure financial-transaction "
            "patterns since it requires cross-referencing trade documentation against actual "
            "goods movement."
        ),
        "common_edge_cases": [
            "Genuine price volatility in commodity trade can mimic over/under-invoicing patterns — TBML detection needs market-price benchmarking, not transaction-amount analysis alone.",
        ],
        "filing_requirement": "STR to FRC.",
    },
    "mule_accounts": {
        "name": "Money Mule Accounts",
        "regulatory_basis": "POCAMLA",
        "authority": "Financial Reporting Centre (FRC)",
        "description": (
            "Accounts used to receive and quickly forward illicit funds, often belonging to "
            "individuals recruited (sometimes unknowingly) rather than the actual beneficiaries "
            "of the scheme — Sentinel's shared_ownership_with_flagged + rapid_succession "
            "co-occurrence is a simplified operational proxy for this pattern."
        ),
        "common_edge_cases": [
            "Genuine family/household shared-account usage can resemble mule behavior in raw transaction data — KYC relationship context matters before escalating.",
        ],
        "filing_requirement": "STR to FRC.",
    },
    "sanctions_screening": {
        "name": "Sanctions and PEP Screening",
        "regulatory_basis": "POCAMLA, UN/OFAC sanctions lists as domesticated",
        "authority": "Financial Reporting Centre (FRC)",
        "description": (
            "Screening customers and counterparties against sanctions lists and identifying "
            "Politically Exposed Persons (PEPs) for enhanced due diligence — the fuzzy-matching "
            "watchlist check already built in core/api/src/compliance/watchlist.rs is the "
            "operational implementation of this control."
        ),
        "common_edge_cases": [
            "Name-matching alone produces false positives on common names — date of birth/nationality/address corroboration is needed before treating a hit as confirmed.",
        ],
        "filing_requirement": "Immediate freeze/reporting obligation on a confirmed sanctions match, distinct from the STR timeline for suspicious-but-unconfirmed activity.",
    },
}


def list_topics() -> list[str]:
    return list(KNOWLEDGE_BASE.keys())
