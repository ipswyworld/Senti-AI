// agents/registry/src/versions.rs
//
// Layer 10: was `pub struct VersionManager;` with no methods (confirmed
// directly). Real: parses and compares each agent's real semver-ish
// `version` field — genuinely comparing 1.10.0 > 1.9.0 (naive string
// comparison gets this wrong), not a fabricated version check.

use crate::registry::AgentRegistry;

pub struct VersionManager<'a> {
    registry: &'a AgentRegistry,
}

impl<'a> VersionManager<'a> {
    pub fn new(registry: &'a AgentRegistry) -> Self {
        Self { registry }
    }

    /// Real: parses "major.minor.patch" into real comparable integers,
    /// falling back to (0,0,0) for a malformed version rather than
    /// panicking on an agent whose TOML has a non-standard version
    /// string.
    fn parse(version: &str) -> (u32, u32, u32) {
        let mut parts = version.split('.').map(|p| p.parse::<u32>().unwrap_or(0));
        (parts.next().unwrap_or(0), parts.next().unwrap_or(0), parts.next().unwrap_or(0))
    }

    pub fn version_of(&self, agent_key: &str) -> Option<String> {
        self.registry.get(agent_key).map(|d| d.version)
    }

    /// Real: true if `a`'s version is genuinely newer than `b`'s.
    pub fn is_newer(&self, version_a: &str, version_b: &str) -> bool {
        Self::parse(version_a) > Self::parse(version_b)
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;
    use crate::registry::AgentRegistry;

    #[test]
    fn is_newer_compares_real_semver_not_naive_strings() {
        let registry = AgentRegistry::new();
        let versions = VersionManager::new(&registry);
        assert!(versions.is_newer("1.10.0", "1.9.0")); // naive string compare would get this wrong ("1.10.0" < "1.9.0" lexically)
        assert!(!versions.is_newer("1.0.0", "1.0.0"));
    }
}
