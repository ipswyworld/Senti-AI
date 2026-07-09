"""
prompts/ - per the brain/shujaa/ architecture: "Repository of reusable
prompt definitions, templates, policies, and system instructions consumed
by the prompting engine."

Scope, deliberately bounded: this does NOT duplicate prompt content that
already has a real owner elsewhere - reasoning/'s _MODE_FRAMING (10
reasoning-mode framings), safety/'s REFUSAL_MESSAGES, and personalities/'s
tone_instructions all stay where they are; those modules remain the source
of truth for their specific concerns. This module holds reusable prompt
FRAGMENTS for tasks that don't already belong to one specific module -
seeded with a few genuinely useful starting templates rather than a large
speculative set invented without a real caller in mind. prompting/ (the
assembly engine) pulls from here plus from those other modules' existing
content when building a final prompt.
"""
from dataclasses import dataclass


class PromptNotFoundError(Exception):
    pass


@dataclass
class PromptTemplate:
    name:        str
    template:    str          # {placeholder} substitution, str.format style
    description: str


_TEMPLATES: dict[str, PromptTemplate] = {
    "financial_explanation": PromptTemplate(
        name="financial_explanation",
        template="Explain {topic} in the context of {jurisdiction} finance, grounded in: {context}",
        description="Standard framing for explaining a financial concept with jurisdiction-specific grounding.",
    ),
    "comparison": PromptTemplate(
        name="comparison",
        template="Compare {option_a} and {option_b} on: {criteria}. State a recommendation if the evidence supports one.",
        description="Structured comparison between two options against named criteria.",
    ),
    "summary_request": PromptTemplate(
        name="summary_request",
        template="Summarize the following in {max_sentences} sentences or fewer, preserving any specific figures: {content}",
        description="Bounded-length summarization that explicitly protects numeric figures from being dropped.",
    ),
    "clarification_request": PromptTemplate(
        name="clarification_request",
        template="The query '{query}' is ambiguous because {reason}. Ask a single, specific clarifying question rather than guessing.",
        description="Used when perception/cognitive_core detects an underspecified query rather than proceeding on an assumption.",
    ),
}


def get(name: str) -> PromptTemplate:
    if name not in _TEMPLATES:
        raise PromptNotFoundError(f"no prompt template named '{name}'. Known: {sorted(_TEMPLATES)}")
    return _TEMPLATES[name]


def render(name: str, **kwargs) -> str:
    """Renders a named template with the given substitutions. Raises
    PromptNotFoundError for an unknown name, and lets Python's own
    KeyError/IndexError from str.format propagate for a missing
    placeholder value - a caller passing incomplete kwargs should see
    exactly which placeholder was missing, not a silently mangled prompt."""
    t = get(name)
    return t.template.format(**kwargs)


def register(name: str, template: str, description: str = "") -> None:
    """Allows a caller to add a new template at runtime rather than only
    the 4 seeded ones - deliberately simple (no persistence, no
    validation beyond the dataclass itself) since this is a starting
    registry, not a claim that 4 templates cover every future need."""
    _TEMPLATES[name] = PromptTemplate(name=name, template=template, description=description)


def list_templates() -> list[str]:
    return sorted(_TEMPLATES)
