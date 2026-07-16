"""
cognitive_modes/markets/ - Technical analysis, regimes, and risk-management mode.
"""
from typing import Dict, Any


class MarketsModeHandler:
    """Configures the cognitive cycle to analyze ticker data, regimes, and exposures."""

    def __init__(self):
        self.mode_name = "markets"
        self.default_temperature = 0.2
        self.max_tokens = 768

    def configure_request(self, query: str, context: str = "") -> Dict[str, Any]:
        """Modifies parameters to request analysis of price action, risk limits, and trends."""
        system_suffix = (
            "Focus on market indicators, volume patterns, asset correlations, and risk regimes. "
            "Address drawdowns, value-at-risk (VaR), and corporate actions where relevant. "
            "Do not give direct investment advice; frame in terms of risk profiles and statistics."
        )
        return {
            "temperature": self.default_temperature,
            "max_tokens": self.max_tokens,
            "system_prompt_suffix": system_suffix,
            "query": query,
            "context": f"[Markets Mode Enabled]\n{context}".strip()
        }
