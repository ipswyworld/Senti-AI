# intelligence/domain_intelligence/healthcare/knowledge_base.py
# Superpacks — healthcare domain, backing the clinic/pharmacy POS
# verticals referenced in this project's existing integrations.

KNOWLEDGE_BASE = {
    "sha_provider_billing": {
        "name": "SHA Provider Billing and Claims",
        "regulatory_basis": "Social Health Insurance Act 2023",
        "authority": "Social Health Authority (SHA)",
        "description": (
            "Healthcare providers bill SHA (the successor to NHIF) for covered services via a "
            "claims process with defined tariffs per service/package — claim rejection for "
            "coding errors or missing pre-authorization is a common revenue-cycle friction "
            "point for smaller clinics without dedicated billing staff."
        ),
        "common_edge_cases": [
            "A service genuinely covered under the SHA package can still be rejected purely on a documentation/coding technicality — providers should distinguish 'not covered' rejections from 'coding error, resubmit' rejections rather than writing both off as bad debt.",
        ],
    },
    "pharmacy_regulatory_requirements": {
        "name": "Pharmacy Regulatory Requirements",
        "regulatory_basis": "Pharmacy and Poisons Act (Cap 244)",
        "authority": "Pharmacy and Poisons Board",
        "description": (
            "Pharmacies require a specific practicing license tied to a registered "
            "pharmacist/pharmaceutical technologist in charge, with distinct controls for "
            "scheduled/controlled substances (requiring a prescription and dispensing log) "
            "versus over-the-counter medication."
        ),
        "common_edge_cases": [
            "Unusually high dispensing volume of a specific controlled substance (relative to the clinic's patient volume/specialty) is a red flag pattern regulators and insurers both watch for — analogous in shape to Sentinel's behavioral-deviation detection applied to a healthcare context.",
        ],
    },
    "healthcare_data_sensitivity": {
        "name": "Healthcare Data as Special-Category Personal Data",
        "regulatory_basis": "Data Protection Act 2019 (health data as sensitive personal data)",
        "authority": "Office of the Data Protection Commissioner (ODPC)",
        "description": (
            "Health data is explicitly classified as sensitive personal data under the Data "
            "Protection Act, requiring a higher consent/protection standard than ordinary "
            "personal data — this maps directly onto the ABAC layer's 'pii' classification "
            "tier (security_center.rs), which should treat health records as at least that "
            "tier, not merely 'confidential.'"
        ),
        "common_edge_cases": [
            "A clinic's own staff accessing a patient record outside their direct care relationship (e.g. curiosity about a colleague or public figure's records) is a data-protection violation even though the staff member has legitimate general system access — access should be need-based, not role-based alone.",
        ],
    },
}


def list_topics() -> list[str]:
    return list(KNOWLEDGE_BASE.keys())
