# intelligence/domain_intelligence/education/knowledge_base.py
# Superpacks — education domain.

KNOWLEDGE_BASE = {
    "education_institution_registration": {
        "name": "Education Institution Registration",
        "regulatory_basis": "Basic Education Act 2013 (schools), Universities Act 2012 (higher education), TVET Act 2013",
        "authority": "Ministry of Education / Kenya Universities and Colleges Central Placement Service / TVET Authority",
        "description": (
            "Different institution types (basic education schools, TVET colleges, "
            "universities) fall under different registering/accrediting authorities with "
            "different compliance requirements — a private school's registration process is "
            "materially different from a private university's charter process."
        ),
        "common_edge_cases": [
            "An institution operating multiple education levels under one entity (e.g. a school with both a basic-education arm and a TVET-accredited vocational arm) needs separate registration/compliance tracks for each level, not a single blanket registration.",
        ],
    },
    "school_fee_management": {
        "name": "School Fee Management and Payment Plans",
        "regulatory_basis": "Basic Education Act (fee guidelines for public schools), general contract law for private institutions",
        "authority": "Ministry of Education",
        "description": (
            "Public schools operate under government fee guidelines; private institutions set "
            "their own fees but must honor the payment terms actually agreed with parents — "
            "fee arrears management (partial payment plans, the practice of withholding "
            "results/admission for unpaid fees) is a recurring operational and, in some "
            "disputed cases, legal question for private institutions."
        ),
        "common_edge_cases": [
            "Withholding a student's academic results or certificates specifically over unpaid fees has faced legal challenge in Kenya in some contexts — this is a genuinely contested practice, not a straightforwardly safe collection tool.",
        ],
    },
    "education_financing_products": {
        "name": "Education Financing Products",
        "regulatory_basis": "General lending practice; some products backed by government schemes (e.g. HELB for higher education)",
        "authority": "Higher Education Loans Board (HELB) / general lenders",
        "description": (
            "HELB provides government-backed higher-education loans with income-contingent "
            "repayment features distinct from a standard commercial loan; private school-fee "
            "financing products from banks/SACCOs are a separate, purely commercial category "
            "with standard credit terms."
        ),
        "common_edge_cases": [
            "HELB loan repayment obligations are tied to the borrower's employment/income status in ways a standard commercial loan schedule isn't — treating a HELB loan like an ordinary fixed-schedule loan in a credit assessment misses this structural difference.",
        ],
    },
}


def list_topics() -> list[str]:
    return list(KNOWLEDGE_BASE.keys())
