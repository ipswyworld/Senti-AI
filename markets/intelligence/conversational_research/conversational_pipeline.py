# markets/intelligence/conversational_research/conversational_pipeline.py
#
# Conversational Research Advisory Recommendation Pipeline
# Translates multi-factor signals (macro, technicals, equity grades) into 
# natural-language advisory reports tailored to client goals and risk profiles.

import sys
import logging
from datetime import datetime, timezone
from pathlib import Path
from typing import Dict, Any, List, Tuple

# Resolve paths
_ROOT = Path(__file__).resolve().parents[3]
for p in (_ROOT, _ROOT / "markets", _ROOT / "models" / "senti_ml"):
    if str(p) not in sys.path:
        sys.path.insert(0, str(p))

logger = logging.getLogger("markets.intelligence.conversational")


class ConversationalResearchPipeline:
    """
    Investment Advisory Recommendation Engine.
    Converts quantitative market states and equity fundamentals into actionable,
    compliance-aware, goal-aligned conversational client reports.
    """

    def __init__(self):
        pass

    def evaluate_suitability(self, client_profile: Dict[str, Any], asset_profile: Dict[str, Any]) -> Tuple[bool, List[str]]:
        """
        Validates whether the asset matches the client's risk profile and restrictions,
        returning suitability status and any warning flags.
        """
        warnings = []
        is_suitable = True

        client_risk = client_profile.get("risk_profile", "moderate").lower()
        exclusions = [e.lower() for e in client_profile.get("exclusions", [])]
        
        asset_symbol = asset_profile.get("symbol", "").upper()
        asset_sector = asset_profile.get("sector", "general").lower()
        asset_vol = asset_profile.get("solvency", {}).get("debt_to_cash_ratio", 1.0)
        investment_grade = asset_profile.get("investment_grade", {}).get("rating", "HOLD")
        score = asset_profile.get("investment_grade", {}).get("score", 50.0)

        # 1. Check Exclusions
        if asset_symbol.lower() in exclusions:
            is_suitable = False
            warnings.append(f"Excluded Asset: {asset_symbol} is explicitly listed in client exclusions.")
        if asset_sector in exclusions:
            is_suitable = False
            warnings.append(f"Excluded Sector: Sector '{asset_sector}' is explicitly listed in client exclusions.")

        # 2. Check Risk Level Suitability
        # TSLA is high vol; BTC/ETH are crypto (very high vol)
        is_high_risk = asset_symbol in ["TSLA", "BTC", "ETH"] or asset_vol > 2.5
        if client_risk == "conservative" and is_high_risk:
            is_suitable = False
            warnings.append(f"Risk Mismatch: Asset {asset_symbol} exhibits high volatility and leverage, which is unsuitable for a conservative risk profile.")
            
        # 3. Check Rating Suitability
        if client_risk == "conservative" and investment_grade == "SELL":
            is_suitable = False
            warnings.append(f"Rating Warning: Asset {asset_symbol} carries a SELL recommendation, conflicting with capital preservation goals.")

        return is_suitable, warnings

    def generate_advisory_report(
        self,
        client_profile: Dict[str, Any],
        asset_profile: Dict[str, Any],
        macro_state: Dict[str, Any] = None
    ) -> Dict[str, Any]:
        """
        Compiles a natural language advisory report matching client preferences.
        """
        symbol = asset_profile.get("symbol", "").upper()
        rating = asset_profile.get("investment_grade", {}).get("rating", "HOLD")
        score = asset_profile.get("investment_grade", {}).get("score", 50.0)
        sector = asset_profile.get("sector", "general").title()
        
        # Default macro state if not provided
        if not macro_state:
            macro_state = {
                "cycle_regime": "Expansion",
                "indicators": {"cpi_yoy": 3.2, "fed_funds_rate": 5.33}
            }

        macro_cycle = macro_state.get("cycle_regime", "Expansion")
        
        # Verify Suitability
        is_suitable, suitability_warnings = self.evaluate_suitability(client_profile, asset_profile)

        # Personalize based on Client Goals
        goals = [g.lower() for g in client_profile.get("investment_goals", ["growth"])]
        goal_focus = ""
        if "income" in goals:
            if symbol in ["SAFCOM", "AAPL", "EQTY"]:
                goal_focus = f"For income-focused investors, {symbol} offers recurring yield opportunities with a strong cash buffer."
            else:
                goal_focus = f"Note: {symbol} does not traditionally emphasize dividend payout yield, and may not fully align with your income goals."
        elif "preservation" in goals or "safety" in goals:
            goal_focus = f"This recommendation prioritizes balance-sheet solvency and liquidity, matching your capital preservation objective."
        else: # default growth
            goal_focus = f"This recommendation targets capital appreciation driven by corporate catalysts and sector expansion."

        # Compile Narrative Parts
        suitability_summary = "Suitable" if is_suitable else "Requires Advisor Review"
        
        intro_text = (
            f"Here is your personalized investment advisory report for {symbol} ({sector} sector). "
            f"Senti's multi-factor model assigns a score of {score}/100, resulting in a **{rating}** recommendation."
        )
        
        macro_context = (
            f"Under the current global economic backdrop of a **{macro_cycle}** cycle (with US CPI at "
            f"{macro_state['indicators'].get('cpi_yoy', 3.2)}% and rates at {macro_state['indicators'].get('fed_funds_rate', 5.33)}%), "
            f"companies with strong solvency profiles and resilient cash flows tend to outperform."
        )

        health_details = asset_profile.get("solvency", {})
        pe_details = asset_profile.get("valuation", {})
        
        valuation_narrative = (
            f"From a fundamental perspective, {symbol} demonstrates a {health_details.get('solvency_status', 'stable')} balance sheet "
            f"with a debt-to-cash ratio of {health_details.get('debt_to_cash_ratio', 0.0)}. "
            f"Its current P/E multiple is {pe_details.get('pe_ratio', 0.0)}, classified as {pe_details.get('valuation_status', 'fairly valued').replace('_', ' ')}."
        )

        catalysts = asset_profile.get("catalysts", [])
        catalyst_text = f"Key catalyst drivers to monitor: {', '.join(catalysts)}." if catalysts else "No immediate short-term catalysts reported."

        action_plan = ""
        if rating == "BUY" and is_suitable:
            action_plan = f"Action: Consider initiating or averaging into a position in {symbol} within entry zones, maintaining standard 1% risk-per-trade stop losses."
        elif rating == "HOLD" or not is_suitable:
            action_plan = f"Action: Maintain current holdings. Avoid adding further capital to {symbol} due to suitability warnings or neutral indicators."
        else: # SELL
            action_plan = f"Action: Reallocate capital away from {symbol} to higher-rated alternatives that fit your risk tolerance."

        full_report_text = (
            f"### Executive Summary\n{intro_text}\n\n"
            f"### Macro Environment\n{macro_context}\n\n"
            f"### Corporate Health & Valuation\n{valuation_narrative}\n{goal_focus}\n\n"
            f"### Catalysts\n{catalyst_text}\n\n"
            f"### Action Plan\n{action_plan}"
        )

        return {
            "symbol": symbol,
            "suitability": {
                "is_suitable": is_suitable,
                "suitability_status": suitability_summary,
                "warnings": suitability_warnings
            },
            "advisory_grade": {
                "score": score,
                "rating": rating
            },
            "report_markdown": full_report_text,
            "generated_at": datetime.now(timezone.utc).isoformat()
        }
