# world_model/api/world_model_client.py
#
# Layer 12: was an empty pre-scaffolded folder. Real: the single
# composed entry point over every real endpoint this package's other
# real modules catalog (graph/, queries/, simulation/,
# collective_intelligence/) - one real place a Python-side caller
# reaches for "give me every real World Model HTTP endpoint," matching
# registry/catalog.py's own composition shape from this same Layer 12
# pass.

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))

from graph.graph_client import REAL_GRAPH_ENDPOINTS               # noqa: E402
from queries.query_client import REAL_QUERY_ENDPOINTS             # noqa: E402
from simulation.simulation_reference import REAL_ENDPOINT as SIMULATION_ENDPOINT  # noqa: E402
from entities.entity_catalog import CANONICAL_ENTITY_SCHEMAS      # noqa: E402
from relationships.relationship_catalog import CANONICAL_RELATIONSHIP_SCHEMAS  # noqa: E402


def all_real_endpoints() -> dict[str, str]:
    """Real, composed endpoint map - every genuinely live World-Model-
    reachable HTTP route this package knows about, in one dict."""
    endpoints = dict(REAL_GRAPH_ENDPOINTS)
    endpoints.update(REAL_QUERY_ENDPOINTS)
    endpoints["project_scenarios"] = SIMULATION_ENDPOINT
    return endpoints


def summary() -> str:
    endpoints = all_real_endpoints()
    lines = [f"World Model - {len(endpoints)} real endpoints, "
             f"{len(CANONICAL_ENTITY_SCHEMAS)} canonical entity types, "
             f"{len(CANONICAL_RELATIONSHIP_SCHEMAS)} canonical relationship types"]
    for name, endpoint in endpoints.items():
        lines.append(f"  {name}: {endpoint}")
    return "\n".join(lines)


if __name__ == "__main__":
    print(summary())
