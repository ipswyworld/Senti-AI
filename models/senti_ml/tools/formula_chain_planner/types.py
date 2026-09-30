"""
Core data types for the Formula Chain Planner.

A FormulaMeta describes one formula's shape at the *concept* level (what
financial concept each parameter and output represents) without touching the
formula's own code. Concept names are plain strings ("GrossSalary",
"NetPay", ...) chosen consistently across formulas so the planner can match
one formula's output to another formula's input.

A formula with more than one output field is split into several HyperEdges
(one per output), all sharing the same tail (input) set and the same cost.
This keeps the search a plain B-hypergraph (many tails, one head), which is
what the classic generalized-Dijkstra algorithm assumes.
"""

from dataclasses import dataclass, field
from typing import Callable, Dict, FrozenSet, Optional


@dataclass(frozen=True)
class FormulaMeta:
    name: str                          # key into the formula registry (function name)
    fn: Callable                       # the actual callable
    inputs: Dict[str, str]             # param_name -> concept_type
    outputs: Dict[str, str]            # result_key -> concept_type ("_" if fn returns a bare scalar)
    cost: float = 1.0                  # lower = preferred; see cost_from_confidence()
    verified: bool = False             # True if a FEE-style check exists for this formula
    jurisdiction: Optional[str] = None


def cost_from_confidence(confidence: float) -> float:
    """
    Convert a 0-1 confidence into an additive cost such that minimizing total
    path cost is equivalent to maximizing the product of confidences along
    the chain: cost = -log(confidence).
    """
    import math
    confidence = min(max(confidence, 1e-6), 1.0)
    return -math.log(confidence)


@dataclass(frozen=True)
class HyperEdge:
    """One (formula, output-field) pair: tail concepts -> single head concept."""
    formula: str
    tails: FrozenSet[str]
    head: str
    cost: float
    output_key: str                    # which key in the formula's result dict this edge represents


def build_hyperedges(metas: Dict[str, FormulaMeta]) -> list:
    edges = []
    for meta in metas.values():
        tails = frozenset(meta.inputs.values())
        for result_key, concept in meta.outputs.items():
            edges.append(HyperEdge(
                formula=meta.name,
                tails=tails,
                head=concept,
                cost=meta.cost,
                output_key=result_key,
            ))
    return edges
