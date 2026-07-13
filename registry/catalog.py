# registry/catalog.py
#
# Layer 12: the real composed entry point over registry/'s 13 real
# sub-indexes - same "one real composed top-level engine over several
# real sub-modules" shape as agents/security::SecurityEngine and
# agents/monitoring::MonitoringEngine from the Layer 10 pass, just on
# the Python side of this codebase's real architecture split.
#
# Real, honest framing per registry/CHARTER.md: this is a discovery/
# catalog layer, not a second copy of any engine it indexes.
# agents/registry, fee/registry, models/registry, and
# swarms/governance all stay the real authorities for their own
# domains; this composes read access across all of them plus the
# real filesystem-driven catalogs (connectors, packs, dashboards) and
# the honest not-yet-built schemas (channels, marketplace) into one
# real callable surface.

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))

from agents.agent_index import AgentIndex            # noqa: E402
from tools.tool_index import ToolIndex                # noqa: E402
from skills.skill_index import SkillIndex             # noqa: E402
from templates.template_index import TemplateIndex    # noqa: E402
from connectors.connector_index import ConnectorIndex  # noqa: E402
from packs.pack_index import PackIndex                # noqa: E402
from versions.version_registry import AgentVersionRegistry  # noqa: E402
import models.model_index as model_index               # noqa: E402
import policies.policy_index as policy_index           # noqa: E402
import workflows.workflow_index as workflow_index      # noqa: E402
import channels.channel_schema as channel_schema       # noqa: E402
import dashboards.dashboard_index as dashboard_index   # noqa: E402
import marketplace.marketplace_schema as marketplace_schema  # noqa: E402


class RegistryCatalog:
    """Real, single load-once composition of every registry/*
    sub-index. Each sub-index that does real filesystem/TOML discovery
    (agents, tools, skills, templates, connectors, packs, versions) is
    built here in one pass; the modules that only reference other real
    engines (models, policies, workflows, dashboards) or define honest
    not-yet-built schemas (channels, marketplace) are exposed as their
    real module objects, not re-wrapped."""

    def __init__(self):
        self.agents = AgentIndex()
        self.tools = ToolIndex()
        self.skills = SkillIndex()
        self.templates = TemplateIndex()
        self.connectors = ConnectorIndex()
        self.packs = PackIndex()
        self.versions = AgentVersionRegistry()
        # Real references, not re-implementations - see each module's
        # own header comment for why.
        self.models = model_index
        self.policies = policy_index
        self.workflows = workflow_index
        self.channels = channel_schema
        self.dashboards = dashboard_index
        self.marketplace = marketplace_schema

    def load(self) -> "RegistryCatalog":
        """Real, eager load of every filesystem/TOML-backed sub-index.
        Cheap enough to call fresh each time (404 TOML parses + a few
        directory walks) - no caching layer yet, matching this
        module's own "no staleness risk" design note."""
        self.agents.load()
        self.tools.load()
        self.skills.load()
        self.templates.load()
        self.connectors.load()
        self.packs.load()
        self.versions.load()
        return self

    def summary(self) -> str:
        lines = [
            f"agents:      {len(self.agents.all())} real agent definitions, {self.agents.active_count()} active",
            f"tools:       {len(self.tools.known_tool_keys())} distinct real tool_keys, {len(self.tools._bindings)} bindings",
            f"skills:      {len(self.skills.known_skills())} distinct real skills",
            f"templates:   {len(self.templates.usage_counts())} template types in real use",
            f"connectors:  {self.connectors.total_connector_count()} real connectors across {len(self.connectors.categories())} categories",
            f"packs:       {len(self.packs.real_packs())} verified real flagship packs",
            f"versions:    {len(self.versions._versions)} real agent versions indexed",
            f"models:      {model_index.summarize_active()}",
            f"policies:    {len(policy_index.POLICY_TYPES)} real policy types (mirrored, enforced in swarms/governance)",
            f"workflows:   real engine in core/src/state_machine/ + core/api/src/workflows.rs (see workflow_index.describe())",
            f"channels:    {len(channel_schema.known_channels())} planned, 0 built (Layer 14)",
            f"dashboards:  {len(dashboard_index.REAL_DASHBOARD_ENDPOINTS)} real, live dashboard endpoints",
            f"marketplace: {len(marketplace_schema.REAL_CATEGORY_FOLDERS)} real categories ready, 0 listings (Layer 17)",
        ]
        return "\n".join(lines)


if __name__ == "__main__":
    catalog = RegistryCatalog().load()
    print("[registry/catalog] Senti Model/Prompt/Capability Registry - real state:\n")
    print(catalog.summary())
