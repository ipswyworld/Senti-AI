"""
personalities/ - per the brain/shujaa/ architecture: "Defines configurable
interaction styles, communication behaviors, and domain personas while
preserving the same underlying reasoning engine."

"Preserving the same underlying reasoning engine" taken literally: this
module never touches reasoning/, planning/, or any model call - it only
produces a tone instruction that gets appended to the prompt context
self_model/ already builds, consumed by narration.narrate()'s existing
self_description parameter. Changing personality changes how an answer is
phrased, never what was reasoned to produce it.

EMPATHETIC_DISTRESS exists specifically to pair with safety/'s
DISTRESS_SIGNAL detection (see safety/__init__.py's SafetyCategory) -
when safety.check_query() returns ESCALATE for a distress signal, the
caller should apply THIS personality for that turn, not the default one.
"""
from dataclasses import dataclass
from enum import Enum

from self_model import SelfDescription


class PersonalityName(str, Enum):
    DEFAULT              = "default"
    EDUCATIONAL          = "educational"
    EXECUTIVE_BRIEF       = "executive_brief"
    EMPATHETIC_DISTRESS   = "empathetic_distress"


@dataclass
class Personality:
    name:             PersonalityName
    tone_instruction: str
    verbosity:        str   # "concise" | "detailed"
    formality:        str   # "formal" | "casual"


_PERSONALITIES: dict[PersonalityName, Personality] = {
    PersonalityName.DEFAULT: Personality(
        name=PersonalityName.DEFAULT,
        tone_instruction="Be concise. Answer the question directly. No filler text.",
        verbosity="concise", formality="formal",
    ),
    PersonalityName.EDUCATIONAL: Personality(
        name=PersonalityName.EDUCATIONAL,
        tone_instruction="Explain your reasoning step by step, as if teaching someone new to the topic. Define financial/legal terms the first time they're used.",
        verbosity="detailed", formality="formal",
    ),
    PersonalityName.EXECUTIVE_BRIEF: Personality(
        name=PersonalityName.EXECUTIVE_BRIEF,
        tone_instruction="Lead with the answer/number in the first sentence. One or two sentences maximum unless explicitly asked for detail. No preamble.",
        verbosity="concise", formality="formal",
    ),
    PersonalityName.EMPATHETIC_DISTRESS: Personality(
        name=PersonalityName.EMPATHETIC_DISTRESS,
        tone_instruction="Respond with warmth and empathy first, before any other content. This is a distress signal, not a routine query - do not proceed with financial analysis until acknowledging the person.",
        verbosity="detailed", formality="casual",
    ),
}


def get(name: PersonalityName) -> Personality:
    return _PERSONALITIES[name]


def apply(personality: PersonalityName, self_description: SelfDescription) -> str:
    """Returns the full prompt-context string (self_description's own
    format + this personality's tone instruction appended) - ready to pass
    straight into narration.narrate(self_description=...)."""
    p = _PERSONALITIES[personality]
    base = self_description.to_prompt_context()
    return f"{base}\nTone: {p.tone_instruction}"
