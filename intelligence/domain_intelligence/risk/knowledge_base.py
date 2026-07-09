# intelligence/domain_intelligence/risk/knowledge_base.py
# Superpacks — risk domain, backing the RiskAssessment intent and the
# risk_officer Digital Worker persona.

KNOWLEDGE_BASE = {
    "enterprise_risk_categories": {
        "name": "Enterprise Risk Categories",
        "regulatory_basis": "COSO ERM Framework (widely adopted reference, not Kenya-specific law)",
        "authority": "COSO / general risk management practice",
        "description": (
            "Standard categorization: strategic, operational, financial, compliance, and "
            "reputational risk — Sentinel's Risk Engine's composite score (CDD/EDD + detection "
            "frequency + open cases) is a compliance-risk-focused instance of this broader "
            "framework, not the whole picture."
        ),
        "common_edge_cases": [
            "A single incident often spans multiple categories at once (e.g. a data breach is simultaneously operational, compliance, and reputational) — risk registers that force single-category tagging understate true exposure.",
        ],
    },
    "credit_risk_fundamentals": {
        "name": "Credit Risk Fundamentals",
        "regulatory_basis": "CBK Prudential Guidelines, IFRS 9",
        "authority": "Central Bank of Kenya (CBK)",
        "description": (
            "Probability of default (PD), loss given default (LGD), and exposure at default "
            "(EAD) are the three components combined into expected credit loss (ECL) under "
            "IFRS 9 — the fee/core::decision_engine's loan-ranking logic and bank.ifrs9_ecl "
            "both draw on these concepts from different angles."
        ),
        "common_edge_cases": [
            "PD estimated from a small/thin historical default dataset (common for a new lender or a new market segment) carries much wider confidence bounds than the point estimate alone communicates.",
        ],
    },
    "operational_risk_indicators": {
        "name": "Operational Risk Key Indicators",
        "regulatory_basis": "Basel Committee operational risk framework, CBK guidelines",
        "authority": "Central Bank of Kenya (CBK) / Basel Committee",
        "description": (
            "Key Risk Indicators (KRIs) like system downtime, failed transaction rate, staff "
            "turnover in control functions, and near-miss incident counts are leading "
            "indicators tracked ahead of an actual operational loss event."
        ),
        "common_edge_cases": [
            "A KRI trending in the wrong direction without yet breaching its threshold is still actionable information — waiting for a hard threshold breach to act discards the leading-indicator value entirely.",
        ],
    },
}


def list_topics() -> list[str]:
    return list(KNOWLEDGE_BASE.keys())
