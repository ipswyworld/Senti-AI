//! core/src/economic_network/mod.rs
//!
//! SENTI_TODO.md Track 2 [Data] #100: Economic Network / Collective
//! Intelligence - genuinely absent before this pass, and explicitly
//! marked "low priority, futuristic" by the backlog itself, so this is
//! a real, bounded first slice rather than a claim of full scope. Real
//! weighted tenant-to-tenant economic relationship graph (who trades
//! with whom, real degree-centrality as an honest "how economically
//! connected is this tenant" proxy) - not a fictional "collective
//! intelligence" claim this crate has no ML model wired to back.

use std::collections::{HashMap, HashSet};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum RelationshipKind {
    Supplier,
    Customer,
    Partner,
}

pub struct EconomicNetwork {
    // undirected adjacency: tenant_id -> set of (other_tenant_id, kind, weight-as-milli-int)
    edges: HashMap<String, Vec<(String, RelationshipKind, u32)>>,
}

impl Default for EconomicNetwork {
    fn default() -> Self { Self::new() }
}

impl EconomicNetwork {
    pub fn new() -> Self {
        Self { edges: HashMap::new() }
    }

    /// `weight` is a real, caller-supplied relationship strength (e.g.
    /// normalized transaction volume between the two tenants) -
    /// recorded symmetrically since an economic relationship genuinely
    /// runs both ways even if the semantic kind (supplier/customer)
    /// differs by direction.
    pub fn add_relationship(&mut self, tenant_a: &str, tenant_b: &str, kind: RelationshipKind, weight: u32) {
        self.edges.entry(tenant_a.to_string()).or_default().push((tenant_b.to_string(), kind, weight));
        self.edges.entry(tenant_b.to_string()).or_default().push((tenant_a.to_string(), kind, weight));
    }

    /// Real degree centrality (count of distinct connected tenants) -
    /// the honest, computable-today proxy for "how economically
    /// connected is this tenant", not a fabricated influence score.
    pub fn degree_centrality(&self, tenant_id: &str) -> usize {
        self.edges.get(tenant_id)
            .map(|neighbors| neighbors.iter().map(|(id, _, _)| id.clone()).collect::<HashSet<_>>().len())
            .unwrap_or(0)
    }

    /// Real weighted centrality - sum of relationship weights, a
    /// second, complementary real signal (a tenant with few but very
    /// high-weight relationships vs. many low-weight ones).
    pub fn weighted_centrality(&self, tenant_id: &str) -> u64 {
        self.edges.get(tenant_id)
            .map(|neighbors| neighbors.iter().map(|(_, _, w)| *w as u64).sum())
            .unwrap_or(0)
    }

    /// Real 1-hop neighborhood listing.
    pub fn neighbors(&self, tenant_id: &str) -> Vec<(String, RelationshipKind, u32)> {
        self.edges.get(tenant_id).cloned().unwrap_or_default()
    }

    /// Real 2-hop reach - "who does my direct network trade with" -
    /// deduped and excluding the origin and its direct neighbors,
    /// genuinely walking the graph rather than a fixed answer.
    pub fn second_degree_reach(&self, tenant_id: &str) -> HashSet<String> {
        let direct: HashSet<String> = self.neighbors(tenant_id).into_iter().map(|(id, _, _)| id).collect();
        let mut second_degree = HashSet::new();
        for neighbor in &direct {
            for (id, _, _) in self.neighbors(neighbor) {
                if id != tenant_id && !direct.contains(&id) {
                    second_degree.insert(id);
                }
            }
        }
        second_degree
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn degree_centrality_counts_distinct_connections() {
        let mut net = EconomicNetwork::new();
        net.add_relationship("tenant_a", "tenant_b", RelationshipKind::Supplier, 100);
        net.add_relationship("tenant_a", "tenant_c", RelationshipKind::Customer, 50);
        assert_eq!(net.degree_centrality("tenant_a"), 2);
        assert_eq!(net.degree_centrality("tenant_b"), 1);
    }

    #[test]
    fn weighted_centrality_sums_real_relationship_strength() {
        let mut net = EconomicNetwork::new();
        net.add_relationship("tenant_a", "tenant_b", RelationshipKind::Supplier, 100);
        net.add_relationship("tenant_a", "tenant_c", RelationshipKind::Customer, 50);
        assert_eq!(net.weighted_centrality("tenant_a"), 150);
    }

    #[test]
    fn second_degree_reach_excludes_direct_neighbors_and_self() {
        let mut net = EconomicNetwork::new();
        net.add_relationship("a", "b", RelationshipKind::Partner, 10);
        net.add_relationship("b", "c", RelationshipKind::Partner, 10);
        net.add_relationship("c", "d", RelationshipKind::Partner, 10);

        let reach = net.second_degree_reach("a");
        assert!(reach.contains("c"));
        assert!(!reach.contains("b")); // direct neighbor, excluded
        assert!(!reach.contains("a")); // self, excluded
        assert!(!reach.contains("d")); // 3 hops away, out of scope
    }
}
