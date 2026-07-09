# intelligence/domain_intelligence/forex/knowledge_base.py
# Superpacks — forex domain, backing fee.forex and currency_worker.py's FX conversion.

KNOWLEDGE_BASE = {
    "cbk_forex_regulation": {
        "name": "CBK Foreign Exchange Regulation",
        "regulatory_basis": "Central Bank of Kenya Act, Foreign Exchange guidelines",
        "authority": "Central Bank of Kenya (CBK)",
        "description": (
            "CBK licenses and supervises authorized forex dealers (banks and standalone "
            "forex bureaus), publishes a daily indicative exchange rate, and requires "
            "reporting of forex transactions above certain thresholds for balance-of-payments "
            "monitoring."
        ),
        "common_edge_cases": [
            "The CBK indicative rate and the actual rate a bank/bureau offers a customer can differ meaningfully — Senti's currency_worker uses live market rates (ExchangeRate-API/CBK scraper), not a static official rate, for this reason.",
        ],
    },
    "forex_bureau_licensing": {
        "name": "Forex Bureau Licensing",
        "regulatory_basis": "CBK Prudential Guidelines for Forex Bureaus",
        "authority": "Central Bank of Kenya (CBK)",
        "description": (
            "Standalone forex bureaus (distinct from bank forex desks) require a specific CBK "
            "license, minimum capital, and are subject to AML/CFT obligations given the "
            "cash-intensive nature of the business."
        ),
        "common_edge_cases": [
            "Forex bureaus have historically been a higher-risk AML channel precisely because of cash intensity — enhanced due diligence expectations are correspondingly higher than for standard bank FX transactions.",
        ],
    },
    "cross_border_transfer_reporting": {
        "name": "Cross-Border Transfer Reporting Thresholds",
        "regulatory_basis": "POCAMLA, CBK reporting requirements",
        "authority": "Central Bank of Kenya (CBK) / Financial Reporting Centre (FRC)",
        "description": (
            "Cross-border transfers above certain thresholds trigger mandatory reporting "
            "obligations distinct from the domestic large-transaction reporting Sentinel's "
            "detect_large_transactions rule approximates."
        ),
        "common_edge_cases": [
            "Structuring a cross-border transfer into multiple smaller ones to stay under the reporting threshold is the same typology Sentinel's structuring detection targets, just applied across a currency boundary.",
        ],
    },
}


def list_topics() -> list[str]:
    return list(KNOWLEDGE_BASE.keys())
