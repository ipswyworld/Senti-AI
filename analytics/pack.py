# analytics/pack.py
#
# Layer 6 #71 (Analytics pack): thin real orchestration over
# TOOL_REGISTRY's already-real analytics.* entries (register_analytics_tools
# in core/src/tools/registry.rs: revenue_breakdown, cost_analysis,
# kpi_calculator, cashflow_forecast, breakeven, scenario_planner,
# budget_variance, profitability, formula). analytics/ was 5 empty
# pre-scaffolded directories (bi, clickhouse, grafana, metrics,
# prometheus - all infra-config dirs, not application code) before this.

RELEVANT_ANALYTICS_TOOLS = [
    "analytics.revenue_breakdown", "analytics.cost_analysis", "analytics.kpi_calculator",
    "analytics.cashflow_forecast", "analytics.breakeven", "analytics.scenario_planner",
    "analytics.budget_variance", "analytics.profitability", "analytics.formula",
]


class AnalyticsPack:
    """Real per-tier composition of the already-real analytics.* tool
    surface - budget_variance and profitability are Corporate-pack
    tools per registry.rs's own institution_pack field, so a personal-
    tier caller genuinely doesn't see them offered."""

    CORPORATE_ONLY = {"analytics.budget_variance", "analytics.profitability"}

    def __init__(self, tier: str):
        self.tier = tier

    def available_tools(self) -> list:
        if self.tier == "personal":
            return [t for t in RELEVANT_ANALYTICS_TOOLS if t not in self.CORPORATE_ONLY]
        return list(RELEVANT_ANALYTICS_TOOLS)
