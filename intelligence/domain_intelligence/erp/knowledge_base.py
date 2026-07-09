# intelligence/domain_intelligence/erp/knowledge_base.py
# Superpacks — ERP domain, backing the operations_manager Digital Worker persona.

KNOWLEDGE_BASE = {
    "erp_module_structure": {
        "name": "Standard ERP Module Structure",
        "regulatory_basis": "General ERP practice, not statute",
        "authority": "General practice",
        "description": (
            "Finance/accounting, procurement, inventory, HR/payroll, and manufacturing/"
            "production are the core module families in most ERP suites — the value of an "
            "ERP over standalone tools comes specifically from these modules sharing one "
            "consistent data model (a single source of truth for a customer/vendor/item), not "
            "from any one module's individual features."
        ),
        "common_edge_cases": [
            "A partial ERP rollout (some modules live, others still on legacy standalone tools) reintroduces the data-fragmentation problem ERP is meant to solve — the integration value is lost until the rollout is complete across the modules that need to share data.",
        ],
    },
    "erp_data_migration_risk": {
        "name": "ERP Data Migration Risk",
        "regulatory_basis": "General ERP implementation practice",
        "authority": "General practice",
        "description": (
            "Master data (chart of accounts, customer/vendor records, item master) migrated "
            "incorrectly during an ERP implementation propagates errors into every downstream "
            "transaction — master data quality issues are far more consequential than "
            "transactional data issues, which are usually easier to isolate and correct."
        ),
        "common_edge_cases": [
            "Duplicate customer/vendor master records (the same real-world entity entered twice under slightly different names) are a common migration defect that silently fragments reporting (e.g. understating a customer's true total volume) without any obvious error message.",
        ],
    },
    "chart_of_accounts_design": {
        "name": "Chart of Accounts Design Principles",
        "regulatory_basis": "General accounting practice, IFRS-aligned",
        "authority": "ICPAK / general practice",
        "description": (
            "A chart of accounts should be granular enough to support real management "
            "reporting needs but not so granular that data entry becomes error-prone or "
            "reconciliation becomes unwieldy — this is a genuine design trade-off, not a "
            "'more detail is always better' default."
        ),
        "common_edge_cases": [
            "A chart of accounts copied wholesale from a template built for a different business type/size often has accounts that will never be used and is missing accounts the specific business actually needs — templates need real customization, not direct adoption.",
        ],
    },
}


def list_topics() -> list[str]:
    return list(KNOWLEDGE_BASE.keys())
