# intelligence/domain_intelligence/audit/knowledge_base.py
#
# Superpacks — audit domain. The conceptual layer behind the `audit.*`
# tools already registered (duplicate_detect, journal_risk, benfords_law,
# ratio_anomaly, unexplained_wealth, aml_pattern, timeline_recon,
# variance_analysis, sampling_plan, findings_report, checklist_gen).

KNOWLEDGE_BASE = {
    "benfords_law": {
        "name": "Benford's Law Analysis",
        "regulatory_basis": "Generally accepted forensic accounting technique, referenced in ISA 240",
        "authority": "Institute of Certified Public Accountants of Kenya (ICPAK) / international audit standards",
        "description": (
            "Naturally occurring numerical datasets (e.g. transaction amounts) follow a "
            "predictable leading-digit frequency distribution; significant deviation from this "
            "distribution is a screening flag for potential fabricated figures — a lead for "
            "further investigation, never proof of fraud on its own."
        ),
        "common_edge_cases": [
            "Datasets with a narrow range or artificial constraints (e.g. all invoices between KES 9,000-9,999 to stay under an approval threshold) violate Benford's Law for structural reasons unrelated to fraud, and structuring itself is the more direct red flag there.",
        ],
    },
    "journal_entry_risk_scoring": {
        "name": "Journal Entry Risk Scoring",
        "regulatory_basis": "ISA 240 (auditor responsibility for fraud in journal entries)",
        "authority": "International Auditing and Assurance Standards Board (IAASB) / ICPAK",
        "description": (
            "Risk-scoring journal entries by characteristics associated with manual "
            "manipulation: postings made outside business hours, round-number amounts, entries "
            "made directly to unusual account combinations, or entries by users who don't "
            "normally post to that account."
        ),
        "common_edge_cases": [
            "Legitimate month-end/year-end adjusting entries often share several of these same risk characteristics (after-hours, unusual accounts) — risk scoring should flag for review, not treat every hit as confirmed manipulation.",
        ],
    },
    "sampling_methodology": {
        "name": "Audit Sampling Methodology",
        "regulatory_basis": "ISA 530 (Audit Sampling)",
        "authority": "IAASB / ICPAK",
        "description": (
            "Statistical (random/systematic, with a defined confidence level and tolerable "
            "error rate) vs. non-statistical (judgmental) sampling — the method chosen affects "
            "how sample results can be projected onto the full population and what conclusions "
            "are defensible."
        ),
        "common_edge_cases": [
            "Judgmental sampling that deliberately targets high-risk items (not a fair representation of the population) cannot have its error rate statistically projected onto the whole population — a common misapplication.",
        ],
    },
    "unexplained_wealth_indicators": {
        "name": "Unexplained Wealth / Lifestyle Audit Indicators",
        "regulatory_basis": "POCAMLA, EACC-referenced methodology for public officers",
        "authority": "Ethics and Anti-Corruption Commission (EACC) methodology, applied analogously in private forensic audits",
        "description": (
            "Comparing declared income/assets against observed lifestyle/spending/asset "
            "accumulation to identify a gap requiring explanation — a screening indicator, not "
            "itself proof of illicit sourcing."
        ),
        "common_edge_cases": [
            "Inherited assets, gifts, or historical undisclosed-but-legitimate income (e.g. from before a declaration regime existed) can produce an apparent gap with an entirely legitimate explanation.",
        ],
    },
}


def list_topics() -> list[str]:
    return list(KNOWLEDGE_BASE.keys())
