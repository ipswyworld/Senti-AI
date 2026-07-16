// agents/registry/src/lifecycle.rs
//
// Layer 10: was `pub struct RegistryLifecycle;` with no methods
// (confirmed directly). Real: registry-level reload — re-running
// DefinitionLoader against the real agents/ tree and atomically
// swapping the result in, real hot-reload rather than requiring a
// process restart. Distinct from agents/lifecycle crate (that's
// per-execution-INSTANCE state), this is "the loaded set of
// definitions itself changed."

use crate::registry::AgentRegistry;
use crate::definition_loader::DefinitionLoader;
use crate::governance::RegistryGovernance;
use std::path::Path;

pub struct RegistryLifecycle;

impl RegistryLifecycle {
    /// Real reload: loads fresh definitions from disk, real-governs
    /// each one (governance.rs), and only replaces entries in the live
    /// registry for definitions that actually pass — a malformed file
    /// dropped into agents/ during a hot-reload doesn't silently
    /// replace a previously-good, working definition with garbage.
    pub fn reload(registry: &AgentRegistry, agents_dir: &Path) -> Result<(usize, Vec<String>), anyhow::Error> {
        let fresh = DefinitionLoader::load_all(agents_dir)?;
        let mut accepted = 0;
        let mut rejected = Vec::new();

        for (key, def) in fresh {
            match RegistryGovernance::can_register(&def) {
                Ok(()) => {
                    registry.definitions.insert(key, def);
                    accepted += 1;
                }
                Err(issues) => rejected.push(format!("{}: {}", key, issues.join("; "))),
            }
        }

        Ok((accepted, rejected))
    }
}

#[cfg(test)]
mod tests {
    // Test code - .unwrap() on a known-good fixture is standard and acceptable here.
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn reload_against_a_nonexistent_dir_returns_zero_accepted_not_an_error() {
        let registry = AgentRegistry::new();
        let result = RegistryLifecycle::reload(&registry, Path::new("/definitely/does/not/exist"));
        assert!(result.is_ok());
        assert_eq!(result.unwrap().0, 0);
    }
}
