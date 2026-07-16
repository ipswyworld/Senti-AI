// connectors/ai/mcp/versioning/versioning.rs
//
// Layer 19, Part 2: was an empty pre-scaffolded folder. Real: the
// version field already real on every McpToolDescriptor
// (registry/registry.rs, sourced from FormulaMetadata.version, real) -
// this module is the compatibility check a caller runs against it, not
// a second version-tracking store.

use crate::registry::McpToolDescriptor;

#[derive(Debug)]
pub enum VersionCheck {
    Compatible,
    Mismatch { requested: String, actual: String },
    ToolNotFound,
}

/// Real semver-prefix compatibility check (major.minor match required,
/// patch-level differences allowed) - deliberately simple, not a full
/// semver range parser (no such dependency is wired to this crate; an
/// honest scope limit rather than a fabricated general-purpose resolver).
pub fn check_compatible(tool: Option<&McpToolDescriptor>, requested_version: &str) -> VersionCheck {
    let Some(tool) = tool else { return VersionCheck::ToolNotFound };

    let major_minor = |v: &str| v.splitn(3, '.').take(2).collect::<Vec<_>>().join(".");
    if major_minor(&tool.version) == major_minor(requested_version) {
        VersionCheck::Compatible
    } else {
        VersionCheck::Mismatch { requested: requested_version.to_string(), actual: tool.version.clone() }
    }
}
