# intelligence/domain_intelligence/remittances/knowledge_base.py
# Superpacks — remittances domain, backing the RemittanceQuery intent.

KNOWLEDGE_BASE = {
    "remittance_channels_kenya": {
        "name": "Remittance Channels into Kenya",
        "regulatory_basis": "CBK guidelines on money remittance providers",
        "authority": "Central Bank of Kenya (CBK)",
        "description": (
            "Bank wire transfer, licensed money transfer operators (Western Union, "
            "MoneyGram), and mobile-money-linked remittance (e.g. M-Pesa's international "
            "partnerships) are the main channels — Kenya is consistently one of the largest "
            "diaspora remittance recipients in Sub-Saharan Africa, making this a materially "
            "important inflow category, not a niche one."
        ),
        "common_edge_cases": [
            "Remittance-linked accounts receiving unusually large or frequent inflows relative to the sender's typical remittance pattern can resemble both a legitimate life event (e.g. a family emergency) and a layering typology — context (sender relationship, stated purpose) matters more than the raw amount alone.",
        ],
    },
    "remittance_cost_and_pricing": {
        "name": "Remittance Cost Structure",
        "regulatory_basis": "General practice; World Bank Remittance Prices Worldwide tracks this globally",
        "authority": "General industry practice",
        "description": (
            "Total remittance cost includes both the explicit transfer fee AND the FX margin "
            "(the spread between the mid-market rate and the rate actually offered) — the "
            "second component is often larger than the visible fee and is frequently "
            "under-disclosed relative to the headline fee."
        ),
        "common_edge_cases": [
            "Comparing remittance providers on advertised fee alone, without accounting for the FX margin each applies, can lead to choosing an objectively more expensive provider that simply advertises a lower headline fee.",
        ],
    },
    "aml_considerations_for_remittances": {
        "name": "AML Considerations Specific to Remittances",
        "regulatory_basis": "POCAMLA, FATF remittance-specific guidance",
        "authority": "Financial Reporting Centre (FRC) / FATF",
        "description": (
            "Remittances are a recognized higher-scrutiny category in AML frameworks "
            "specifically because of their cross-border nature and historical use in "
            "structuring/layering schemes — this doesn't mean every remittance is suspicious, "
            "but it does mean the CDD bar for remittance-heavy accounts is often set higher "
            "than for purely domestic transaction patterns."
        ),
        "common_edge_cases": [
            "A genuine diaspora worker's regular, consistent remittance pattern to the same recipient over years looks nothing like a layering pattern on close inspection — pattern consistency over time is the key distinguishing signal, not the mere fact of cross-border movement.",
        ],
    },
}


def list_topics() -> list[str]:
    return list(KNOWLEDGE_BASE.keys())
