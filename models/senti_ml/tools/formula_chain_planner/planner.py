"""
Formula Chain Planner
======================

Given:
  - a set of known concept types with values (e.g. {"GrossSalary": 100000.0})
  - a target concept type (e.g. "NetPay")
  - the formula hypergraph (see types.py)

Find the cheapest valid chain of formulas that derives the target from the
known inputs, where "cheapest" is the sum of formula costs (which doubles as
minimizing combined uncertainty, see cost_from_confidence()).

This is Knuth's 1977 generalization of Dijkstra's algorithm to weighted
directed hypergraphs (each hyperedge = one formula-output, requiring ALL of
its tail concepts to be known before it can fire). It is the correct
algorithm for this problem because:

  - AND-composition: a formula needs every one of its inputs simultaneously
    (a plain graph edge cannot express "needs A AND B").
  - OR-choice: several formulas may produce the same concept; we want the
    globally cheapest choice, not just the first one found.
  - Optimality: like Dijkstra, once a concept is finalized with cost C, no
    cheaper way to derive it can exist (proof is identical to Dijkstra's,
    since costs are non-negative and combined by addition).

Two phases:
  1. Backward relevance pruning — starting from the goal concept, walk
     backward ("what could produce this?") to discard formulas that can
     never contribute to this query. Keeps the search small even with a
     large registry.
  2. Forward generalized Dijkstra — propagate known costs forward through
     the pruned hyperedges with a priority queue, exactly like Dijkstra
     but firing an edge only once ALL of its tails are finalized.
"""

import heapq
import itertools
from dataclasses import dataclass
from typing import Dict, List, Optional, Set

from .types import HyperEdge


@dataclass
class PlanStep:
    formula: str
    output_key: str
    head: str
    tails: List[str]
    cost: float


@dataclass
class Plan:
    goal: str
    total_cost: float
    steps: List[PlanStep]              # in execution order (inputs before the formulas that need them)
    unresolved: bool = False           # True if the goal was not reachable


def backward_prune(edges: List[HyperEdge], goal: str) -> List[HyperEdge]:
    """Keep only edges that can possibly contribute to deriving `goal`."""
    wanted: Set[str] = {goal}
    frontier = [goal]
    producers_by_head: Dict[str, List[HyperEdge]] = {}
    for e in edges:
        producers_by_head.setdefault(e.head, []).append(e)

    relevant: List[HyperEdge] = []
    seen_edges: Set[int] = set()
    while frontier:
        concept = frontier.pop()
        for e in producers_by_head.get(concept, []):
            if id(e) not in seen_edges:
                seen_edges.add(id(e))
                relevant.append(e)
                for tail in e.tails:
                    if tail not in wanted:
                        wanted.add(tail)
                        frontier.append(tail)
    return relevant


def plan(edges: List[HyperEdge], known: Dict[str, float], goal: str) -> Plan:
    """
    known: concept -> cost of already having it (use 0.0 for directly-given facts).
    Returns the cheapest Plan to derive `goal`, or Plan(unresolved=True) if
    it cannot be derived from `known` at all.
    """
    relevant = backward_prune(edges, goal)

    best_cost: Dict[str, float] = dict(known)
    best_edge: Dict[str, HyperEdge] = {}
    finalized: Set[str] = set(known)

    edges_needing: Dict[str, List[HyperEdge]] = {}
    pending_count: Dict[int, int] = {}
    for e in relevant:
        missing = [t for t in e.tails if t not in finalized]
        pending_count[id(e)] = len(missing)
        for t in e.tails:
            edges_needing.setdefault(t, []).append(e)

    counter = itertools.count()
    heap: List = []

    def try_push(e: HyperEdge):
        if pending_count[id(e)] == 0:
            c = sum(best_cost[t] for t in e.tails) + e.cost
            heapq.heappush(heap, (c, next(counter), e))

    for e in relevant:
        try_push(e)

    while heap:
        cost, _, e = heapq.heappop(heap)
        head = e.head
        if head in finalized:
            continue
        if cost < best_cost.get(head, float("inf")):
            best_cost[head] = cost
            best_edge[head] = e
        finalized.add(head)

        for e2 in edges_needing.get(head, []):
            if pending_count[id(e2)] > 0:
                pending_count[id(e2)] -= 1
                try_push(e2)

    if goal not in finalized or (goal not in known and goal not in best_edge):
        return Plan(goal=goal, total_cost=float("inf"), steps=[], unresolved=True)

    best_edge = _prefer_shared(goal, known, best_edge, relevant)
    steps, used_known = _reconstruct(goal, known, best_edge)

    # total_cost is NOT best_cost[goal]. The search computes best_cost by
    # summing tail costs recursively per edge (sum(best_cost[t] for t in
    # e.tails) + e.cost, see try_push above) -- that recursion is what makes
    # the Dijkstra-style search correct and efficient, but it double-counts
    # any concept that is a tail of more than one edge in the final
    # derivation (e.g. a known fact consumed directly by two different
    # formulas in the same plan: once as a direct tail, and again baked
    # into the cost of whatever intermediate concept it also helped
    # derive). _reconstruct already walks the real derivation DAG and
    # dedupes by concept (`visited`), so summing its output is the correct,
    # un-inflated total: each formula actually used counts once (its own
    # cost, not cumulative -- see PlanStep.cost), and each known fact
    # actually consumed counts once, however many steps depend on it.
    total_cost = sum(step.cost for step in steps) + sum(known[c] for c in used_known)

    return Plan(goal=goal, total_cost=total_cost, steps=steps, unresolved=False)


def _true_cost(goal: str, known: Dict[str, float], best_edge: Dict[str, HyperEdge]) -> float:
    steps, used_known = _reconstruct(goal, known, best_edge)
    return sum(s.cost for s in steps) + sum(known[c] for c in used_known)


def _depends_on(concept: str, target: str, best_edge: Dict[str, HyperEdge]) -> bool:
    """True if deriving `concept` with the current choices uses `target`."""
    stack, seen = [concept], set()
    while stack:
        c = stack.pop()
        if c == target:
            return True
        if c not in seen:
            seen.add(c)
            if c in best_edge:
                stack.extend(best_edge[c].tails)
    return False


def _prefer_shared(
    goal: str, known: Dict[str, float], best_edge: Dict[str, HyperEdge], relevant: List[HyperEdge]
) -> Dict[str, HyperEdge]:
    """
    Re-decide which formula produces each concept, using the real cost of the whole plan.

    The search compares competing formulas by a sum that counts an ingredient once per use, so it can reject a
    formula whose ingredients the plan already needs anyway. Here each formula in the plan is swapped for every
    alternative in turn, and a swap is kept only when the plan as a whole gets strictly cheaper. Cost falls on every
    kept swap, so this ends. It improves one choice at a time: a saving that needs two swaps together is not found
    (finding the true minimum in every case is NP-hard).
    """
    chosen = dict(best_edge)
    cost = _true_cost(goal, known, chosen)
    improved = True
    while improved:
        improved = False
        for step in _reconstruct(goal, known, chosen)[0]:
            for e in relevant:
                if e.head != step.head or e is chosen[step.head]:
                    continue
                if any(t not in known and t not in chosen for t in e.tails):
                    continue
                if any(_depends_on(t, e.head, chosen) for t in e.tails):
                    continue            # would be circular
                candidate = {**chosen, e.head: e}
                candidate_cost = _true_cost(goal, known, candidate)
                if candidate_cost < cost - 1e-12:
                    chosen, cost, improved = candidate, candidate_cost, True
            if improved:
                break
    return chosen


def _reconstruct(
    goal: str, known: Dict[str, float], best_edge: Dict[str, HyperEdge]
) -> tuple:
    """
    Walk best_edge pointers backward from goal, then reverse into execution
    order. Returns (steps, used_known) -- `used_known` is the set of known
    leaf concepts actually consumed by this derivation, needed by plan()
    to compute a total cost that doesn't double-count a shared fact (see
    the comment in plan() above).
    """
    ordered: List[PlanStep] = []
    visited: Set[str] = set()
    used_known: Set[str] = set()

    def visit(concept: str):
        if concept in visited:
            return
        visited.add(concept)
        if concept in known:
            used_known.add(concept)
            return
        edge = best_edge.get(concept)
        if edge is None:
            return  # should not happen for a resolved goal
        for tail in edge.tails:
            visit(tail)
        ordered.append(PlanStep(
            formula=edge.formula,
            output_key=edge.output_key,
            head=edge.head,
            tails=sorted(edge.tails),
            cost=edge.cost,
        ))

    visit(goal)
    return ordered, used_known
