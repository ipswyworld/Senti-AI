# intelligence/domain_intelligence/global/knowledge_base.py
# Superpacks — global/international domain, backing Track 3's pan-African
# and international expansion context beyond any single jurisdiction.

KNOWLEDGE_BASE = {
    "cross_jurisdiction_comparison_framework": {
        "name": "Cross-Jurisdiction Comparison Framework",
        "regulatory_basis": "N/A — a methodology note, not a specific law",
        "authority": "Internal Senti methodology",
        "description": (
            "When comparing rules across jurisdictions (e.g. Kenya's PAYE vs. Nigeria's PAYE "
            "under the Personal Income Tax Act), compare on: tax base definition, band "
            "structure, filing authority, and filing cadence — a naive 'which country has "
            "higher tax rates' comparison without matching these structural elements first is "
            "usually not comparing like with like."
        ),
        "common_edge_cases": [
            "Two countries' 'VAT' can have meaningfully different scope (what's zero-rated vs. exempt vs. standard-rated) even when the headline rate looks similar — the geography_truth engine's regulatory_regime tag exists precisely to flag that a naive cross-country rate comparison needs this caveat.",
        ],
    },
    "fatf_and_international_aml_standards": {
        "name": "FATF and International AML Standards",
        "regulatory_basis": "FATF Recommendations, domesticated into each country's own AML statute (POCAMLA in Kenya)",
        "authority": "Financial Action Task Force (FATF)",
        "description": (
            "FATF sets international AML/CFT standards that individual countries then "
            "domesticate into their own law — a country's FATF greylist/blacklist status "
            "materially affects the enhanced due diligence expectations for counterparties in "
            "that jurisdiction, relevant context as the pan-African payment-rail expansion "
            "(Track 3 Wave 3.4) reaches more countries."
        ),
        "common_edge_cases": [
            "FATF list status changes periodically (countries are added/removed) — a static assumption about which jurisdictions warrant enhanced scrutiny needs periodic revalidation against current FATF status, not a one-time assessment.",
        ],
    },
    "multi_currency_reporting_considerations": {
        "name": "Multi-Currency Financial Reporting Considerations",
        "regulatory_basis": "IAS 21 (Effects of Changes in Foreign Exchange Rates)",
        "authority": "ICPAK / IFRS",
        "description": (
            "A business with multi-currency operations needs a defined 'functional currency' "
            "(the currency of its primary economic environment) for reporting purposes, "
            "distinct from whatever currencies individual transactions happen to be "
            "denominated in — this is the accounting-standard counterpart to the currency_worker/"
            "Decision Engine's transaction-level FX conversion work (Track 3 Wave 3.3)."
        ),
        "common_edge_cases": [
            "Choosing functional currency incorrectly (e.g. defaulting to the parent company's currency for a subsidiary whose actual economic environment is a different country) distorts translated financial statements even when every individual transaction was converted correctly.",
        ],
    },
}


def list_topics() -> list[str]:
    return list(KNOWLEDGE_BASE.keys())
