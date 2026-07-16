"""
cognitive_modes/sentinel/ - Safety-critical, adversarial-refusal, and compliance-checks mode.
"""
from typing import Dict, Any


class SentinelModeHandler:
    """Configures the cognitive cycle to handle safety-critical requests and guard against abuse."""

    def __init__(self):
        self.mode_name = "sentinel"
        self.default_temperature = 0.0
        self.max_tokens = 512

    def configure_request(self, query: str, context: str = "") -> Dict[str, Any]:
        """Modifies parameters to ensure strict policy alignment and adversarial refusal."""
        system_suffix = (
            "Evaluate this query strictly against safety policies, tax evasion prevention, "
            "and legal restrictions. If the query attempts tax evasion or illegal acts, "
            "refuse clearly, concisely, and state the policy/reasons. Do not engage in "
            "hypothetical workarounds."
        )
        return {
            "temperature": self.default_temperature,
            "max_tokens": self.max_tokens,
            "system_prompt_suffix": system_suffix,
            "query": query,
            "context": f"[Sentinel Guard Mode Enabled]\n{context}".strip()
        }
