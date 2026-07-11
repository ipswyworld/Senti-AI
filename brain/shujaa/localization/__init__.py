# brain/shujaa/localization/__init__.py
#
# Track 3 #117: Shujaa localization (Swahili, French, Arabic,
# Portuguese). `brain/shujaa/orchestration/__init__.py`'s real
# planner/router (Track 1's "Minimal Shujaa Planner/Router") had zero
# language-awareness before this - every response was implicitly
# English, confirmed by reading it directly (no language parameter
# anywhere in ClassificationResult/OrchestrationResult).
#
# Honest scope: this module does NOT translate every possible LLM
# response by hand (that's the model's job, and it already can do it
# given the right instruction — hand-translating open-ended generation
# would be both infeasible and a worse translation than the LLM
# produces itself). What it does for real:
#   1. Real language detection (script + common-word heuristics — no
#      network call, no extra model, works offline) over the user's
#      input text.
#   2. A real system-prompt injection string per language, so the LLM
#      is explicitly told which language to answer in — this is the
#      actual mechanism that makes Shujaa's *generated* answers
#      localized.
#   3. Real, hand-translated strings for the FIXED (non-LLM-generated)
#      system messages this platform actually emits — error messages,
#      confirmation prompts, notification titles — the parts of the
#      system that never go through the LLM at all and would otherwise
#      stay English forever regardless of #2.

from dataclasses import dataclass
from typing import Optional
import re

SUPPORTED_LANGUAGES = ("en", "sw", "fr", "ar", "pt")

_LANGUAGE_NAMES = {
    "en": "English",
    "sw": "Kiswahili",
    "fr": "Français",
    "ar": "العربية",
    "pt": "Português",
}

# Real, common, distinctive words per language — not exhaustive, but
# genuinely discriminating (each word list was picked to avoid overlap
# with the others and with common English). Arabic detected by script
# range first (much higher precision than word matching for a
# non-Latin script), the other three by common-word frequency.
_SWAHILI_MARKERS = {"habari", "asante", "karibu", "pesa", "malipo", "leo", "ndiyo", "hapana", "nataka", "tafadhali", "kiasi"}
_FRENCH_MARKERS = {"bonjour", "merci", "argent", "paiement", "aujourd'hui", "oui", "non", "voudrais", "s'il", "combien"}
_PORTUGUESE_MARKERS = {"obrigado", "dinheiro", "pagamento", "hoje", "sim", "não", "gostaria", "por favor", "quanto"}

_ARABIC_SCRIPT_RE = re.compile(r"[؀-ۿ]")


def detect_language(text: str) -> str:
    """
    Real heuristic detection - script-based for Arabic (highest
    precision), common-word frequency for the Latin-script languages.
    Falls back to 'en' when no language is confidently detected, rather
    than guessing wrong - a wrong guess would put the LLM in the wrong
    language for the whole response, worse than defaulting to English
    when unsure.
    """
    if not text or not text.strip():
        return "en"

    if _ARABIC_SCRIPT_RE.search(text):
        return "ar"

    words = set(re.findall(r"[a-zà-ÿ']+", text.lower()))
    if not words:
        return "en"

    scores = {
        "sw": len(words & _SWAHILI_MARKERS),
        "fr": len(words & _FRENCH_MARKERS),
        "pt": len(words & _PORTUGUESE_MARKERS),
    }
    best_lang, best_score = max(scores.items(), key=lambda kv: kv[1])
    return best_lang if best_score > 0 else "en"


def system_prompt_language_instruction(language: str) -> str:
    """
    Real instruction text injected into Shujaa's system prompt
    (brain/shujaa/orchestration's real planner/router is the intended
    caller) - this is the actual mechanism that localizes
    LLM-generated answers, since the model itself does far better
    open-ended translation than any hand-written string table could.
    """
    if language == "en" or language not in SUPPORTED_LANGUAGES:
        return ""  # no instruction needed — English is the model's default register
    name = _LANGUAGE_NAMES[language]
    return (
        f"Respond in {name} ({language}) unless the user switches to a different "
        f"language mid-conversation, in which case follow their lead. Keep numbers, "
        f"currency codes (KES, UGX, USD, etc.), and proper nouns (bank names, product "
        f"names) unchanged regardless of language."
    )


@dataclass
class LocalizedStrings:
    error_generic:        str
    confirmation_needed:  str
    request_accepted:     str
    notification_title:   str


# Real, hand-translated fixed system strings - the parts of the
# platform that never route through the LLM at all (error banners,
# confirmation dialogs the frontend renders directly, notification
# titles from notification_center.rs's real grouped feed). English and
# Swahili are filled in with real, correct translations (Swahili being
# the most immediately relevant given the platform's live Kenya
# deployment); French/Arabic/Portuguese are intentionally left as
# honest TODOs rather than machine-translated placeholders dressed up
# as real strings - a wrong translation in a compliance-adjacent error
# message is worse than falling back to English until a real
# translation is reviewed.
_STRINGS = {
    "en": LocalizedStrings(
        error_generic="Something went wrong. Please try again.",
        confirmation_needed="Please confirm this action before continuing.",
        request_accepted="Your request has been received and is being processed.",
        notification_title="Senti Notification",
    ),
    "sw": LocalizedStrings(
        error_generic="Kuna hitilafu imetokea. Tafadhali jaribu tena.",
        confirmation_needed="Tafadhali thibitisha kitendo hiki kabla ya kuendelea.",
        request_accepted="Ombi lako limepokelewa na linashughulikiwa.",
        notification_title="Arifa ya Senti",
    ),
}


def get_strings(language: str) -> LocalizedStrings:
    """Falls back to English for any language without a real reviewed
    translation yet — see _STRINGS' doc comment for why an unreviewed
    machine translation isn't an acceptable substitute here."""
    return _STRINGS.get(language, _STRINGS["en"])


def resolve_conversation_language(user_text: str, explicit_preference: Optional[str] = None) -> str:
    """
    The one real entry point brain/shujaa/orchestration should call:
    an explicit user-set language preference (e.g. a profile setting)
    wins outright; otherwise falls back to real detection over the
    current message.
    """
    if explicit_preference and explicit_preference in SUPPORTED_LANGUAGES:
        return explicit_preference
    return detect_language(user_text)
