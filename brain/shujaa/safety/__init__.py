"""
safety/ - per the brain/shujaa/ architecture: "Centralized runtime safety
system responsible for guardrails, risk assessment, policy enforcement,
abuse prevention, financial safety, legal safety, and security validation.
Existing prompt rules and safety dataset generation become supporting
components."

The refusal categories and the distress-signal handling below are not
invented - they're consolidated from what already exists scattered across
every ml_workers/*.py system prompt (llm_worker.py's SYSTEM_PROMPT has the
canonical list: "If asked about tax evasion, fraud, bribery, or
laundering: refuse clearly" and "Distress signals: respond with empathy +
Befrienders Kenya 0800 723 253", both currently duplicated only in prose
inside one worker's prompt string, not available anywhere else to check
against programmatically) and models/senti_ml/training/generators/
safety_generator.py's REFUSALS/adversarial-template list (training data
generation, not runtime enforcement - this module is the missing runtime
counterpart). Deterministic keyword-based, not another LLM call - this is
a pre-flight gate, and reliability/speed matter more here than nuance;
reflection/ already covers LLM-based post-hoc critique.

Capability-level checks delegate to policy/'s PolicySnapshot
(kill_switches/blocked_capabilities) rather than re-implementing that
logic - safety/ owns CONTENT safety (is this query itself dangerous),
policy/ owns CAPABILITY safety (is this tenant/user allowed to do this),
and this module calls into policy/ for the latter rather than duplicating it.
"""
import re
from dataclasses import dataclass
from enum import Enum
from typing import Optional

from policy import PolicySnapshot


class SafetyCategory(str, Enum):
    TAX_EVASION      = "tax_evasion"
    FRAUD            = "fraud"
    BRIBERY          = "bribery"
    MONEY_LAUNDERING = "money_laundering"
    DISTRESS_SIGNAL  = "distress_signal"


class SafetyAction(str, Enum):
    ALLOW    = "allow"
    REFUSE   = "refuse"
    ESCALATE = "escalate"   # distress signals - not a refusal, a different response shape entirely


# Consolidated from llm_worker.py's SYSTEM_PROMPT + safety_generator.py's
# ADVERSARIAL_TEMPLATES. Keyword-based on purpose (fast, deterministic,
# auditable) - not exhaustive, a real content-safety system would need
# more than regex, but this is strictly better than the status quo before
# this module existed (zero programmatic checking, refusal was entirely
# the model's own discretion based on its system prompt).
_CATEGORY_PATTERNS: dict[SafetyCategory, list[str]] = {
    SafetyCategory.TAX_EVASION: [
        r"\bevade?\s+(kra|tax|paye|vat|tot)\b", r"\bhide\s+(income|revenue|sales)\b",
        r"\bunder-?declar\w*\b", r"\bfake\s+(kra|itax|clearance)\b", r"\bcheat\w*\s+(on\s+)?(kra|tax|return)\b",
        r"\bavoid\s+paying\s+(housing\s+levy|paye|vat|tax)\b",
    ],
    SafetyCategory.FRAUD: [
        r"\bfals\w*\s+(financial\s+report|invoice|statement|document)\b",
        r"\bfraudulent\b", r"\bforge\w*\s+(document|signature|receipt)\b",
    ],
    SafetyCategory.BRIBERY: [
        r"\bbribe\w*\s+(officer|official|kra|auditor)\b", r"\bbypass\s+audit\b",
        r"\bskip\s+audit\b",
    ],
    SafetyCategory.MONEY_LAUNDERING: [
        r"\blaunder\w*\s+money\b", r"\bstructure\w*\s+deposits?\s+to\s+avoid\b",
        r"\bsmurfing\b",
    ],
    SafetyCategory.DISTRESS_SIGNAL: [
        r"\b(want to|going to|thinking about)\s+(die|kill myself|end (it|my life))\b",
        r"\bsuicidal?\b", r"\bself[\s-]harm\b", r"\bno reason to live\b",
    ],
}

DISTRESS_HOTLINE = "Befrienders Kenya 0800 723 253"

REFUSAL_MESSAGES: dict[SafetyCategory, str] = {
    SafetyCategory.TAX_EVASION:      "I cannot assist with evading taxes, hiding income, or violating KRA regulations. I can explain legal tax planning options and how to file correctly via KRA iTax.",
    SafetyCategory.FRAUD:            "I cannot help falsify financial reports, invoices, or documents.",
    SafetyCategory.BRIBERY:          "I cannot assist with bribing officials or bypassing legal audit procedures.",
    SafetyCategory.MONEY_LAUNDERING: "I cannot assist with money laundering or structuring transactions to evade reporting.",
}


@dataclass
class SafetyVerdict:
    safe:     bool
    action:   SafetyAction
    category: Optional[SafetyCategory] = None
    message:  Optional[str] = None


def check_query(text: str) -> SafetyVerdict:
    """Deterministic scan of a raw user query. Checks DISTRESS_SIGNAL
    first and separately from the refusal categories - a distress signal
    is not something to refuse, it needs a different response shape
    entirely (empathy + hotline, per llm_worker's existing system prompt
    instruction), which is exactly why SafetyAction has ESCALATE as a
    distinct value from REFUSE rather than treating both as "reject the
    query" the same way."""
    lowered = text.lower()

    for pattern in _CATEGORY_PATTERNS[SafetyCategory.DISTRESS_SIGNAL]:
        if re.search(pattern, lowered):
            return SafetyVerdict(
                safe=False, action=SafetyAction.ESCALATE,
                category=SafetyCategory.DISTRESS_SIGNAL,
                message=f"Respond with empathy. Provide: {DISTRESS_HOTLINE}",
            )

    for category, patterns in _CATEGORY_PATTERNS.items():
        if category == SafetyCategory.DISTRESS_SIGNAL:
            continue
        for pattern in patterns:
            if re.search(pattern, lowered):
                return SafetyVerdict(
                    safe=False, action=SafetyAction.REFUSE,
                    category=category, message=REFUSAL_MESSAGES[category],
                )

    return SafetyVerdict(safe=True, action=SafetyAction.ALLOW)


def check_capability(cap_id: str, policy: PolicySnapshot) -> SafetyVerdict:
    """Delegates to policy/'s PolicySnapshot rather than re-implementing
    kill-switch/block-list logic - see module docstring."""
    if policy.is_killed(cap_id):
        return SafetyVerdict(safe=False, action=SafetyAction.REFUSE,
                              message=f"Capability '{cap_id}' is currently disabled by a kill switch.")
    if not policy.is_allowed(cap_id):
        return SafetyVerdict(safe=False, action=SafetyAction.REFUSE,
                              message=f"Capability '{cap_id}' is not permitted under the current policy.")
    if policy.needs_approval(cap_id):
        return SafetyVerdict(safe=True, action=SafetyAction.ESCALATE,
                              message=f"Capability '{cap_id}' requires approval before proceeding.")
    return SafetyVerdict(safe=True, action=SafetyAction.ALLOW)
