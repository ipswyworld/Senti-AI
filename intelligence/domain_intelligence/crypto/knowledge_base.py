# intelligence/domain_intelligence/crypto/knowledge_base.py
# Superpacks — crypto domain, backing crypto asset tools/markets ingestion.

KNOWLEDGE_BASE = {
    "kenya_crypto_regulatory_status": {
        "name": "Kenya's Crypto Regulatory Status",
        "regulatory_basis": "No dedicated crypto-asset statute yet; CBK/CMA public guidance",
        "authority": "Central Bank of Kenya (CBK) / Capital Markets Authority (CMA)",
        "description": (
            "Kenya has no comprehensive crypto-asset licensing regime as of this writing — CBK "
            "has issued cautionary public notices rather than a licensing framework, and CMA "
            "has signaled interest in regulating crypto as a security/commodity in certain "
            "contexts. This is an actively evolving area, not a settled one."
        ),
        "common_edge_cases": [
            "Absence of a licensing regime is not the same as crypto being illegal — the regulatory gap itself is the operative fact, and guidance should be treated as provisional pending actual legislation.",
        ],
    },
    "stablecoin_mechanics": {
        "name": "Stablecoin Mechanics",
        "regulatory_basis": "No Kenya-specific statute; general financial concept",
        "authority": "General crypto-market practice",
        "description": (
            "Fiat-collateralized (e.g. USDC, USDT), crypto-collateralized, and algorithmic "
            "stablecoins each maintain their peg through fundamentally different mechanisms "
            "with different failure modes — an algorithmic stablecoin's peg failure mode "
            "(e.g. a death spiral) is structurally different from a fiat-collateralized one's "
            "(reserve insolvency/fraud)."
        ),
        "common_edge_cases": [
            "'Stablecoin' is not a single risk category — the collateral/mechanism type materially changes what can actually go wrong.",
        ],
    },
    "crypto_aml_typologies": {
        "name": "Crypto-Specific AML Typologies",
        "regulatory_basis": "FATF crypto-asset guidance, referenced by POCAMLA in principle",
        "authority": "FATF / Financial Reporting Centre (FRC)",
        "description": (
            "Mixing/tumbling services, chain-hopping across multiple cryptocurrencies, and "
            "peel chains (repeatedly splitting off small amounts from a larger holding) are "
            "crypto-native layering techniques distinct from the traditional-finance typologies "
            "in the aml/ domain."
        ),
        "common_edge_cases": [
            "On-chain transaction analysis alone cannot attribute a wallet to a real identity — attribution requires an off-chain data point (an exchange KYC record, an IP log) that pure blockchain analytics doesn't provide.",
        ],
    },
}


def list_topics() -> list[str]:
    return list(KNOWLEDGE_BASE.keys())
