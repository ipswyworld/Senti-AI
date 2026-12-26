# registry/skills/skill_index.py
#
# Layer 12: the CHARTER's "capability_registry" sub-component, a reverse index answering "which agents can do X".
#
# W4 (2026-12-23): it used to index the TOMLs' `skills` field, which only repeated each agent's own key (or a
# near-copy of it) and pointed at a skills layer that is empty (agents/skills/* are fold notes). That field is gone.
# The domain an agent works in is its `department`, so a "skill" here is a department: agents_with_skill("tax")
# lists the tax agents. Capabilities are indexed separately, as before.

import sys
from pathlib import Path
from collections import defaultdict

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from _common import iter_agent_definitions  # noqa: E402


class SkillIndex:
    """Real reverse index: skill -> real list of agent keys that
    declare it. Also indexes the `capabilities` field (can_reason,
    can_use_tools, can_store_memory, ...) separately from `skills`
    (domain-specific, e.g. "tax.vat") since the TOML schema keeps them
    distinct and this index shouldn't blur that."""

    def __init__(self):
        self._skill_to_agents: dict[str, list[str]] = defaultdict(list)
        self._capability_to_agents: dict[str, list[str]] = defaultdict(list)

    def load(self) -> "SkillIndex":
        self._skill_to_agents = defaultdict(list)
        self._capability_to_agents = defaultdict(list)
        for defn in iter_agent_definitions():
            agent_key = defn.get("key", "")
            department = defn.get("department")
            if department:
                self._skill_to_agents[department].append(agent_key)
            for capability in defn.get("capabilities", []):
                self._capability_to_agents[capability].append(agent_key)
        return self

    def agents_with_skill(self, skill: str) -> list[str]:
        return list(self._skill_to_agents.get(skill, []))

    def agents_with_capability(self, capability: str) -> list[str]:
        return list(self._capability_to_agents.get(capability, []))

    def known_skills(self) -> list[str]:
        return sorted(self._skill_to_agents.keys())

    def known_capabilities(self) -> list[str]:
        return sorted(self._capability_to_agents.keys())


if __name__ == "__main__":
    index = SkillIndex().load()
    print(f"[registry/skills] {len(index.known_skills())} distinct real skills, "
          f"{len(index.known_capabilities())} distinct real capability flags")
