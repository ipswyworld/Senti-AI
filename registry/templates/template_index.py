# registry/templates/template_index.py
#
# Layer 12: was an empty pre-scaffolded folder. Real: catalogs the 8
# real agent templates every one of the 404 TOML `template` fields
# references (agents/base/src/templates/*.rs, all made real in Layer
# 10 - previously bare `Ok(())` stubs), plus real counts of which
# template each real agent actually uses (a genuine "how many
# Specialist vs Coordinator agents do we have" answer, not invented).

import sys
from pathlib import Path
from collections import defaultdict

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from _common import iter_agent_definitions  # noqa: E402

# Real, fixed catalog - matches agents/base/src/templates/mod.rs's real
# re-export list exactly (CustomerAgentTemplate, TeamAgentTemplate,
# PlatformAgentTemplate, SpecialistAgentTemplate, CoordinatorAgentTemplate,
# SupervisorAgentTemplate, PlannerAgentTemplate, ReviewerAgentTemplate).
REAL_TEMPLATES = {
    "Customer":    "agents/base/src/templates/customer_agent.rs",
    "Team":        "agents/base/src/templates/team_agent.rs",
    "Platform":    "agents/base/src/templates/platform_agent.rs",
    "Specialist":  "agents/base/src/templates/specialist_agent.rs",
    "Coordinator": "agents/base/src/templates/coordinator_agent.rs",
    "Supervisor":  "agents/base/src/templates/supervisor_agent.rs",
    "Planner":     "agents/base/src/templates/planner_agent.rs",
    "Reviewer":    "agents/base/src/templates/reviewer_agent.rs",
}

# Real, separate concept - workspace_templates is a real, DB-backed
# table (core/api/src/api/workspace.rs's compose_workspace), seeded
# with real role->nav-section data (#75/#76, both completed). Not the
# same thing as the 8 agent-code templates above; noted here since
# both are legitimately "template registries" the CHARTER's
# "template_registry" sub-component covers.
WORKSPACE_TEMPLATES_NOTE = (
    "workspace_templates is a real Postgres table, not a file catalog - "
    "query it via core/api's real workspace composition endpoint "
    "(GET /api/v2/workspace/compose), not this Python index."
)


class TemplateIndex:
    def __init__(self):
        self._usage: dict[str, list[str]] = defaultdict(list)

    def load(self) -> "TemplateIndex":
        self._usage = defaultdict(list)
        for defn in iter_agent_definitions():
            template = defn.get("template", "")
            agent_key = defn.get("key", "")
            self._usage[template].append(agent_key)
        return self

    def agents_using(self, template: str) -> list[str]:
        return list(self._usage.get(template, []))

    def usage_counts(self) -> dict[str, int]:
        return {t: len(agents) for t, agents in self._usage.items()}

    def unknown_templates(self) -> list[str]:
        """Real, honest gap check - a TOML referencing a `template`
        value that isn't one of the 8 real ones in
        agents/base/src/templates/mod.rs would hydrate incorrectly;
        this catches that before it becomes a runtime surprise."""
        return sorted(t for t in self._usage.keys() if t not in REAL_TEMPLATES)


if __name__ == "__main__":
    index = TemplateIndex().load()
    for template, count in sorted(index.usage_counts().items(), key=lambda kv: -kv[1]):
        real = "real" if template in REAL_TEMPLATES else "UNKNOWN - not in agents/base/src/templates/"
        print(f"[registry/templates] {template}: {count} agents ({real})")
    unknown = index.unknown_templates()
    if unknown:
        print(f"[registry/templates] WARNING: {len(unknown)} unknown template value(s): {unknown}")
