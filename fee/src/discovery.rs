use std::sync::Arc;
use senti_fee_engine::{AnyFormula, Jurisdiction};

/// Helper to format a formula ID into a user-friendly Name
pub fn get_formula_name(id: &str) -> String {
    id.split(|c| c == '_' || c == '-')
        .map(|word| {
            let mut chars = word.chars();
            match chars.next() {
                None => String::new(),
                Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
            }
        })
        .collect::<Vec<String>>()
        .join(" ")
}

/// MetadataIndex holds the list of registered formulas and provides query capabilities.
pub struct MetadataIndex {
    formulas: Vec<Arc<dyn AnyFormula>>,
}

impl MetadataIndex {
    /// Constructs a new `MetadataIndex` after ensuring formulas are registered.
    pub fn new() -> Self {
        // Initialize the registry so that all static formulas are registered.
        crate::engine::init_formulas();
        let formulas = senti_fee_registry::list_all();
        Self { formulas }
    }

    /// Query formulas by category (case-insensitive search).
    pub fn query_by_category(&self, category: &str) -> Vec<Arc<dyn AnyFormula>> {
        let category_lower = category.to_lowercase();
        self.formulas
            .iter()
            .filter(|f| f.metadata().category.to_lowercase() == category_lower)
            .cloned()
            .collect()
    }

    /// Query formulas by jurisdiction.
    pub fn query_by_jurisdiction(&self, jurisdiction: Jurisdiction) -> Vec<Arc<dyn AnyFormula>> {
        self.formulas
            .iter()
            .filter(|f| f.metadata().jurisdiction == jurisdiction)
            .cloned()
            .collect()
    }

    /// Query formulas by tag or ID. Matches if the query matches the ID,
    /// is a substring of the ID, or matches any of the tokens (words split by `_` or `-`).
    pub fn query_by_tag_or_id(&self, query: &str) -> Vec<Arc<dyn AnyFormula>> {
        let query_lower = query.to_lowercase();
        self.formulas
            .iter()
            .filter(|f| {
                let id = f.metadata().id.to_lowercase();
                if id == query_lower || id.contains(&query_lower) {
                    return true;
                }
                for token in id.split(|c| c == '_' || c == '-') {
                    if token == query_lower {
                        return true;
                    }
                }
                false
            })
            .cloned()
            .collect()
    }

    /// Performs a simple text search over formula ID, category, name, and jurisdiction.
    pub fn search(&self, query: &str) -> Vec<Arc<dyn AnyFormula>> {
        let query_lower = query.to_lowercase();
        self.formulas
            .iter()
            .filter(|f| {
                let meta = f.metadata();
                let id = meta.id.to_lowercase();
                let category = meta.category.to_lowercase();
                let name = get_formula_name(meta.id).to_lowercase();
                let jurisdiction = meta.jurisdiction.as_str().to_lowercase();

                id.contains(&query_lower)
                    || category.contains(&query_lower)
                    || name.contains(&query_lower)
                    || jurisdiction.contains(&query_lower)
            })
            .cloned()
            .collect()
    }

    /// Returns a slice of all indexed formulas.
    pub fn list_all(&self) -> &[Arc<dyn AnyFormula>] {
        &self.formulas
    }
}

impl Default for MetadataIndex {
    fn default() -> Self {
        Self::new()
    }
}

/// Provides a simple text search over formula ID, category, name (obtained from ID/metadata), etc.
pub fn search_formulas(query: &str) -> Vec<Arc<dyn AnyFormula>> {
    let index = MetadataIndex::new();
    index.search(query)
}

/// Returns a string containing the Graphviz DOT representation of the formula dependency graph.
pub fn export_dependency_graph_dot() -> String {
    let index = MetadataIndex::new();
    let mut dot = String::new();
    dot.push_str("digraph G {\n");
    dot.push_str("    node [shape=box];\n");

    // Nodes
    for formula in index.list_all() {
        let meta = formula.metadata();
        let name = get_formula_name(meta.id);
        dot.push_str(&format!(
            "    \"{}\" [label=\"{}\\n({})\\n[{}]\"];\n",
            meta.id, name, meta.category, meta.jurisdiction.as_str()
        ));
    }

    // Edges
    for formula in index.list_all() {
        let meta = formula.metadata();
        for req in meta.requires {
            dot.push_str(&format!("    \"{}\" -> \"{}\";\n", meta.id, req));
        }
    }

    dot.push_str("}\n");
    dot
}

#[derive(serde::Serialize)]
struct NodeJson {
    id: String,
    name: String,
    category: String,
    jurisdiction: String,
    version: String,
}

#[derive(serde::Serialize)]
struct EdgeJson {
    source: String,
    target: String,
}

#[derive(serde::Serialize)]
struct DependencyGraphJson {
    nodes: Vec<NodeJson>,
    edges: Vec<EdgeJson>,
}

/// Returns a JSON string representation of the dependency graph (nodes and edges).
pub fn export_dependency_graph_json() -> String {
    let index = MetadataIndex::new();
    let mut nodes = Vec::new();
    let mut edges = Vec::new();

    for formula in index.list_all() {
        let meta = formula.metadata();
        let name = get_formula_name(meta.id);
        nodes.push(NodeJson {
            id: meta.id.to_string(),
            name,
            category: meta.category.to_string(),
            jurisdiction: meta.jurisdiction.as_str().to_string(),
            version: meta.version.to_string(),
        });

        for req in meta.requires {
            edges.push(EdgeJson {
                source: meta.id.to_string(),
                target: req.to_string(),
            });
        }
    }

    let graph = DependencyGraphJson { nodes, edges };
    serde_json::to_string_pretty(&graph).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    // Test code - .unwrap() on a known-good fixture is standard and acceptable here.
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn test_metadata_index_query_by_category() {
        let index = MetadataIndex::new();
        let taxation_formulas = index.query_by_category("taxation");
        assert!(!taxation_formulas.is_empty(), "Taxation category should not be empty");
        
        let has_paye = taxation_formulas.iter().any(|f| f.metadata().id == "paye_kenya");
        assert!(has_paye, "Taxation should contain PAYE formula");
    }

    #[test]
    fn test_metadata_index_query_by_jurisdiction() {
        let index = MetadataIndex::new();
        let kenya_formulas = index.query_by_jurisdiction(Jurisdiction::Kenya);
        assert!(!kenya_formulas.is_empty(), "Kenya jurisdiction should have formulas");

        let has_paye = kenya_formulas.iter().any(|f| f.metadata().id == "paye_kenya");
        assert!(has_paye, "Kenya formulas should include PAYE");
    }

    #[test]
    fn test_query_by_tag_or_id() {
        let index = MetadataIndex::new();
        
        // Exact match
        let results = index.query_by_tag_or_id("paye_kenya");
        assert!(!results.is_empty());
        assert_eq!(results[0].metadata().id, "paye_kenya");

        // Substring match
        let results_sub = index.query_by_tag_or_id("gross_burn");
        assert!(!results_sub.is_empty());
        assert!(results_sub.iter().any(|f| f.metadata().id == "gross_burn_rate"));

        // Token match (e.g. "burn" matches "gross_burn_rate")
        let results_token = index.query_by_tag_or_id("burn");
        assert!(!results_token.is_empty());
        assert!(results_token.iter().any(|f| f.metadata().id == "gross_burn_rate" || f.metadata().id == "net_burn_rate"));
    }

    #[test]
    fn test_search_formulas() {
        let results = search_formulas("gross burn rate");
        assert!(!results.is_empty());
        assert!(results.iter().any(|f| f.metadata().id == "gross_burn_rate"));
        
        // Search by category
        let results_cat = search_formulas("taxation");
        assert!(!results_cat.is_empty());
        assert!(results_cat.iter().any(|f| f.metadata().id == "paye_kenya"));
    }

    #[test]
    fn test_get_formula_name() {
        assert_eq!(get_formula_name("gross_burn_rate"), "Gross Burn Rate");
        assert_eq!(get_formula_name("paye_kenya"), "Paye Kenya");
        assert_eq!(get_formula_name("net-funding-gap"), "Net Funding Gap");
    }

    #[test]
    fn test_dependency_graph_dot() {
        let dot = export_dependency_graph_dot();
        assert!(dot.starts_with("digraph G {"));
        assert!(dot.contains("node [shape=box];"));
        assert!(dot.contains("\"paye_kenya\""));
        assert!(dot.contains("\"gross_burn_rate\""));
    }

    #[test]
    fn test_dependency_graph_json() {
        let json_str = export_dependency_graph_json();
        assert!(json_str.contains("\"nodes\""));
        assert!(json_str.contains("\"edges\""));
        
        // Parse it to verify validity
        let parsed: serde_json::Value = serde_json::from_str(&json_str).expect("Valid JSON");
        assert!(parsed.is_object());
        
        let nodes = parsed.get("nodes").unwrap().as_array().unwrap();
        assert!(!nodes.is_empty());
        
        // Let's check a specific node details
        let has_paye = nodes.iter().any(|n| n.get("id").unwrap().as_str() == Some("paye_kenya"));
        assert!(has_paye);
    }
}
