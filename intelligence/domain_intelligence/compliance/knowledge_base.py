# intelligence/domain_intelligence/compliance/knowledge_base.py
#
# Track 2 Wave 3.17: Superpacks — the regulatory layer behind Track 1's
# compliance.aml_screen/compliance.kyc_verify tools and the CDD/EDD
# onboarding + case management workflow (also Track 1).

KNOWLEDGE_BASE = {
    "cdd": {
        "name": "Customer Due Diligence (CDD)",
        "regulatory_basis": "Proceeds of Crime and Anti-Money Laundering Act (POCAMLA), CBK/SASRA AML/CFT guidelines",
        "authority": "Financial Reporting Centre (FRC), CBK, SASRA",
        "description": (
            "Baseline identity verification and risk assessment every customer undergoes at "
            "onboarding — the standard tier in Track 1's risk-tiering design (customer_onboarding "
            "table), applied to every individual/legal-entity customer by default."
        ),
        "common_edge_cases": [
            "Legal-entity customers require identifying and verifying beneficial owners (individuals with significant control), not just the entity itself — a common CDD gap.",
        ],
    },
    "edd": {
        "name": "Enhanced Due Diligence (EDD)",
        "regulatory_basis": "POCAMLA, FATF Recommendation 10",
        "authority": "Financial Reporting Centre (FRC), CBK, SASRA",
        "description": (
            "Heightened scrutiny applied to higher-risk customers — PEPs (Politically Exposed "
            "Persons), customers from higher-risk jurisdictions, unusually large transaction "
            "volumes, or legal entities with opaque ownership. Track 1's onboarding workflow "
            "auto-escalates to EDD on a watchlist hit, a declared-volume threshold breach, or "
            "legal-entity customer type."
        ),
        "common_edge_cases": [
            "PEP status isn't permanent in most frameworks — a former PEP typically still requires enhanced monitoring for a defined cooling-off period after leaving office, not an immediate downgrade to standard CDD.",
        ],
    },
    "str_filing": {
        "name": "Suspicious Transaction Report (STR)",
        "regulatory_basis": "POCAMLA Section 44",
        "authority": "Financial Reporting Centre (FRC)",
        "description": (
            "Mandatory report filed when a transaction or pattern of transactions gives "
            "reasonable grounds to suspect proceeds of crime or terrorism financing — must be "
            "filed regardless of whether the underlying transaction was completed or blocked."
        ),
        "common_edge_cases": [
            "Tipping off the customer that an STR has been or will be filed is itself a criminal offense under POCAMLA — this must never be disclosed, including indirectly.",
        ],
    },
    "sanctions_screening": {
        "name": "Sanctions & PEP Screening",
        "regulatory_basis": "UN Security Council sanctions lists, POCAMLA, CBK Prudential Guidelines",
        "authority": "Financial Reporting Centre (FRC), UN Security Council",
        "description": (
            "Screening customers against sanctions lists and PEP databases at onboarding and "
            "on an ongoing basis (list updates happen continuously) — the mechanism behind "
            "Track 1's `compliance.aml_screen` tool and `watchlist_entries` table."
        ),
        "common_edge_cases": [
            "Fuzzy name matching produces false positives at a high rate for common Kenyan names — a screening hit requires human review before any account action, not automatic blocking on every match (Track 1's status distinction between 'auto_blocked' at high match-confidence vs 'pending_review' at lower confidence reflects this).",
        ],
    },
    "record_retention": {
        "name": "AML Record Retention",
        "regulatory_basis": "POCAMLA Section 46",
        "authority": "Financial Reporting Centre (FRC)",
        "description": (
            "Minimum retention period for customer identification records and transaction "
            "records after account closure or transaction completion — informs Track 1's "
            "data_retention_policies configuration for compliance-relevant PII."
        ),
        "common_edge_cases": [
            "An active legal hold overrides the normal retention schedule — Track 1's retention execution engine checks legal_holds before ever deleting/anonymizing a record for exactly this reason.",
        ],
    },
}


def list_topics() -> list[str]:
    return list(KNOWLEDGE_BASE.keys())
