# intelligence/domain_intelligence/hr/knowledge_base.py
#
# Superpacks — HR domain. Employment-relationship layer distinct from
# payroll's processing-mechanics focus — this covers hiring, contracts,
# discipline, and termination, feeding the (planned) hr_assistant Digital
# Worker persona.

KNOWLEDGE_BASE = {
    "employment_contracts": {
        "name": "Employment Contract Requirements",
        "regulatory_basis": "Employment Act 2007, Section 10",
        "authority": "Ministry of Labour",
        "description": (
            "Written particulars of employment are mandatory within the first two months of "
            "employment for contracts of 3+ months, covering pay, hours, leave entitlement, "
            "notice period, and job description at minimum."
        ),
        "common_edge_cases": [
            "Casual employment converting into a de facto continuous relationship (working the same role repeatedly over months) can trigger regular-employee protections regardless of what the engagement is labeled.",
        ],
    },
    "termination_and_notice": {
        "name": "Termination and Notice Requirements",
        "regulatory_basis": "Employment Act 2007, Sections 35-49",
        "authority": "Ministry of Labour",
        "description": (
            "Notice periods scale with pay frequency (minimum 28 days for monthly-paid "
            "employees absent a longer contractual notice period); summary dismissal without "
            "notice is only lawful for specified serious misconduct, and must still follow a "
            "fair disciplinary process (explanation + hearing) to withstand an unfair-dismissal "
            "claim."
        ),
        "common_edge_cases": [
            "Redundancy has its own distinct procedural and severance-pay requirements — treating a redundancy as an ordinary termination (skipping the required notice to the labour officer, for example) is a common compliance failure.",
        ],
    },
    "statutory_leave_entitlements": {
        "name": "Statutory Leave Entitlements",
        "regulatory_basis": "Employment Act 2007",
        "authority": "Ministry of Labour",
        "description": (
            "Minimum 21 working days annual leave, 7 days paid sick leave at full pay then 7 "
            "at half pay per year (with a qualifying period), and maternity leave (3 months) / "
            "paternity leave (2 weeks) — each with distinct qualifying conditions and pay "
            "treatment."
        ),
        "common_edge_cases": [
            "Sick leave entitlement typically requires a minimum service period (commonly cited as 2 months) before it accrues — a new hire in their first weeks may not yet qualify.",
        ],
    },
    "workplace_disciplinary_process": {
        "name": "Disciplinary Process Requirements",
        "regulatory_basis": "Employment Act 2007, Section 41 (fair procedure)",
        "authority": "Ministry of Labour / Employment and Labour Relations Court",
        "description": (
            "Before any termination for misconduct, the employer must explain the alleged "
            "misconduct to the employee (in a language they understand) and hear their "
            "response, with a right to have another employee/union representative present — "
            "skipping this procedural step can make an otherwise-justified dismissal unfair."
        ),
        "common_edge_cases": [
            "A valid substantive reason for dismissal does not cure a procedurally unfair process — Kenyan courts assess substance and procedure as two separate tests.",
        ],
    },
}


def list_topics() -> list[str]:
    return list(KNOWLEDGE_BASE.keys())
