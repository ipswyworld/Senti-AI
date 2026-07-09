# intelligence/domain_intelligence/cybersecurity/knowledge_base.py
# Superpacks — cybersecurity domain, backing the Security/Governance
# Center's SIEM-lite/DLP/ABAC work (core/api/src/security_center.rs).

KNOWLEDGE_BASE = {
    "kenya_data_protection_and_cyber_law": {
        "name": "Kenya's Data Protection and Computer Misuse Law",
        "regulatory_basis": "Data Protection Act 2019, Computer Misuse and Cybercrimes Act 2018",
        "authority": "Office of the Data Protection Commissioner (ODPC) / National Computer and Cybercrimes Coordination Committee",
        "description": (
            "The Computer Misuse and Cybercrimes Act criminalizes unauthorized access, data "
            "interference, and cyber fraud, with mandatory breach notification obligations "
            "running alongside the Data Protection Act's own breach-notification requirements "
            "to ODPC and affected data subjects."
        ),
        "common_edge_cases": [
            "A breach involving personal data triggers BOTH statutes' notification obligations simultaneously — treating them as a single combined requirement (rather than two separate, if overlapping, filing obligations) risks missing one.",
        ],
    },
    "common_attack_patterns": {
        "name": "Common Attack Pattern Categories",
        "regulatory_basis": "General cybersecurity practice, referenced in NIST/OWASP frameworks",
        "authority": "General practice",
        "description": (
            "Credential stuffing (automated login attempts using leaked credential lists), "
            "SIM-swap (particularly high-impact given M-Pesa's SIM-tied model), and business "
            "email compromise (impersonating an executive/vendor to redirect a payment) are "
            "among the highest-impact attack patterns against a Kenyan fintech specifically."
        ),
        "common_edge_cases": [
            "The `auth_failure_burst` SIEM correlation rule (security_center.rs) is a direct, simplified operationalization of credential-stuffing detection — a genuinely sophisticated attacker distributes attempts across many source IPs specifically to evade single-IP burst detection, which this first-slice rule doesn't yet catch.",
        ],
    },
    "abac_vs_rbac": {
        "name": "ABAC vs. RBAC Access Control Models",
        "regulatory_basis": "General access-control theory (NIST SP 800-162 for ABAC)",
        "authority": "NIST / general practice",
        "description": (
            "RBAC grants access based on a static role assignment; ABAC evaluates access "
            "based on dynamic attributes of the requester, resource, and context (e.g. "
            "clearance level, resource classification, time-of-day) — the two are complementary "
            "layers, not competing alternatives, exactly as security_center.rs's ABAC check "
            "layers on top of (not instead of) the existing RBAC capability checks."
        ),
        "common_edge_cases": [
            "A user's RBAC role and their ABAC clearance level can legitimately diverge (e.g. a superadmin role without elevated data clearance) — treating role seniority as automatically implying clearance level is a common but incorrect assumption.",
        ],
    },
}


def list_topics() -> list[str]:
    return list(KNOWLEDGE_BASE.keys())
