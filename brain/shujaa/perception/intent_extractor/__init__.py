"""
perception/intent_extractor/ - Classifies queries into financial intents.
"""
import os
import logging
from typing import Dict, Any, List
import httpx

logger = logging.getLogger("perception.intent_extractor")

VALID_INTENTS = {
    "CheckTaxPaye", "CheckTaxTot", "CheckTaxVat",
    "CheckTaxNssf", "CheckTaxSha", "CheckTaxHousingLevy",
    "CalculateLoanEmi", "BuildBudget", "CalculatePar", "CashRunway",
    "CreditScore", "MarketAnalysis", "LegalQuery", "RiskAssessment",
    "IslamicFinance", "PensionQuery", "RemittanceQuery", "InsuranceQuery",
    "AccountingQuery", "WealthQuery", "SaccoQuery", "BusinessQuery",
    "GeneralQuery", "DistressSignal",
}

INTENT_KEYWORDS = {
    "CheckTaxPaye": ["paye", "tax paye", "p.a.y.e", "employment tax"],
    "CheckTaxTot": ["tot", "turnover tax", "tax turnover"],
    "CheckTaxVat": ["vat", "v.a.t", "value added tax"],
    "CheckTaxNssf": ["nssf", "n.s.s.f", "social security fund"],
    "CheckTaxSha": ["sha", "shif", "health authority", "health insurance fund"],
    "CheckTaxHousingLevy": ["housing levy", "house levy", "affordable housing"],
    "CalculateLoanEmi": ["loan emi", "loan payment", "emi calculation", "repayment schedule"],
    "BuildBudget": ["budget", "financial plan", "budgeting"],
    "CalculatePar": ["par", "portfolio at risk", "non performing loan"],
    "CashRunway": ["runway", "cash runway", "burn rate"],
    "CreditScore": ["credit score", "creditworthiness", "credit limit"],
    "MarketAnalysis": ["market", "stock", "nse", "cma", "treasury bill", "investment"],
    "LegalQuery": ["law", "legal", "statute", "court", "compliance", "kenya law"],
    "RiskAssessment": ["risk", "mitigate", "portfolio risk"],
    "IslamicFinance": ["islamic", "sharia", "halal", "sukuk", "takaful"],
    "PensionQuery": ["pension", "retirement", "nssf retirement"],
    "RemittanceQuery": ["remittance", "transfer money", "m-pesa link", "send money"],
    "InsuranceQuery": ["insurance", "ira", "policy cover", "premium"],
    "AccountingQuery": ["accounting", "journal", "general ledger", "balance sheet"],
    "WealthQuery": ["wealth", "sacco", "dividend", "interest"],
    "SaccoQuery": ["sacco", "sasra", "sacco deposit"],
    "BusinessQuery": ["business", "sme", "revenue", "profit"],
    "DistressSignal": ["emergency", "help now", "hacked", "stolen", "loss", "danger", "fraud"]
}

class IntentExtractorError(Exception):
    pass

async def extract_intent(
    query: str,
    context_hint: str = "",
    use_worker: bool = True,
    **kwargs
) -> Dict[str, Any]:
    """
    Identifies the user's intent. First attempts to query the deployed Senti Intent Worker.
    If the worker is unavailable or fails, falls back to a rule-based keyword match.
    """
    # 1. Try Senti Intent Worker (port 8103)
    if use_worker:
        worker_url = os.getenv("INTENT_WORKER_URL", "http://localhost:8103")
        try:
            async with httpx.AsyncClient() as client:
                res = await client.post(
                    f"{worker_url}/classify",
                    json={"query": query, "context_hint": context_hint},
                    timeout=5.0
                )
                if res.status_code == 200:
                    data = res.json()
                    return {
                        "intent": data.get("proposed_intent", "GeneralQuery"),
                        "confidence": data.get("confidence", 1.0),
                        "alternatives": data.get("alternatives", []),
                        "source": "intent_worker"
                    }
        except Exception as e:
            logger.warning(f"Failed to query Intent Worker: {e}. Falling back to keyword heuristics.")

    # 2. Rule-based heuristic fallback
    query_lower = query.lower()
    best_intent = "GeneralQuery"
    max_matches = 0
    confidence = 0.5

    for intent, keywords in INTENT_KEYWORDS.items():
        matches = sum(1 for kw in keywords if kw in query_lower)
        if matches > max_matches:
            best_intent = intent
            max_matches = matches

    if max_matches > 0:
        confidence = min(0.5 + 0.15 * max_matches, 0.95)
    
    return {
        "intent": best_intent,
        "confidence": confidence,
        "alternatives": [],
        "source": "rule_heuristics"
    }
