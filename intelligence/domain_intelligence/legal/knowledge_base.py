# intelligence/domain_intelligence/legal/knowledge_base.py
#
# Superpacks — legal domain, backing the LegalQuery intent (fee/src/types.rs)
# with general Kenyan business/commercial law reference — distinct from
# jurisdictions/ (root)'s per-country KYC/licensing packs, which are
# compliance-onboarding-focused rather than general commercial law.

KNOWLEDGE_BASE = {
    "business_registration_forms": {
        "name": "Business Registration Forms in Kenya",
        "regulatory_basis": "Companies Act 2015, Business Registration Service Act 2015, Partnership Act 2012",
        "authority": "Business Registration Service (BRS)",
        "description": (
            "Sole proprietorship, partnership, and limited company (private/public) are the "
            "main forms, each with different liability exposure, registration process, and "
            "compliance burden — a limited company shields personal assets from business "
            "liability, a sole proprietorship does not."
        ),
        "common_edge_cases": [
            "A sole proprietor operating under a trade name still registers that business name, but the business has no separate legal personality from the owner — contracts and liabilities are personally the owner's.",
        ],
    },
    "contract_essentials": {
        "name": "Essential Elements of an Enforceable Contract",
        "regulatory_basis": "Law of Contract Act (Cap 23), common law principles",
        "authority": "Kenyan courts / general contract law",
        "description": (
            "Offer, acceptance, consideration, intention to create legal relations, and "
            "capacity to contract are the core requirements — a written document isn't "
            "strictly required for most commercial contracts to be enforceable, though certain "
            "categories (e.g. land transactions) do require writing by statute."
        ),
        "common_edge_cases": [
            "Verbal agreements are enforceable in principle but create a real evidentiary problem in a dispute — 'not legally required to be written' is different from 'wise to leave unwritten.'",
        ],
    },
    "data_protection_obligations": {
        "name": "Data Protection Act Compliance Obligations",
        "regulatory_basis": "Data Protection Act 2019",
        "authority": "Office of the Data Protection Commissioner (ODPC)",
        "description": (
            "Data controllers/processors must register with ODPC (subject to thresholds), have "
            "a lawful basis for processing personal data, and honor data subject rights (access, "
            "correction, deletion, objection) — this is the domestic law the Geography Truth "
            "engine's per-country data_protection_law field points a caller toward for Kenya."
        ),
        "common_edge_cases": [
            "Consent is only one of several lawful bases for processing (contract necessity, legal obligation, legitimate interest also qualify) — assuming consent is always required for every processing activity is a common misunderstanding.",
        ],
    },
    "employment_vs_independent_contractor": {
        "name": "Employee vs. Independent Contractor Classification",
        "regulatory_basis": "Employment Act 2007, common law control/integration tests",
        "authority": "Kenyan courts / Ministry of Labour",
        "description": (
            "Classification depends on substance (control over how work is done, degree of "
            "integration into the business, mutuality of obligation), not just the label in a "
            "contract — misclassifying an employee as a 'contractor' to avoid statutory "
            "obligations is a common and legally risky practice."
        ),
        "common_edge_cases": [
            "A contract explicitly labeled 'independent contractor agreement' does not prevent a court from finding an actual employment relationship if the underlying facts show one — the label is not determinative.",
        ],
    },
}


def list_topics() -> list[str]:
    return list(KNOWLEDGE_BASE.keys())
