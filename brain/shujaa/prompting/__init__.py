"""
prompting/ - per the brain/shujaa/ architecture: "Responsible for runtime
prompt construction, context assembly, prompt optimization, and
orchestration for different reasoning tasks."

The actual assembly engine: combines self_model/ (identity), personalities/
(tone), policy/ (compliance framing), and prompts/ (task-specific
templates) into one final prompt string. This is the module that would
otherwise not exist and force every caller (narration/, reasoning/,
reflection/) to hand-assemble these pieces themselves - it doesn't own any
of the four inputs, it composes them.
"""
from dataclasses import dataclass
from typing import Optional

import personalities
import prompts
from personalities import PersonalityName
from policy import PolicySnapshot
from self_model import SelfDescription


@dataclass
class AssembledPrompt:
    system_context: str   # identity + tone - goes in the "system" field of a narration/reasoning call
    task:           str   # the rendered task template, if any - goes in the "context" or "query" field


def assemble(
    self_description: Optional[SelfDescription] = None,
    personality:       PersonalityName = PersonalityName.DEFAULT,
    policy:            Optional[PolicySnapshot] = None,
    template_name:     Optional[str] = None,
    template_kwargs:   Optional[dict] = None,
) -> AssembledPrompt:
    """Pure/synchronous - assembly is string composition, no network calls
    (self_description/policy are already-resolved objects by the time
    they reach here; self_model.parse()/policy.parse() do the resolving
    from raw wire data upstream of this function, not this one)."""
    sd = self_description or SelfDescription.default()
    system_context = personalities.apply(personality, sd)

    if policy is not None:
        compliance = policy.compliance_summary()
        if compliance:
            system_context = f"{system_context}\n{compliance}"

    task = ""
    if template_name:
        task = prompts.render(template_name, **(template_kwargs or {}))

    return AssembledPrompt(system_context=system_context, task=task)
