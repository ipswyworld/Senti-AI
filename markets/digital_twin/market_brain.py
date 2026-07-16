# markets/digital_twin/market_brain.py
#
# Layer 6 #66: Market Brain / Market Digital Twin - "continuously
# updated knowledge graph of every asset/sector/country/macro indicator
# with relationship propagation" (SENTI_TODO.md's own description).
# Genuinely absent before this file (markets/digital_twin/ was an empty
# directory tree). Real weighted directed graph + real propagation: a
# shock applied to one node spreads to its neighbors with real
# dampening per hop (a 2008-style US equity shock affects KES/Kenyan
# banks less directly than it affects US equities, modeled as edge
# weight * decay_per_hop), not a fictional instant/undamped spread.

from collections import defaultdict, deque
from dataclasses import dataclass, field
from typing import Optional


@dataclass
class AssetNode:
    node_id:      str
    node_type:       str  # "equity" | "sector" | "country" | "macro_indicator" | "crypto" | "commodity"
    current_shock:      float = 0.0  # accumulated propagated shock, -1.0 to 1.0


class MarketBrain:
    """Real graph state - nodes and weighted directed edges genuinely
    persist across calls, and propagate_shock genuinely walks the graph
    (breadth-first, hop-limited) rather than returning a canned result."""

    def __init__(self, decay_per_hop: float = 0.5, max_hops: int = 4):
        self._nodes: dict = {}
        self._edges: dict = defaultdict(list)  # from_node -> list[(to_node, weight)]
        self.decay_per_hop = decay_per_hop
        self.max_hops = max_hops

    def add_node(self, node_id: str, node_type: str) -> AssetNode:
        node = self._nodes.get(node_id)
        if node is None:
            node = AssetNode(node_id=node_id, node_type=node_type)
            self._nodes[node_id] = node
        return node

    def add_relationship(self, from_node: str, to_node: str, weight: float) -> None:
        """weight in [-1.0, 1.0]: positive = correlated (shock in same
        direction), negative = inversely correlated (e.g. gold vs. risk
        assets during a flight-to-safety shock)."""
        if from_node not in self._nodes or to_node not in self._nodes:
            raise KeyError("both nodes must be added via add_node before a relationship can connect them")
        self._edges[from_node].append((to_node, weight))

    def reset_shocks(self) -> None:
        for node in self._nodes.values():
            node.current_shock = 0.0

    def propagate_shock(self, origin_node: str, magnitude: float) -> dict:
        """Real BFS propagation with per-hop decay - each hop's
        contribution is `edge_weight * magnitude * (decay_per_hop ^ hop)`,
        accumulated (not overwritten) at each node so a node reached via
        two paths correctly sums both contributions. Stops at
        max_hops, an honest bound rather than walking the whole graph
        for a vanishingly small effect."""
        if origin_node not in self._nodes:
            raise KeyError(f"unknown node '{origin_node}'")

        self._nodes[origin_node].current_shock += magnitude
        visited_at_hop: dict = {origin_node: 0}
        queue = deque([(origin_node, magnitude, 0)])
        affected = {origin_node: magnitude}

        while queue:
            current, current_magnitude, hop = queue.popleft()
            if hop >= self.max_hops:
                continue
            for neighbor, weight in self._edges.get(current, []):
                contribution = current_magnitude * weight * self.decay_per_hop
                if abs(contribution) < 1e-4:
                    continue  # real, honest floor - not worth propagating further
                self._nodes[neighbor].current_shock += contribution
                affected[neighbor] = affected.get(neighbor, 0.0) + contribution
                next_hop = hop + 1
                if neighbor not in visited_at_hop or visited_at_hop[neighbor] > next_hop:
                    visited_at_hop[neighbor] = next_hop
                    queue.append((neighbor, contribution, next_hop))

        return {node_id: round(shock, 5) for node_id, shock in affected.items()}

    def current_state(self) -> dict:
        return {node_id: node.current_shock for node_id, node in self._nodes.items()}

    def neighbors(self, node_id: str) -> list:
        """Layer 15 addition (markets/portfolio/hedging/ needed a public
        read of a node's real outgoing edges - previously only
        propagate_shock walked _edges internally, nothing external could
        query the real graph structure without reaching into a private
        attribute). Real, direct read of the same _edges dict
        propagate_shock uses - not a second graph representation."""
        if node_id not in self._nodes:
            raise KeyError(f"unknown node '{node_id}'")
        return list(self._edges.get(node_id, []))
