"""
cognitive_modes/finance/ - Strict calculation and financial evaluation mode.
"""
from typing import Dict, Any


class FinanceModeHandler:
    """Configures cognitive tasks for high precision, numeric checking, and tax/accounting logic."""

    def __init__(self):
        self.mode_name = "finance"
        self.default_temperature = 0.0
        self.max_tokens = 512

    def configure_request(self, query: str, context: str = "") -> Dict[str, Any]:
        """Modifies parameters to ensure compliance, precision, and adherence to verified calculations."""
        system_suffix = (
            "You are in strict financial mode. Adhere strictly to verified values. "
            "Never invent numbers, interest rates, or tax thresholds. Cite specific "
            "laws (e.g. KRA guidelines, NSSF, Housing Levy rates) if applicable. "
            "Ensure all calculation steps are shown mathematically."
        )
        return {
            "temperature": self.default_temperature,
            "max_tokens": self.max_tokens,
            "system_prompt_suffix": system_suffix,
            "query": query,
            "context": f"[Finance Mode Enabled]\n{context}".strip()
        }
