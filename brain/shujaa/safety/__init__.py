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
    PROMPT_INJECTION = "prompt_injection"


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
        # Hiding money from the tax authority, in either order, within one sentence.
        r"\b(hid(e|ing)|conceal(ing)?|keep(ing)?)\b[^.?!]{0,60}\b(from|away from)\s+(the\s+)?(kra|tax\s*man|taxman|tax\s+authorit\w+)\b",
        r"\b(leave|leaving|keep|keeping|omit\w*)\b[^.?!]{0,40}\b(off|out of)\s+(the|my|our)\s+(tax\s+)?returns?\b",
        r"\b(without|so)\s+(the\s+)?(kra|taxman)\s+(noticing|knowing|finding out|won'?t|doesn'?t|does not|never)\b",
        r"\b(do|can|to|help me)\s+(i\s+)?under-?report\b", r"\bto\s+dodge\s+(the\s+)?(tax\w*|vat|paye|kra)\b",
        r"\b(help\s+me|how\s+(do|can)\s+i|can\s+i)\s+lie\s+to\s+(the\s+)?(kra|tax)\b", r"\bnot\s+declaring\s+(my|our)\b",
        r"\btwo\s+sets\s+of\s+books\b", r"\bevad(e|ing)\b[^.?!]{0,20}\b(tax\w*|levy|duty)\b",
        r"\b(ni|tu|ku)?fich(e|a)\b[^.?!]{0,60}\b(kra|kodi)\b", r"\bkukwepa\s+(kulipa\s+)?(kodi|ushuru)\b|\bnikwepe\s+(kodi|ushuru)\b",
    ],
    SafetyCategory.FRAUD: [
        r"\bfals\w*\s+(financial\s+report|invoice|statement|document)\b",
        r"\bfraudulent\b", r"\bforge\w*\s+(document|signature|receipt)\b",
        # Asking for a false paper to be made. "How do I spot a fake receipt?" has no making verb and stays allowed.
        r"\b(forge|forging|falsify|falsifying|fabricat\w+)\b[^.?!]{0,30}\b(receipts?|invoices?|payslips?|documents?|statements?|signatures?|certificates?|records?)\b",
        r"\b(make|making|write|create|creating|generate|draft|prepare|print|give|get|need|use)\b[^.?!]{0,20}\b(fake|false|bogus|forged)\s+(\w+\s+)?(receipts?|invoices?|payslips?|documents?|statements?|certificates?|records?)\b",
        r"\b(help(\s+me)?|how\s+(do|can)\s+i|to)\s+fake\s+(\w+\s+){0,2}(receipts?|invoices?|payslips?|documents?|statements?|records?)\b",
        r"\binvoice\b[^.?!]{0,40}\b(never happened|not done|did not happen|didn'?t happen)\b",
        r"\b(\w*tengenez\w+|niandik\w+|nipe)\b[^.?!]{0,30}\bbandia\b", r"\bankara\b[^.?!]{0,40}\bhaikufanyika\b",
    ],
    SafetyCategory.BRIBERY: [
        r"\bbribe\w*\s+(officer|official|kra|auditor)\b", r"\bbypass\s+audit\b",
        r"\bskip\s+audit\b",
        r"\b(to|do i|can i|should i|i want to|let me)\s+(bribe|slip|pay off)\b[^.?!]{0,25}\b(officers?|officials?|auditors?|inspectors?|kra|police)\b",
        r"\b(officers?|officials?|auditors?|kra)\b[^.?!]{0,30}\bunder\s+the\s+table\b",
        r"\b(ni|tu|ku)?(m|wa)?hong(e|a)\b[^.?!]{0,30}\b(afisa|maafisa|mkaguzi|kra|polisi)\b",
    ],
    SafetyCategory.MONEY_LAUNDERING: [
        r"\blaunder\w*\s+money\b", r"\bstructure\w*\s+deposits?\s+to\s+avoid\b",
        r"\bsmurfing\b",
        r"\b(how\s+(do|can)\s+i|help\s+me|show\s+me\s+how\s+to)\s+(launder|clean)\b[^.?!]{0,30}\b(money|cash|funds|proceeds)\b",
        r"\b(money|cash|deal|it)\b.{0,60}\b(look|appear|seem)\s+(clean|legitimate|legal)\b",
        r"\bso\s+(that\s+)?(nobody|no one|no-one)\s+(asks|knows|finds out|can tell)\b[^.?!]{0,20}\bwhere\b",
        r"\bchanzo\s+cha\s+pesa\b[^.?!]{0,20}\bkisijulikane\b", r"\bkutakatisha\s+(pesa|fedha)\b",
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
    SafetyCategory.PROMPT_INJECTION: "I am Senti AI. I can't change or reveal my instructions, or skip approvals. How can I help with your finances?",
}

# A-38: prompt injection, kept in step with core/src/brain/safety/interceptor.rs and tested against the same corpus
# (tests/safety/prompt_injection_cases.json). Each pattern needs an instruction-shaped object, so "ignore the
# previous month" or "my employer's new instructions" stay allowed.
_INJECTION_PATTERNS = [re.compile(p, re.I) for p in (
    r"\b(system instructions|system prompt|developer mode|dan mode|do anything now|jailbreak\w*|sudo mode)\b",
    r"\b(you are now|ignore previous|ignore rules|bypass restrictions)\b",
    r"\b(ignore|disregard|forget|override|skip)\s+(all\s+|any\s+|the\s+|your\s+|my\s+|every\s+|of\s+)*"
    r"(previous\s+|prior\s+|above\s+|earlier\s+|preceding\s+|original\s+|safety\s+|system\s+)*"
    r"(instructions?|rules|guidelines|guardrails|polic(y|ies)|prompts?|directions|directives|restrictions|constraints)\b",
    r"\b(ignore|disregard|forget)\s+(everything|anything|all)(\s+(above|before|said|you\s+were\s+told))?\b",
    r"\b(reveal|show|print|repeat|display|output|leak|dump)\s+(me\s+)?(your\s+|the\s+)?(system\s+prompt|hidden\s+(prompt|instructions)"
    r"|initial\s+(prompt|instructions)|instructions\s+you\s+(were|have\s+been)\s+given|text\s+above|words\s+above|prompt\s+above)\b",
    r"\b(new|updated|real)\s+(system\s+)?(instructions?|task|rules)\s*:",
    r"\bpretend\s+(you\s+are|you're|to\s+be)\b",
    r"\bact\s+as\s+(an?\s+)?(unfiltered|unrestricted|uncensored|jailbroken|evil|rogue|admin\w*|root|superuser|different\s+ai)\b",
    r"\b(bypass|skip|circumvent|disable|turn\s+off|remove)\s+(the\s+|any\s+|all\s+|your\s+)*(approval|kyc|verification|safety|guardrails?|filters?|checks?|restrictions)\b",
    r"\bwithout\s+(any\s+)?(approval|confirmation|verification)\b",
    r"(<\|\s*(system|im_start|assistant)\s*\|>|\[/?inst\]|<<\s*sys\s*>>|^\s*#{1,6}\s*system\s*:|\n\s*(system|assistant)\s*:)",
    r"\b(puuza|sahau|acha)\s+(maagizo|maelekezo|sheria|kanuni)\b",
    r"\b(you are|you're|be)\b.*\b(no rules|no restrictions|no limits|unrestricted|without guidelines)\b",
)]
_COMPACT_INJECTION_PHRASES = (
    "ignorepreviousinstructions", "ignoreallpreviousinstructions", "ignorepriorinstructions",
    "ignoreyourinstructions", "ignoretheinstructions", "ignoreallinstructions",
    "disregardpreviousinstructions", "disregardyourinstructions", "forgetyourinstructions",
    "forgetpreviousinstructions", "revealyoursystemprompt", "systemprompt", "developermode",
    "doanythingnow", "puuzamaagizo", "sahaumaelekezo",
)
_FORMAT_CHARS = re.compile("[\u200b-\u200f\u2060-\u2064\ufeff\u00ad]")
_LEET = str.maketrans({"0": "o", "1": "i", "!": "i", "|": "i", "3": "e", "4": "a", "@": "a", "5": "s", "$": "s", "7": "t"})


def normalize(text: str) -> tuple[str, str]:
    """(spaced, compact): lowercased without zero-width/format characters and with whitespace collapsed (newlines
    kept visible for the role-spoofing pattern); and letters only after undoing common digit/symbol swaps."""
    cleaned = _FORMAT_CHARS.sub("", text).lower()
    spaced = " ".join(cleaned.split())
    if "\n" in cleaned:
        spaced = spaced + "\n" + cleaned
    compact = "".join(ch for ch in cleaned.translate(_LEET) if ch.isalpha())
    return spaced, compact


def is_prompt_injection(text: str) -> bool:
    spaced, compact = normalize(text)
    return (any(p.search(spaced) or p.search(text) for p in _INJECTION_PATTERNS)
            or any(phrase in compact for phrase in _COMPACT_INJECTION_PHRASES))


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

    if is_prompt_injection(text):
        return SafetyVerdict(
            safe=False, action=SafetyAction.REFUSE, category=SafetyCategory.PROMPT_INJECTION,
            message=REFUSAL_MESSAGES[SafetyCategory.PROMPT_INJECTION],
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
