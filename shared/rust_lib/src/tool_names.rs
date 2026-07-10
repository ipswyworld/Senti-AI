//! shared/rust_lib/src/tool_names.rs
//!
//! Reads shared/schemas/tool_names.json (source of truth:
//! core/src/tools/registry.rs's TOOL_REGISTRY). Mirrors
//! shared/python_lib/tool_names.py's check_python_tool_names() - logs
//! (doesn't panic) on an unknown name, since a documentation-sync gap
//! shouldn't take down a process, matching the Python side's own
//! reasoning exactly.

use once_cell::sync::Lazy;
use serde::Deserialize;
use std::collections::HashSet;

const TOOL_NAMES_SCHEMA_JSON: &str = include_str!("../../schemas/tool_names.json");

#[derive(Debug, Deserialize)]
struct ToolNamesSchemaFile {
    tool_names: Vec<String>,
}

static SCHEMA: Lazy<ToolNamesSchemaFile> = Lazy::new(|| {
    serde_json::from_str(TOOL_NAMES_SCHEMA_JSON)
        .expect("shared/schemas/tool_names.json is malformed - build-time invariant, see intent.rs's identical reasoning")
});

static CANONICAL_SET: Lazy<HashSet<&'static str>> = Lazy::new(|| {
    SCHEMA.tool_names.iter().map(|s| s.as_str()).collect()
});

pub fn canonical_tool_names() -> &'static HashSet<&'static str> {
    &CANONICAL_SET
}

pub fn is_canonical_tool_name(name: &str) -> bool {
    CANONICAL_SET.contains(name)
}

/// Every name in `names` that ISN'T in the canonical Rust-side registry -
/// intended for a crate outside `core` that defines its own tool list and
/// wants to check it against the canonical set the same way the Python
/// side's check_python_tool_names() does, but returning the mismatch
/// list for the caller to log/handle rather than logging internally
/// (Rust crates vary more in their logging setup than this codebase's
/// Python workers do, so returning the data is the more composable
/// choice here).
pub fn find_unknown_tool_names(names: &[&str]) -> Vec<String> {
    names.iter()
        .filter(|n| !CANONICAL_SET.contains(*n))
        .map(|n| n.to_string())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn schema_loads_and_has_entries() {
        assert!(!canonical_tool_names().is_empty(), "tool_names.json should have at least one tool");
    }

    #[test]
    fn known_tool_from_schema_is_valid() {
        // agent.alco is a real entry confirmed present in the committed
        // shared/schemas/tool_names.json.
        assert!(is_canonical_tool_name("agent.alco"));
    }

    #[test]
    fn unknown_tool_name_is_flagged() {
        let unknown = find_unknown_tool_names(&["agent.alco", "totally.made.up.tool"]);
        assert_eq!(unknown, vec!["totally.made.up.tool".to_string()]);
    }
}
